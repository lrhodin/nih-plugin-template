# Technical Architecture - HarmonySwarm v2

## nih-plug Implementation Phases

### Phase 1: Core Foundation (Weeks 1-2)
**Goal**: Establish basic plugin structure with audio I/O and parameter handling

#### Core Components
```rust
// src/lib.rs - Main plugin structure
use nih_plug::prelude::*;
use std::sync::Arc;
use std::collections::HashMap;

pub struct HarmonySwarm {
    params: Arc<HarmonySwarmParams>,
    audio_engine: AudioEngine,
    midi_handler: MidiHandler,
    spectral_analyzer: SpectralAnalyzer,
    harmony_generator: HarmonyGenerator,
    visualization_engine: VisualizationEngine,
}

#[derive(Params)]
pub struct HarmonySwarmParams {
    #[id = "harmony_type"]
    pub harmony_type: EnumParam<HarmonyType>,
    
    #[id = "voice_count"]
    pub voice_count: IntParam,
    
    #[id = "intensity"]
    pub intensity: FloatParam,
    
    #[id = "detune"]
    pub detune: FloatParam,
    
    #[id = "formant_shift"]
    pub formant_shift: FloatParam,
    
    #[id = "midi_enabled"]
    pub midi_enabled: BoolParam,
}

#[derive(Enum, PartialEq)]
pub enum HarmonyType {
    Major,
    Minor,
    Diminished,
    Augmented,
    Suspended,
}
```

#### Audio Engine Architecture
```rust
// src/audio_engine.rs
use crossbeam_channel::{Receiver, Sender};
use std::thread;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct AudioEngine {
    sample_rate: f32,
    buffer_size: usize,
    latency_samples: usize,
    processing_threads: Vec<thread::JoinHandle<()>>,
    audio_queue: (Sender<AudioBuffer>, Receiver<AudioBuffer>),
    running: Arc<AtomicBool>,
}

impl AudioEngine {
    pub fn new(sample_rate: f32, buffer_size: usize) -> Self {
        let (tx, rx) = crossbeam_channel::bounded(1000);
        Self {
            sample_rate,
            buffer_size,
            latency_samples: 0,
            processing_threads: Vec::new(),
            audio_queue: (tx, rx),
            running: Arc::new(AtomicBool::new(false)),
        }
    }
    
    pub fn start_processing(&mut self) {
        self.running.store(true, Ordering::SeqCst);
        
        // Start multiple processing threads
        for thread_id in 0..num_cpus::get() {
            let rx = self.audio_queue.1.clone();
            let running = self.running.clone();
            let sample_rate = self.sample_rate;
            
            let handle = thread::spawn(move || {
                while running.load(Ordering::SeqCst) {
                    if let Ok(buffer) = rx.try_recv() {
                        Self::process_audio_thread(buffer, sample_rate, thread_id);
                    }
                }
            });
            
            self.processing_threads.push(handle);
        }
    }
    
    fn process_audio_thread(buffer: AudioBuffer, sample_rate: f32, thread_id: usize) {
        // Multi-threaded audio processing
        let start_time = std::time::Instant::now();
        
        // FFT processing
        let fft_result = Self::perform_fft(&buffer.samples);
        
        // Harmony generation
        let harmonies = Self::generate_harmonies(&fft_result);
        
        // Mix and output
        let output = Self::mix_audio(&buffer.samples, &harmonies);
        
        let processing_time = start_time.elapsed();
        // Log performance metrics
    }
}
```

### Phase 2: MIDI Integration (Weeks 3-4)
**Goal**: Implement comprehensive MIDI support with real-time control

#### MIDI Handler
```rust
// src/midi_handler.rs
use midir::{MidiInput, MidiInputConnection};
use std::sync::mpsc::{Receiver, Sender};
use std::collections::HashMap;

pub struct MidiHandler {
    input_connection: Option<MidiInputConnection<()>>,
    midi_events: (Sender<MidiEvent>, Receiver<MidiEvent>),
    note_mapping: HashMap<u8, HarmonyType>,
    cc_mapping: HashMap<u8, ParameterId>,
    active_notes: HashMap<u8, u8>, // note -> velocity
}

#[derive(Debug, Clone)]
pub struct MidiEvent {
    pub message: MidiMessage,
    pub timestamp: u64,
}

#[derive(Debug, Clone)]
pub enum MidiMessage {
    NoteOn { note: u8, velocity: u8 },
    NoteOff { note: u8, velocity: u8 },
    ControlChange { controller: u8, value: u8 },
    PitchBend { value: u16 },
}

impl MidiHandler {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (tx, rx) = std::sync::mpsc::channel();
        
        Ok(Self {
            input_connection: None,
            midi_events: (tx, rx),
            note_mapping: Self::create_default_note_mapping(),
            cc_mapping: Self::create_default_cc_mapping(),
            active_notes: HashMap::new(),
        })
    }
    
    pub fn connect(&mut self, port_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        let midi_in = MidiInput::new("HarmonySwarm MIDI Input")?;
        let ports = midi_in.ports();
        
        for (i, port) in ports.iter().enumerate() {
            if midi_in.port_name(port)? == port_name {
                let tx = self.midi_events.0.clone();
                let connection = midi_in.connect(port, "harmony-swarm", move |_stamp, message, _| {
                    if let Ok(event) = Self::parse_midi_message(message) {
                        let _ = tx.send(MidiEvent {
                            message: event,
                            timestamp: std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap()
                                .as_millis() as u64,
                        });
                    }
                }, ())?;
                
                self.input_connection = Some(connection);
                return Ok(());
            }
        }
        
        Err("MIDI port not found".into())
    }
    
    pub fn process_events(&mut self, params: &mut HarmonySwarmParams) {
        while let Ok(event) = self.midi_events.1.try_recv() {
            match event.message {
                MidiMessage::NoteOn { note, velocity } => {
                    self.active_notes.insert(note, velocity);
                    if let Some(harmony_type) = self.note_mapping.get(&note) {
                        params.harmony_type.set_value(*harmony_type);
                    }
                }
                MidiMessage::NoteOff { note, .. } => {
                    self.active_notes.remove(&note);
                }
                MidiMessage::ControlChange { controller, value } => {
                    if let Some(param_id) = self.cc_mapping.get(&controller) {
                        self.update_parameter(params, *param_id, value);
                    }
                }
                MidiMessage::PitchBend { value } => {
                    // Map pitch bend to detune parameter
                    let detune = ((value as f32 - 8192.0) / 8192.0) * 50.0; // ±50 cents
                    params.detune.set_value(detune);
                }
            }
        }
    }
    
    fn create_default_note_mapping() -> HashMap<u8, HarmonyType> {
        let mut mapping = HashMap::new();
        mapping.insert(60, HarmonyType::Major);      // C4
        mapping.insert(62, HarmonyType::Minor);      // D4
        mapping.insert(63, HarmonyType::Diminished); // D#4
        mapping.insert(64, HarmonyType::Augmented);  // E4
        mapping.insert(65, HarmonyType::Suspended);  // F4
        mapping
    }
    
    fn create_default_cc_mapping() -> HashMap<u8, ParameterId> {
        let mut mapping = HashMap::new();
        mapping.insert(1, "intensity".into());       // Mod wheel
        mapping.insert(2, "voice_count".into());     // Breath controller
        mapping.insert(3, "detune".into());          // Undefined
        mapping.insert(4, "formant_shift".into());   // Foot controller
        mapping
    }
}
```

### Phase 3: Spectral Analysis & Harmony Generation (Weeks 5-6)
**Goal**: Implement advanced spectral analysis and AI-powered harmony generation

#### Spectral Analyzer
```rust
// src/spectral_analyzer.rs
use rustfft::{FftPlanner, num_complex::Complex};
use std::sync::Arc;

pub struct SpectralAnalyzer {
    fft_planner: FftPlanner<f32>,
    fft_size: usize,
    window_function: Vec<f32>,
    overlap_factor: f32,
    hop_size: usize,
}

impl SpectralAnalyzer {
    pub fn new(fft_size: usize, overlap_factor: f32) -> Self {
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(fft_size);
        
        // Create Hann window
        let window_function = (0..fft_size)
            .map(|i| 0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / fft_size as f32).cos()))
            .collect();
            
        let hop_size = (fft_size as f32 * (1.0 - overlap_factor)) as usize;
        
        Self {
            fft_planner: planner,
            fft_size,
            window_function,
            overlap_factor,
            hop_size,
        }
    }
    
    pub fn analyze(&self, audio_buffer: &[f32]) -> SpectralFrame {
        let mut windowed = audio_buffer.to_vec();
        
        // Apply window function
        for (sample, window) in windowed.iter_mut().zip(self.window_function.iter()) {
            *sample *= window;
        }
        
        // Convert to complex numbers
        let mut complex_buffer: Vec<Complex<f32>> = windowed
            .iter()
            .map(|&x| Complex::new(x, 0.0))
            .collect();
            
        // Perform FFT
        let fft = self.fft_planner.plan_fft_forward(self.fft_size);
        fft.process(&mut complex_buffer);
        
        // Calculate magnitude spectrum
        let magnitude_spectrum: Vec<f32> = complex_buffer
            .iter()
            .map(|c| c.norm())
            .collect();
            
        // Detect fundamental frequency
        let fundamental = self.detect_fundamental(&magnitude_spectrum);
        
        // Detect formants
        let formants = self.detect_formants(&magnitude_spectrum);
        
        SpectralFrame {
            magnitude_spectrum,
            fundamental_frequency: fundamental,
            formants,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
        }
    }
    
    fn detect_fundamental(&self, spectrum: &[f32]) -> f32 {
        // Find peak in low frequency range (20Hz - 2000Hz)
        let sample_rate = 48000.0; // This should be configurable
        let bin_size = sample_rate / self.fft_size as f32;
        let min_bin = (20.0 / bin_size) as usize;
        let max_bin = (2000.0 / bin_size) as usize;
        
        let mut max_magnitude = 0.0;
        let mut peak_bin = min_bin;
        
        for bin in min_bin..max_bin.min(spectrum.len()) {
            if spectrum[bin] > max_magnitude {
                max_magnitude = spectrum[bin];
                peak_bin = bin;
            }
        }
        
        peak_bin as f32 * bin_size
    }
    
    fn detect_formants(&self, spectrum: &[f32]) -> Vec<f32> {
        // Detect formant frequencies using peak picking
        let mut formants = Vec::new();
        let sample_rate = 48000.0;
        let bin_size = sample_rate / self.fft_size as f32;
        
        // Look for peaks in different frequency ranges
        let formant_ranges = [(200.0, 800.0), (800.0, 2000.0), (2000.0, 4000.0)];
        
        for (min_freq, max_freq) in formant_ranges {
            let min_bin = (min_freq / bin_size) as usize;
            let max_bin = (max_freq / bin_size) as usize;
            
            let mut max_magnitude = 0.0;
            let mut peak_bin = min_bin;
            
            for bin in min_bin..max_bin.min(spectrum.len()) {
                if spectrum[bin] > max_magnitude {
                    max_magnitude = spectrum[bin];
                    peak_bin = bin;
                }
            }
            
            if max_magnitude > 0.1 { // Threshold for formant detection
                formants.push(peak_bin as f32 * bin_size);
            }
        }
        
        formants
    }
}

#[derive(Debug, Clone)]
pub struct SpectralFrame {
    pub magnitude_spectrum: Vec<f32>,
    pub fundamental_frequency: f32,
    pub formants: Vec<f32>,
    pub timestamp: u64,
}
```

#### Harmony Generator
```rust
// src/harmony_generator.rs
use crate::spectral_analyzer::SpectralFrame;
use crate::lib::HarmonyType;
use std::collections::HashMap;

pub struct HarmonyGenerator {
    harmony_ratios: HashMap<HarmonyType, Vec<f32>>,
    voice_generators: Vec<VoiceGenerator>,
    formant_shifter: FormantShifter,
}

impl HarmonyGenerator {
    pub fn new() -> Self {
        let mut harmony_ratios = HashMap::new();
        harmony_ratios.insert(HarmonyType::Major, vec![1.0, 1.25, 1.5]); // Root, Third, Fifth
        harmony_ratios.insert(HarmonyType::Minor, vec![1.0, 1.2, 1.5]);  // Root, Minor Third, Fifth
        harmony_ratios.insert(HarmonyType::Diminished, vec![1.0, 1.2, 1.4]);
        harmony_ratios.insert(HarmonyType::Augmented, vec![1.0, 1.25, 1.6]);
        harmony_ratios.insert(HarmonyType::Suspended, vec![1.0, 1.33, 1.5]);
        
        Self {
            harmony_ratios,
            voice_generators: Vec::new(),
            formant_shifter: FormantShifter::new(),
        }
    }
    
    pub fn generate_harmonies(
        &mut self,
        spectral_frame: &SpectralFrame,
        harmony_type: HarmonyType,
        voice_count: usize,
        intensity: f32,
        detune: f32,
        formant_shift: f32,
    ) -> Vec<f32> {
        let fundamental = spectral_frame.fundamental_frequency;
        let ratios = self.harmony_ratios.get(&harmony_type).unwrap();
        
        // Generate harmony frequencies
        let harmony_frequencies: Vec<f32> = ratios
            .iter()
            .take(voice_count)
            .map(|ratio| fundamental * ratio * (1.0 + detune / 100.0))
            .collect();
            
        // Generate harmony samples
        let mut harmony_samples = vec![0.0; spectral_frame.magnitude_spectrum.len()];
        
        for (i, freq) in harmony_frequencies.iter().enumerate() {
            let voice_samples = self.generate_voice_samples(
                *freq,
                spectral_frame,
                intensity,
                formant_shift,
            );
            
            for (j, sample) in voice_samples.iter().enumerate() {
                harmony_samples[j] += sample / voice_count as f32;
            }
        }
        
        harmony_samples
    }
    
    fn generate_voice_samples(
        &self,
        frequency: f32,
        spectral_frame: &SpectralFrame,
        intensity: f32,
        formant_shift: f32,
    ) -> Vec<f32> {
        let sample_rate = 48000.0; // This should be configurable
        let length = spectral_frame.magnitude_spectrum.len();
        let mut samples = vec![0.0; length];
        
        // Generate sine wave
        for i in 0..length {
            let t = i as f32 / sample_rate;
            samples[i] = (2.0 * std::f32::consts::PI * frequency * t).sin();
        }
        
        // Apply formant shaping
        if formant_shift != 0.0 {
            samples = self.formant_shifter.shift(&samples, formant_shift);
        }
        
        // Apply intensity
        for sample in samples.iter_mut() {
            *sample *= intensity;
        }
        
        samples
    }
}

pub struct VoiceGenerator {
    frequency: f32,
    phase: f32,
    amplitude: f32,
}

impl VoiceGenerator {
    pub fn new(frequency: f32, amplitude: f32) -> Self {
        Self {
            frequency,
            phase: 0.0,
            amplitude,
        }
    }
    
    pub fn generate_sample(&mut self, sample_rate: f32) -> f32 {
        let sample = self.amplitude * (2.0 * std::f32::consts::PI * self.frequency * self.phase).sin();
        self.phase += self.frequency / sample_rate;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        sample
    }
}

pub struct FormantShifter {
    // Formant shifting implementation
}

impl FormantShifter {
    pub fn new() -> Self {
        Self {}
    }
    
    pub fn shift(&self, samples: &[f32], shift_amount: f32) -> Vec<f32> {
        // Implement formant shifting using phase vocoder or similar technique
        // This is a simplified implementation
        let shift_factor = 1.0 + shift_amount / 100.0;
        let mut shifted = Vec::with_capacity(samples.len());
        
        for i in 0..samples.len() {
            let source_index = (i as f32 / shift_factor) as usize;
            if source_index < samples.len() {
                shifted.push(samples[source_index]);
            } else {
                shifted.push(0.0);
            }
        }
        
        shifted
    }
}
```

### Phase 4: Visualization Engine (Weeks 7-8)
**Goal**: Implement real-time visualization with GPU acceleration

#### Visualization Engine
```rust
// src/visualization_engine.rs
use wgpu::*;
use winit::window::Window;
use std::sync::Arc;

pub struct VisualizationEngine {
    device: Arc<Device>,
    queue: Arc<Queue>,
    surface: Surface,
    render_pipeline: RenderPipeline,
    vertex_buffer: Buffer,
    uniform_buffer: Buffer,
    texture: Texture,
}

impl VisualizationEngine {
    pub async fn new(window: &Window) -> Result<Self, Box<dyn std::error::Error>> {
        let size = window.inner_size();
        
        // Initialize WGPU
        let instance = Instance::new(InstanceDescriptor::default());
        let surface = instance.create_surface(window)?;
        
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .ok_or("Failed to find suitable adapter")?;
            
        let (device, queue) = adapter
            .request_device(
                &DeviceDescriptor {
                    label: None,
                    features: Features::empty(),
                    limits: Limits::default(),
                },
                None,
            )
            .await?;
            
        // Create render pipeline
        let render_pipeline = Self::create_render_pipeline(&device, &surface);
        
        // Create buffers
        let vertex_buffer = Self::create_vertex_buffer(&device);
        let uniform_buffer = Self::create_uniform_buffer(&device);
        let texture = Self::create_texture(&device);
        
        Ok(Self {
            device: Arc::new(device),
            queue: Arc::new(queue),
            surface,
            render_pipeline,
            vertex_buffer,
            uniform_buffer,
            texture,
        })
    }
    
    pub fn render_spectrum(&mut self, spectrum_data: &[f32]) {
        let frame = self.surface.get_current_texture().unwrap();
        let view = frame.texture.create_view(&TextureViewDescriptor::default());
        
        let mut encoder = self.device.create_command_encoder(&CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });
        
        {
            let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
            });
            
            render_pass.set_pipeline(&self.render_pipeline);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.set_bind_group(0, &self.create_spectrum_bind_group(spectrum_data), &[]);
            render_pass.draw(0..spectrum_data.len() as u32, 0..1);
        }
        
        self.queue.submit(std::iter::once(encoder.finish()));
        frame.present();
    }
    
    fn create_spectrum_bind_group(&self, spectrum_data: &[f32]) -> BindGroup {
        // Create bind group for spectrum data
        // This would contain the actual spectrum data as a texture or buffer
        todo!()
    }
}
```

## Multi-threading Architecture

### Thread Pool Design
```rust
// src/thread_pool.rs
use std::sync::{Arc, Mutex};
use std::thread;
use std::collections::VecDeque;

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<crossbeam_channel::Sender<Job>>,
}

type Job = Box<dyn FnOnce() + Send + 'static>;

impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        let (sender, receiver) = crossbeam_channel::unbounded();
        let receiver = Arc::new(Mutex::new(receiver));
        
        let mut workers = Vec::with_capacity(size);
        
        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }
        
        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }
    
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        self.sender.as_ref().unwrap().send(job).unwrap();
    }
}

struct Worker {
    id: usize,
    thread: thread::JoinHandle<()>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<crossbeam_channel::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || loop {
            let job = receiver.lock().unwrap().recv();
            
            match job {
                Ok(job) => {
                    job();
                }
                Err(_) => {
                    break;
                }
            }
        });
        
        Worker { id, thread }
    }
}
```

## Performance Optimization

### SIMD Optimizations
```rust
// src/simd_optimizations.rs
use std::arch::x86_64::*;

pub fn simd_fft_process(input: &[f32], output: &mut [f32]) {
    // Use SIMD instructions for FFT processing
    unsafe {
        for i in (0..input.len()).step_by(8) {
            let input_chunk = _mm256_loadu_ps(&input[i]);
            let processed = _mm256_mul_ps(input_chunk, input_chunk);
            _mm256_storeu_ps(&mut output[i], processed);
        }
    }
}
```

### Memory Management
```rust
// src/memory_pool.rs
use std::collections::VecDeque;
use std::sync::Mutex;

pub struct MemoryPool<T> {
    pool: Mutex<VecDeque<Vec<T>>>,
    buffer_size: usize,
}

impl<T> MemoryPool<T> {
    pub fn new(buffer_size: usize) -> Self {
        Self {
            pool: Mutex::new(VecDeque::new()),
            buffer_size,
        }
    }
    
    pub fn get_buffer(&self) -> Vec<T> {
        let mut pool = self.pool.lock().unwrap();
        pool.pop_front().unwrap_or_else(|| Vec::with_capacity(self.buffer_size))
    }
    
    pub fn return_buffer(&self, mut buffer: Vec<T>) {
        buffer.clear();
        let mut pool = self.pool.lock().unwrap();
        if pool.len() < 10 { // Limit pool size
            pool.push_back(buffer);
        }
    }
}
```

## Build Configuration

### Cargo.toml
```toml
[package]
name = "harmony-swarm"
version = "2.0.0"
edition = "2021"

[dependencies]
nih-plug = "0.5"
crossbeam-channel = "0.5"
rustfft = "6.0"
midir = "0.16"
wgpu = "0.18"
winit = "0.29"
num_cpus = "1.0"
rayon = "1.7"

[features]
default = ["gui"]
gui = ["wgpu", "winit"]

[profile.release]
lto = true
codegen-units = 1
panic = "abort"
```

### Build Script
```rust
// build.rs
fn main() {
    println!("cargo:rustc-link-lib=asound"); // ALSA on Linux
    println!("cargo:rustc-link-lib=jack");   // JACK on Linux
}
```

## Testing Strategy

### Unit Tests
- Individual component testing
- Mock audio data generation
- Performance benchmarking
- Memory leak detection

### Integration Tests
- Full plugin workflow testing
- MIDI integration testing
- Real-time performance testing
- Cross-platform compatibility

### Performance Tests
- Latency measurement
- CPU usage monitoring
- Memory usage tracking
- Thread safety verification

## Deployment

### Plugin Formats
- VST3 (Windows, macOS, Linux)
- AU (macOS)
- AAX (Pro Tools)
- LV2 (Linux)

### Distribution
- GitHub Releases
- Plugin Alliance
- Direct download
- Package managers (Homebrew, etc.)

## Future Enhancements

### Phase 5: AI Model Integration
- Neural network inference
- Real-time model updates
- Custom model training

### Phase 6: Advanced Visualization
- 3D spectrum visualization
- VR/AR support
- Haptic feedback

### Phase 7: Cloud Integration
- Model updates
- Preset sharing
- Analytics