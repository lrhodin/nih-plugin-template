use std::sync::Arc;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

mod audio_engine;
mod midi_handler;
mod spectral_analyzer;
mod harmony_generator;
mod visualization_engine;
mod thread_pool;
mod memory_pool;
mod audio_samples;

use audio_engine::AudioEngine;
use midi_handler::MidiHandler;
use spectral_analyzer::SpectralAnalyzer;
use harmony_generator::HarmonyGenerator;
use audio_samples::AudioSampleHandler;

/// The main HarmonySwarm plugin structure
pub struct HarmonySwarm {
    params: HarmonySwarmParams,
    audio_engine: AudioEngine,
    midi_handler: MidiHandler,
    spectral_analyzer: SpectralAnalyzer,
    harmony_generator: HarmonyGenerator,
    audio_samples: AudioSampleHandler,
    is_processing: AtomicBool,
}

/// Plugin parameters
#[derive(Debug, Clone)]
pub struct HarmonySwarmParams {
    pub harmony_type: HarmonyType,
    pub voice_count: i32,
    pub intensity: f32,
    pub detune: f32,
    pub formant_shift: f32,
    pub midi_enabled: bool,
    pub latency_compensation: bool,
}

/// Harmony types supported by the plugin
#[derive(Debug, PartialEq, Clone, Copy, Eq, Hash)]
pub enum HarmonyType {
    Major,
    Minor,
    Diminished,
    Augmented,
    Suspended,
}

impl Default for HarmonySwarm {
    fn default() -> Self {
        Self::new()
    }
}

impl HarmonySwarm {
    pub fn new() -> Self {
        Self {
            params: HarmonySwarmParams::default(),
            audio_engine: AudioEngine::new(48000.0, 1024),
            midi_handler: MidiHandler::new().unwrap_or_else(|_| {
                println!("Failed to initialize MIDI handler");
                MidiHandler::dummy()
            }),
            spectral_analyzer: SpectralAnalyzer::new(4096, 0.75),
            harmony_generator: HarmonyGenerator::new(),
            audio_samples: AudioSampleHandler::new(),
            is_processing: AtomicBool::new(false),
        }
    }
    
    pub fn process_audio(&mut self, input_samples: &[f32]) -> Vec<f32> {
        if self.is_processing.load(Ordering::SeqCst) {
            return input_samples.to_vec();
        }
        
        self.is_processing.store(true, Ordering::SeqCst);
        
        // Process MIDI events
        self.midi_handler.process_events(&mut self.params);
        
        // Perform spectral analysis
        let spectral_frame = self.spectral_analyzer.analyze(input_samples);
        
        // Generate harmonies
        let harmony_samples = self.harmony_generator.generate_harmonies(
            &spectral_frame,
            self.params.harmony_type,
            self.params.voice_count as usize,
            self.params.intensity,
            self.params.detune,
            self.params.formant_shift,
        );
        
        // Mix input with harmonies
        let output_samples: Vec<f32> = input_samples
            .iter()
            .zip(harmony_samples.iter())
            .map(|(input, harmony)| input + harmony)
            .collect();
        
        self.is_processing.store(false, Ordering::SeqCst);
        output_samples
    }
    
    pub fn set_harmony_type(&mut self, harmony_type: HarmonyType) {
        self.params.harmony_type = harmony_type;
    }
    
    pub fn set_voice_count(&mut self, voice_count: i32) {
        self.params.voice_count = voice_count.max(1).min(8);
    }
    
    pub fn set_intensity(&mut self, intensity: f32) {
        self.params.intensity = intensity.max(0.0).min(1.0);
    }
    
    pub fn set_detune(&mut self, detune: f32) {
        self.params.detune = detune.max(-50.0).min(50.0);
    }
    
    pub fn set_formant_shift(&mut self, formant_shift: f32) {
        self.params.formant_shift = formant_shift.max(-100.0).min(100.0);
    }
    
    pub fn get_params(&self) -> &HarmonySwarmParams {
        &self.params
    }
    
    /// Load a WAV file for real audio processing
    pub fn load_wav_file(&mut self, file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.audio_samples.load_wav_file(file_path)?;
        Ok(())
    }
    
    /// Process real audio samples (WAV input → harmony output)
    pub fn process_real_audio(&mut self, buffer_size: usize) -> Vec<f32> {
        if !self.audio_samples.is_loaded() {
            return vec![0.0; buffer_size];
        }
        
        // Get real audio samples
        let input_samples = self.audio_samples.get_samples(buffer_size);
        
        // Process through the harmony generator
        self.process_audio(&input_samples)
    }
    
    /// Connect to real MIDI device
    pub fn connect_midi(&mut self, port_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.midi_handler.connect(port_name)?;
        Ok(())
    }
    
    /// List available MIDI ports (simulated)
    pub fn list_midi_ports(&self) -> Vec<String> {
        vec![
            "Simulated MIDI Port 1".to_string(),
            "Simulated MIDI Port 2".to_string(),
            "Virtual Keyboard".to_string(),
        ]
    }
    
    /// Reset audio sample playback
    pub fn reset_audio_playback(&mut self) {
        self.audio_samples.reset();
    }
    
    /// Check if real audio is loaded
    pub fn has_real_audio(&self) -> bool {
        self.audio_samples.is_loaded()
    }
    
    /// Get sample rate of loaded audio
    pub fn get_sample_rate(&self) -> f32 {
        self.audio_samples.sample_rate()
    }
    
    /// Get sample count of loaded audio
    pub fn get_sample_count(&self) -> usize {
        self.audio_samples.sample_count()
    }
}

impl Default for HarmonySwarmParams {
    fn default() -> Self {
        Self {
            harmony_type: HarmonyType::Major,
            voice_count: 3,
            intensity: 0.5,
            detune: 0.0,
            formant_shift: 0.0,
            midi_enabled: true,
            latency_compensation: true,
        }
    }
}