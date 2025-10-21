use crate::spectral_analyzer::SpectralFrame;
// Removed HarmonyType import - using array-based processing
use std::collections::HashMap;

/// Harmony generator using AI swarm intelligence
pub struct HarmonyGenerator {
    harmony_ratios: HashMap<String, Vec<f32>>, // Using string keys instead of enum
    voice_generators: Vec<VoiceGenerator>,
    formant_shifter: FormantShifter,
}

/// Individual voice generator
pub struct VoiceGenerator {
    frequency: f32,
    phase: f32,
    amplitude: f32,
    detune: f32,
}

/// Formant shifter for voice modification
pub struct FormantShifter {
    // Formant shifting implementation
}

impl HarmonyGenerator {
    pub fn new() -> Self {
        let mut harmony_ratios = HashMap::new();
        harmony_ratios.insert("Major".to_string(), vec![1.0, 1.25, 1.5]); // Root, Third, Fifth
        harmony_ratios.insert("Minor".to_string(), vec![1.0, 1.2, 1.5]);  // Root, Minor Third, Fifth
        harmony_ratios.insert("Diminished".to_string(), vec![1.0, 1.2, 1.4]);
        harmony_ratios.insert("Augmented".to_string(), vec![1.0, 1.25, 1.6]);
        harmony_ratios.insert("Suspended".to_string(), vec![1.0, 1.33, 1.5]);
        
        Self {
            harmony_ratios,
            voice_generators: Vec::new(),
            formant_shifter: FormantShifter::new(),
        }
    }
    
    pub fn generate_harmonies(
        &mut self,
        spectral_frame: &SpectralFrame,
        harmony_type: &str,
        voice_count: usize,
        intensity: f32,
        detune: f32,
        formant_shift: f32,
    ) -> Vec<f32> {
        let fundamental = spectral_frame.fundamental_frequency;
        
        // If no fundamental detected, return silence
        if fundamental < 20.0 || fundamental > 2000.0 {
            return vec![0.0; spectral_frame.magnitude_spectrum.len()];
        }
        
        let ratios = self.harmony_ratios.get(harmony_type).unwrap();
        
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
                i,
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
        voice_index: usize,
    ) -> Vec<f32> {
        let sample_rate = 48000.0; // This should be configurable
        let length = spectral_frame.magnitude_spectrum.len();
        let mut samples = vec![0.0; length];
        
        // Generate sine wave with slight detune for each voice
        let detune_offset = (voice_index as f32 - 1.0) * 0.1; // Slight detune for each voice
        let detuned_freq = frequency * (1.0 + detune_offset / 100.0);
        
        for i in 0..length {
            let t = i as f32 / sample_rate;
            samples[i] = (2.0 * std::f32::consts::PI * detuned_freq * t).sin();
        }
        
        // Apply formant shaping
        if formant_shift != 0.0 {
            samples = self.formant_shifter.shift(&samples, formant_shift);
        }
        
        // Apply intensity and envelope
        let envelope = self.calculate_envelope(length, voice_index);
        for (sample, env) in samples.iter_mut().zip(envelope.iter()) {
            *sample *= intensity * env;
        }
        
        samples
    }
    
    fn calculate_envelope(&self, length: usize, voice_index: usize) -> Vec<f32> {
        let mut envelope = vec![1.0; length];
        
        // Apply attack and release envelope
        let attack_samples = (length as f32 * 0.1) as usize; // 10% attack
        let release_samples = (length as f32 * 0.2) as usize; // 20% release
        
        // Attack phase
        for i in 0..attack_samples {
            envelope[i] = i as f32 / attack_samples as f32;
        }
        
        // Release phase
        let release_start = length - release_samples;
        for i in release_start..length {
            let release_progress = (i - release_start) as f32 / release_samples as f32;
            envelope[i] = 1.0 - release_progress;
        }
        
        // Add slight variation per voice
        for (i, env) in envelope.iter_mut().enumerate() {
            let variation = (voice_index as f32 * 0.1 * (i as f32 / length as f32)).sin() * 0.1;
            *env = (*env + variation).max(0.0).min(1.0);
        }
        
        envelope
    }
}

impl VoiceGenerator {
    pub fn new(frequency: f32, amplitude: f32) -> Self {
        Self {
            frequency,
            phase: 0.0,
            amplitude,
            detune: 0.0,
        }
    }
    
    pub fn generate_sample(&mut self, sample_rate: f32) -> f32 {
        let detuned_freq = self.frequency * (1.0 + self.detune / 100.0);
        let sample = self.amplitude * (2.0 * std::f32::consts::PI * detuned_freq * self.phase).sin();
        self.phase += detuned_freq / sample_rate;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        sample
    }
    
    pub fn set_detune(&mut self, detune: f32) {
        self.detune = detune;
    }
    
    pub fn set_amplitude(&mut self, amplitude: f32) {
        self.amplitude = amplitude;
    }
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

impl Default for HarmonyGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for VoiceGenerator {
    fn default() -> Self {
        Self::new(440.0, 1.0)
    }
}

impl Default for FormantShifter {
    fn default() -> Self {
        Self::new()
    }
}