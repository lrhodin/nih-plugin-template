// Removed unused imports
use std::sync::atomic::{AtomicBool, Ordering};

mod audio_engine;
mod midi_handler;
mod spectral_analyzer;
mod harmony_generator;
mod visualization_engine;
mod thread_pool;
mod memory_pool;
mod audio_samples;
mod array_audio;
mod neural_flock_delay;

use audio_engine::AudioEngine;
use midi_handler::MidiHandler;
use spectral_analyzer::SpectralAnalyzer;
use harmony_generator::HarmonyGenerator;
use audio_samples::AudioSampleHandler;
use array_audio::{ArrayWavSimulator, ArrayMidiSimulator};
use neural_flock_delay::{NeuralFlockDelay, FlockState};

/// The main Neural Flock Delay plugin structure
pub struct NeuralFlockDelayPlugin {
    params: FlockDelayParams,
    audio_engine: AudioEngine,
    midi_handler: MidiHandler,
    spectral_analyzer: SpectralAnalyzer,
    harmony_generator: HarmonyGenerator,
    audio_samples: AudioSampleHandler,
    array_wav: ArrayWavSimulator,
    array_midi: ArrayMidiSimulator,
    flock_delay: NeuralFlockDelay,
    is_processing: AtomicBool,
}

/// Plugin parameters for Neural Flock Delay
#[derive(Debug, Clone)]
pub struct FlockDelayParams {
    pub flock_size: usize,
    pub max_delay_ms: f32,
    pub feedback: f32,
    pub mix: f32,
    pub observer_threshold: f32,
    pub measurement_probability: f32,
    pub quantum_tunneling: bool,
    pub entanglement_strength: f32,
    pub midi_enabled: bool,
    pub latency_compensation: bool,
}

/// Flock delay modes
#[derive(Debug, PartialEq, Clone, Copy, Eq, Hash)]
pub enum FlockMode {
    Quantum,
    Neural,
    Hybrid,
    Classical,
}

impl Default for NeuralFlockDelayPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl NeuralFlockDelayPlugin {
    pub fn new() -> Self {
        let sample_rate = 48000.0;
        let flock_size = 8;
        let max_delay_ms = 2000.0;
        
        Self {
            params: FlockDelayParams::default(),
            audio_engine: AudioEngine::new(sample_rate, 1024),
            midi_handler: MidiHandler::new().unwrap_or_else(|_| {
                println!("Failed to initialize MIDI handler");
                MidiHandler::dummy()
            }),
            spectral_analyzer: SpectralAnalyzer::new(4096, 0.75),
            harmony_generator: HarmonyGenerator::new(),
            audio_samples: AudioSampleHandler::new(),
            array_wav: ArrayWavSimulator::new(sample_rate, 2, 16),
            array_midi: ArrayMidiSimulator::new(),
            flock_delay: NeuralFlockDelay::new(sample_rate, flock_size, max_delay_ms),
            is_processing: AtomicBool::new(false),
        }
    }
    
    /// Process audio through neural flock delay
    pub fn process_audio(&mut self, input_samples: &[f32]) -> Vec<f32> {
        if self.is_processing.load(Ordering::SeqCst) {
            return input_samples.to_vec();
        }
        
        self.is_processing.store(true, Ordering::SeqCst);
        
        // Process MIDI events
        self.midi_handler.process_events(&mut self.params);
        
        // Process through neural flock delay
        let mut output_samples = vec![0.0; input_samples.len()];
        if let Err(e) = self.flock_delay.process(input_samples, &mut output_samples) {
            eprintln!("Error processing audio: {}", e);
            self.is_processing.store(false, Ordering::SeqCst);
            return input_samples.to_vec();
        }
        
        // Mix with dry signal
        let mix = self.params.mix;
        let final_output: Vec<f32> = input_samples
            .iter()
            .zip(output_samples.iter())
            .map(|(dry, wet)| dry * (1.0 - mix) + wet * mix)
            .collect();
        
        self.is_processing.store(false, Ordering::SeqCst);
        final_output
    }
    
    pub fn set_flock_size(&mut self, flock_size: usize) {
        self.params.flock_size = flock_size.max(2).min(16);
        // Recreate flock delay with new size
        self.flock_delay = NeuralFlockDelay::new(
            48000.0, // Fixed sample rate
            self.params.flock_size,
            self.params.max_delay_ms,
        );
    }
    
    pub fn set_max_delay_ms(&mut self, max_delay_ms: f32) {
        self.params.max_delay_ms = max_delay_ms.max(1.0).min(10000.0);
        // Recreate flock delay with new max delay
        self.flock_delay = NeuralFlockDelay::new(
            48000.0, // Fixed sample rate
            self.params.flock_size,
            self.params.max_delay_ms,
        );
    }
    
    pub fn set_feedback(&mut self, feedback: f32) {
        self.params.feedback = feedback.max(0.0).min(0.95);
    }
    
    pub fn set_mix(&mut self, mix: f32) {
        self.params.mix = mix.max(0.0).min(1.0);
    }
    
    pub fn set_observer_threshold(&mut self, threshold: f32) {
        self.params.observer_threshold = threshold.max(0.0).min(1.0);
        self.flock_delay.set_observer_threshold(threshold);
    }
    
    pub fn set_measurement_probability(&mut self, probability: f32) {
        self.params.measurement_probability = probability.max(0.0).min(1.0);
        self.flock_delay.set_measurement_probability(probability);
    }
    
    pub fn set_quantum_tunneling(&mut self, enabled: bool) {
        self.params.quantum_tunneling = enabled;
    }
    
    pub fn set_entanglement_strength(&mut self, strength: f32) {
        self.params.entanglement_strength = strength.max(0.0).min(1.0);
    }
    
    pub fn get_params(&self) -> &FlockDelayParams {
        &self.params
    }
    
    /// Get current flock state
    pub fn get_flock_state(&self) -> FlockState {
        self.flock_delay.get_flock_state()
    }
    
    /// Generate synthetic WAV data for testing
    pub fn generate_synthetic_wav(&mut self, duration_seconds: f32) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        self.array_wav.generate_synthetic_wav(duration_seconds).map_err(|e| e.into())
    }
    
    /// Load WAV data from byte array
    pub fn load_wav_from_bytes(&mut self, wav_bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
        self.array_wav.load_from_bytes(wav_bytes).map_err(|e| e.into())
    }
    
    /// Process array-based audio samples (WAV input → flock delay output)
    pub fn process_array_audio(&mut self, buffer_size: usize) -> Vec<f32> {
        // Get audio samples from array simulator
        let input_samples = self.array_wav.get_buffer(buffer_size);
        
        // Process through neural flock delay
        self.process_audio(&input_samples)
    }
    
    /// Generate synthetic MIDI events
    pub fn generate_synthetic_midi(&mut self, duration_seconds: f32) {
        self.array_midi.generate_synthetic_midi(duration_seconds);
    }
    
    /// Get MIDI events for current time
    pub fn get_midi_events(&mut self, current_time: u64) -> Vec<array_audio::MidiEvent> {
        self.array_midi.get_events(current_time)
    }
    
    /// Connect to real MIDI device (simulated)
    pub fn connect_midi(&mut self, port_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.midi_handler.connect(port_name)?;
        Ok(())
    }
    
    /// List available MIDI ports (simulated)
    pub fn list_midi_ports(&self) -> Vec<String> {
        vec![
            "Array MIDI Port 1".to_string(),
            "Array MIDI Port 2".to_string(),
            "Virtual Flock Keyboard".to_string(),
        ]
    }
    
    /// Reset array audio playback
    pub fn reset_array_playback(&mut self) {
        self.array_wav.reset();
    }
    
    /// Check if array audio is loaded
    pub fn has_array_audio(&self) -> bool {
        self.array_wav.total_samples() > 0
    }
    
    /// Get sample rate of array audio
    pub fn get_array_sample_rate(&self) -> f32 {
        48000.0 // Fixed sample rate
    }
    
    /// Get sample count of array audio
    pub fn get_array_sample_count(&self) -> usize {
        self.array_wav.total_samples()
    }
    
    /// Get current position in array audio
    pub fn get_array_position(&self) -> usize {
        self.array_wav.position()
    }
    
    /// Get array MIDI simulator for testing
    pub fn get_array_midi(&mut self) -> &mut ArrayMidiSimulator {
        &mut self.array_midi
    }
    
    /// Get array WAV simulator for testing
    pub fn get_array_wav(&mut self) -> &mut ArrayWavSimulator {
        &mut self.array_wav
    }
}

impl Default for FlockDelayParams {
    fn default() -> Self {
        Self {
            flock_size: 8,
            max_delay_ms: 2000.0,
            feedback: 0.3,
            mix: 0.5,
            observer_threshold: 0.5,
            measurement_probability: 0.1,
            quantum_tunneling: true,
            entanglement_strength: 0.2,
            midi_enabled: true,
            latency_compensation: true,
        }
    }
}