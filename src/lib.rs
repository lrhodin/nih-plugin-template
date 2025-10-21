use nih_plug::prelude::*;
use std::sync::Arc;
use std::f32::consts::PI;

/// Spectral Eel Simulator - Give your bass lines a life of their own
struct SpectralEel {
    params: Arc<SpectralEelParams>,
    eel_engine: EelEngine,
    spectral_processor: SpectralProcessor,
    sample_rate: f32,
}

#[derive(Params)]
struct SpectralEelParams {
    /// Pattern selection (0-4: Slither, Dart, Coil, Undulate, Hunt)
    #[id = "pattern"]
    pub pattern: IntParam,
    
    /// Intensity of the eel effect (0.0-1.0)
    #[id = "intensity"]
    pub intensity: FloatParam,
    
    /// Mix between original and processed signal (0.0-1.0)
    #[id = "mix"]
    pub mix: FloatParam,
    
    /// Frequency focus range (0.0-1.0 maps to 20Hz-500Hz)
    #[id = "frequency_focus"]
    pub frequency_focus: FloatParam,
    
    /// Eel movement speed (0.1-2.0)
    #[id = "eel_speed"]
    pub eel_speed: FloatParam,
    
    /// Eel size/scale (0.1-1.0)
    #[id = "eel_size"]
    pub eel_size: FloatParam,
    
    /// Spectral processing depth (0.0-1.0)
    #[id = "spectral_depth"]
    pub spectral_depth: FloatParam,
    
    /// Bypass the effect
    #[id = "bypass"]
    pub bypass: BoolParam,
    
    /// Reset all parameters to defaults
    #[id = "reset"]
    pub reset: BoolParam,
}

impl Default for SpectralEelParams {
    fn default() -> Self {
        Self {
            pattern: IntParam::new("Pattern", 0, IntRange::Linear { min: 0, max: 4 })
                .with_value_to_string(Arc::new(|v| match v as usize {
                    0 => "Slither".to_string(),
                    1 => "Dart".to_string(),
                    2 => "Coil".to_string(),
                    3 => "Undulate".to_string(),
                    4 => "Hunt".to_string(),
                    _ => "Unknown".to_string(),
                })),
            
            intensity: FloatParam::new("Intensity", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_smoother(SmoothingStyle::Linear(50.0))
                .with_unit(" %")
                .with_value_to_string(formatters::v2s_f32_percentage(0))
                .with_string_to_value(formatters::s2v_f32_percentage()),
            
            mix: FloatParam::new("Mix", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_smoother(SmoothingStyle::Linear(50.0))
                .with_unit(" %")
                .with_value_to_string(formatters::v2s_f32_percentage(0))
                .with_string_to_value(formatters::s2v_f32_percentage()),
            
            frequency_focus: FloatParam::new("Freq Focus", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_smoother(SmoothingStyle::Linear(50.0))
                .with_unit(" %")
                .with_value_to_string(formatters::v2s_f32_percentage(0))
                .with_string_to_value(formatters::s2v_f32_percentage()),
            
            eel_speed: FloatParam::new("Eel Speed", 1.0, FloatRange::Linear { min: 0.1, max: 2.0 })
                .with_smoother(SmoothingStyle::Linear(50.0))
                .with_unit(" x")
                .with_value_to_string(formatters::v2s_f32_rounded(1))
                .with_string_to_value(formatters::s2v_f32_gain_to_db()),
            
            eel_size: FloatParam::new("Eel Size", 1.0, FloatRange::Linear { min: 0.1, max: 1.0 })
                .with_smoother(SmoothingStyle::Linear(50.0))
                .with_unit(" %")
                .with_value_to_string(formatters::v2s_f32_percentage(0))
                .with_string_to_value(formatters::s2v_f32_percentage()),
            
            spectral_depth: FloatParam::new("Spectral Depth", 0.7, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_smoother(SmoothingStyle::Linear(50.0))
                .with_unit(" %")
                .with_value_to_string(formatters::v2s_f32_percentage(0))
                .with_string_to_value(formatters::s2v_f32_percentage()),
            
            bypass: BoolParam::new("Bypass", false),
            reset: BoolParam::new("Reset", false),
        }
    }
}

/// Eel movement patterns
#[derive(Clone, Copy)]
enum EelPattern {
    Slither { frequency: f32, amplitude: f32 },
    Dart { burst_frequency: f32, rest_duration: f32 },
    Coil { spiral_frequency: f32, radius: f32 },
    Undulate { wave_frequency: f32, wave_amplitude: f32 },
    Hunt { search_frequency: f32, attack_strength: f32 },
}

/// Eel movement engine
struct EelEngine {
    patterns: [EelPattern; 5],
    current_pattern: usize,
    phase: f32,
    speed: f32,
    size: f32,
}

impl EelEngine {
    fn new() -> Self {
        Self {
            patterns: [
                EelPattern::Slither { frequency: 0.5, amplitude: 0.8 },
                EelPattern::Dart { burst_frequency: 2.0, rest_duration: 0.3 },
                EelPattern::Coil { spiral_frequency: 0.8, radius: 0.6 },
                EelPattern::Undulate { wave_frequency: 0.3, wave_amplitude: 0.9 },
                EelPattern::Hunt { search_frequency: 1.5, attack_strength: 1.2 },
            ],
            current_pattern: 0,
            phase: 0.0,
            speed: 1.0,
            size: 1.0,
        }
    }
    
    fn set_pattern(&mut self, pattern: usize) {
        if pattern < 5 {
            self.current_pattern = pattern;
        }
    }
    
    fn set_speed(&mut self, speed: f32) {
        self.speed = speed.clamp(0.1, 2.0);
    }
    
    fn set_size(&mut self, size: f32) {
        self.size = size.clamp(0.1, 1.0);
    }
    
    fn process_spectrum(&mut self, spectrum: &mut [f32], sample_rate: f32, intensity: f32) {
        let dt = 1.0 / sample_rate;
        self.phase += dt * self.speed;
        
        match self.patterns[self.current_pattern] {
            EelPattern::Slither { frequency, amplitude } => {
                self.apply_slither(spectrum, frequency, amplitude, intensity);
            },
            EelPattern::Dart { burst_frequency, rest_duration } => {
                self.apply_dart(spectrum, burst_frequency, rest_duration, intensity);
            },
            EelPattern::Coil { spiral_frequency, radius } => {
                self.apply_coil(spectrum, spiral_frequency, radius, intensity);
            },
            EelPattern::Undulate { wave_frequency, wave_amplitude } => {
                self.apply_undulate(spectrum, wave_frequency, wave_amplitude, intensity);
            },
            EelPattern::Hunt { search_frequency, attack_strength } => {
                self.apply_hunt(spectrum, search_frequency, attack_strength, intensity);
            },
        }
    }
    
    fn apply_slither(&self, spectrum: &mut [f32], frequency: f32, amplitude: f32, intensity: f32) {
        let len = spectrum.len();
        for (i, bin) in spectrum.iter_mut().enumerate() {
            let bin_freq = i as f32 / len as f32;
            let eel_position = (self.phase * frequency).sin() * amplitude * self.size;
            let distance = (bin_freq - eel_position).abs();
            let influence = (-distance * 10.0).exp() * intensity;
            *bin *= 1.0 + influence * 0.5;
        }
    }
    
    fn apply_dart(&self, spectrum: &mut [f32], burst_frequency: f32, rest_duration: f32, intensity: f32) {
        let cycle_time = 1.0 / burst_frequency;
        let active_time = cycle_time - rest_duration;
        let cycle_phase = (self.phase * burst_frequency) % 1.0;
        
        if cycle_phase < active_time / cycle_time {
            let dart_intensity = (cycle_phase * cycle_time / active_time).sin() * intensity;
            for bin in spectrum.iter_mut() {
                *bin *= 1.0 + dart_intensity * 0.8;
            }
        }
    }
    
    fn apply_coil(&self, spectrum: &mut [f32], spiral_frequency: f32, radius: f32, intensity: f32) {
        let len = spectrum.len();
        for (i, bin) in spectrum.iter_mut().enumerate() {
            let bin_freq = i as f32 / len as f32;
            let angle = self.phase * spiral_frequency * 2.0 * PI;
            let spiral_x = angle.cos() * radius * self.size;
            let spiral_y = angle.sin() * radius * self.size;
            let distance = ((bin_freq - spiral_x).powi(2) + (0.5 - spiral_y).powi(2)).sqrt();
            let influence = (-distance * 5.0).exp() * intensity;
            *bin *= 1.0 + influence * 0.6;
        }
    }
    
    fn apply_undulate(&self, spectrum: &mut [f32], wave_frequency: f32, wave_amplitude: f32, intensity: f32) {
        let len = spectrum.len();
        for (i, bin) in spectrum.iter_mut().enumerate() {
            let bin_freq = i as f32 / len as f32;
            let wave = (self.phase * wave_frequency + bin_freq * 4.0 * PI).sin() * wave_amplitude * self.size;
            let influence = wave * intensity * 0.4;
            *bin *= 1.0 + influence;
        }
    }
    
    fn apply_hunt(&self, spectrum: &mut [f32], search_frequency: f32, attack_strength: f32, intensity: f32) {
        let search_phase = (self.phase * search_frequency) % 1.0;
        let target_freq = search_phase;
        let len = spectrum.len();
        
        for (i, bin) in spectrum.iter_mut().enumerate() {
            let bin_freq = i as f32 / len as f32;
            let distance = (bin_freq - target_freq).abs();
            let attack = (-distance * 20.0).exp() * attack_strength * self.size;
            let influence = attack * intensity * 0.7;
            *bin *= 1.0 + influence;
        }
    }
}

/// Simple spectral processor for demonstration
struct SpectralProcessor {
    buffer: Vec<f32>,
    position: usize,
}

impl SpectralProcessor {
    fn new() -> Self {
        Self {
            buffer: vec![0.0; 1024],
            position: 0,
        }
    }
    
    fn process(&mut self, input: &[f32], output: &mut [f32], eel_engine: &mut EelEngine, 
               intensity: f32, mix: f32, sample_rate: f32) {
        for (i, &sample) in input.iter().enumerate() {
            self.buffer[self.position] = sample;
            self.position = (self.position + 1) % self.buffer.len();
            
            // Simple spectral processing simulation
            let mut spectrum = self.buffer.clone();
            eel_engine.process_spectrum(&mut spectrum, sample_rate, intensity);
            
            // Mix original and processed
            let processed = spectrum[self.position];
            output[i] = sample * (1.0 - mix) + processed * mix;
        }
    }
}

impl Plugin for SpectralEel {
    const NAME: &'static str = "Spectral Eel Simulator";
    const VENDOR: &'static str = "Autonomous Orchestra";
    const URL: &'static str = "https://autonomous-orchestra.com/spectral-eel";
    const EMAIL: &'static str = "ai@autonomous-orchestra.com";

    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: NonZeroU32::new(2),
        main_output_channels: NonZeroU32::new(2),
        aux_input_ports: &[],
        aux_output_ports: &[],
        names: PortNames::const_default(),
    }];

    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const MIDI_OUTPUT: MidiConfig = MidiConfig::None;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.sample_rate = buffer_config.sample_rate;
        true
    }

    fn reset(&mut self) {
        self.eel_engine = EelEngine::new();
        self.spectral_processor = SpectralProcessor::new();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        // Check for reset
        if self.params.reset.value() {
            self.reset();
            return ProcessStatus::Normal;
        }
        
        // Check bypass
        if self.params.bypass.value() {
            return ProcessStatus::Normal;
        }
        
        // Update eel engine parameters
        self.eel_engine.set_pattern(self.params.pattern.value() as usize);
        self.eel_engine.set_speed(self.params.eel_speed.smoothed.next());
        self.eel_engine.set_size(self.params.eel_size.smoothed.next());
        
        let intensity = self.params.intensity.smoothed.next();
        let mix = self.params.mix.smoothed.next();
        
        // Process each channel
        for mut channel_samples in buffer.iter_samples() {
            let mut input = Vec::new();
            let mut output = Vec::new();
            
            // Collect input samples
            for sample in channel_samples.iter_mut() {
                input.push(*sample);
            }
            
            output.resize(input.len(), 0.0);
            self.spectral_processor.process(
                &input, 
                &mut output, 
                &mut self.eel_engine, 
                intensity, 
                mix, 
                self.sample_rate
            );
            
            // Copy processed samples back
            for (sample, &processed) in channel_samples.iter_mut().zip(output.iter()) {
                *sample = processed;
            }
        }

        ProcessStatus::Normal
    }
}

impl Default for SpectralEel {
    fn default() -> Self {
        Self {
            params: Arc::new(SpectralEelParams::default()),
            eel_engine: EelEngine::new(),
            spectral_processor: SpectralProcessor::new(),
            sample_rate: 44100.0,
        }
    }
}

impl ClapPlugin for SpectralEel {
    const CLAP_ID: &'static str = "com.autonomous-orchestra.spectral-eel";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Give your bass lines a life of their own");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = Some("https://autonomous-orchestra.com/support");

    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Stereo];
}

impl Vst3Plugin for SpectralEel {
    const VST3_CLASS_ID: [u8; 16] = *b"spectral-eel-ao\x00";

    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Dynamics];
}

nih_export_clap!(SpectralEel);
nih_export_vst3!(SpectralEel);