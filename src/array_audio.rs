// Pure-Rust array-based audio simulation
// No external dependencies - all audio processing via byte arrays

use std::collections::VecDeque;
use anyhow::Result;

/// Pure-Rust WAV file simulation using byte arrays
/// Simulates 48kHz, 16-bit stereo WAV files without file I/O
pub struct ArrayWavSimulator {
    sample_rate: f32,
    channels: u16,
    bits_per_sample: u16,
    samples: Vec<f32>,
    position: usize,
}

impl ArrayWavSimulator {
    pub fn new(sample_rate: f32, channels: u16, bits_per_sample: u16) -> Self {
        Self {
            sample_rate,
            channels,
            bits_per_sample,
            samples: Vec::new(),
            position: 0,
        }
    }

    /// Generate synthetic WAV data as byte array
    pub fn generate_synthetic_wav(&mut self, duration_seconds: f32) -> Result<Vec<u8>> {
        let sample_count = (self.sample_rate * duration_seconds) as usize;
        let total_samples = sample_count * self.channels as usize;
        
        // Generate synthetic audio data (sine wave + noise)
        self.samples.clear();
        for i in 0..total_samples {
            let t = i as f32 / self.sample_rate;
            let frequency = 440.0 + (i as f32 * 0.1); // Sweeping frequency
            let amplitude = 0.5 * (1.0 + 0.1 * (t * 2.0).sin()); // Modulated amplitude
            let noise = 0.05 * (rand::random::<f32>() - 0.5);
            let sample = amplitude * (2.0 * std::f32::consts::PI * frequency * t).sin() + noise;
            self.samples.push(sample);
        }

        // Convert to 16-bit PCM byte array
        let mut wav_bytes = Vec::new();
        
        // WAV header (44 bytes)
        wav_bytes.extend_from_slice(b"RIFF");
        let file_size = 36 + (total_samples * 2) as u32;
        wav_bytes.extend_from_slice(&file_size.to_le_bytes());
        wav_bytes.extend_from_slice(b"WAVE");
        wav_bytes.extend_from_slice(b"fmt ");
        wav_bytes.extend_from_slice(&16u32.to_le_bytes()); // fmt chunk size
        wav_bytes.extend_from_slice(&1u16.to_le_bytes());  // PCM format
        wav_bytes.extend_from_slice(&self.channels.to_le_bytes());
        wav_bytes.extend_from_slice(&(self.sample_rate as u32).to_le_bytes());
        let byte_rate = (self.sample_rate * self.channels as f32 * self.bits_per_sample as f32 / 8.0) as u32;
        wav_bytes.extend_from_slice(&byte_rate.to_le_bytes());
        wav_bytes.extend_from_slice(&(self.channels * self.bits_per_sample / 8).to_le_bytes());
        wav_bytes.extend_from_slice(&self.bits_per_sample.to_le_bytes());
        wav_bytes.extend_from_slice(b"data");
        let data_size = (total_samples * 2) as u32;
        wav_bytes.extend_from_slice(&data_size.to_le_bytes());

        // Convert samples to 16-bit PCM
        for &sample in &self.samples {
            let pcm_sample = (sample * 32767.0).clamp(-32768.0, 32767.0) as i16;
            wav_bytes.extend_from_slice(&pcm_sample.to_le_bytes());
        }

        Ok(wav_bytes)
    }

    /// Load WAV data from byte array
    pub fn load_from_bytes(&mut self, wav_bytes: &[u8]) -> Result<()> {
        if wav_bytes.len() < 44 {
            return Err(anyhow::anyhow!("Invalid WAV file - too short"));
        }

        // Parse WAV header
        let sample_rate = u32::from_le_bytes([wav_bytes[24], wav_bytes[25], wav_bytes[26], wav_bytes[27]]) as f32;
        let channels = u16::from_le_bytes([wav_bytes[22], wav_bytes[23]]);
        let bits_per_sample = u16::from_le_bytes([wav_bytes[34], wav_bytes[35]]);
        
        self.sample_rate = sample_rate;
        self.channels = channels;
        self.bits_per_sample = bits_per_sample;

        // Extract audio data (skip 44-byte header)
        let audio_data = &wav_bytes[44..];
        self.samples.clear();

        if bits_per_sample == 16 {
            for chunk in audio_data.chunks(2) {
                if chunk.len() == 2 {
                    let sample = i16::from_le_bytes([chunk[0], chunk[1]]) as f32 / 32768.0;
                    self.samples.push(sample);
                }
            }
        }

        self.position = 0;
        Ok(())
    }

    /// Get next audio buffer
    pub fn get_buffer(&mut self, buffer_size: usize) -> Vec<f32> {
        let mut buffer = Vec::new();
        let samples_needed = buffer_size * self.channels as usize;
        
        for _ in 0..samples_needed {
            if self.position < self.samples.len() {
                buffer.push(self.samples[self.position]);
                self.position += 1;
            } else {
                buffer.push(0.0); // Silence when past end
            }
        }
        
        buffer
    }

    /// Get current position in samples
    pub fn position(&self) -> usize {
        self.position
    }

    /// Get total sample count
    pub fn total_samples(&self) -> usize {
        self.samples.len()
    }

    /// Reset position to beginning
    pub fn reset(&mut self) {
        self.position = 0;
    }
}

/// Pure-Rust MIDI simulation using byte arrays
pub struct ArrayMidiSimulator {
    events: VecDeque<MidiEvent>,
    current_time: u64,
    tempo: f32,
}

#[derive(Debug, Clone)]
pub struct MidiEvent {
    pub timestamp: u64,
    pub message: Vec<u8>,
}

impl ArrayMidiSimulator {
    pub fn new() -> Self {
        Self {
            events: VecDeque::new(),
            current_time: 0,
            tempo: 120.0,
        }
    }

    /// Generate synthetic MIDI events
    pub fn generate_synthetic_midi(&mut self, duration_seconds: f32) {
        let ticks_per_second = 480.0; // Standard MIDI resolution
        let total_ticks = (duration_seconds * ticks_per_second) as u64;
        
        // Generate note on/off events
        for tick in (0..total_ticks).step_by(480) { // Every second
            let note = 60 + (tick / 480) % 12; // C major scale
            let velocity = 80 + ((tick / 120) % 40) as u8; // Varying velocity
            
            // Note on
            self.events.push_back(MidiEvent {
                timestamp: tick,
                message: vec![0x90, note as u8, velocity], // Channel 1, note on
            });
            
            // Note off (after 0.5 seconds)
            let off_tick = tick + 240;
            if off_tick < total_ticks {
                self.events.push_back(MidiEvent {
                    timestamp: off_tick,
                    message: vec![0x80, note as u8, 0], // Channel 1, note off
                });
            }
        }

        // Generate control change events
        for tick in (0..total_ticks).step_by(120) { // Every 0.25 seconds
            let cc_number = 1; // Modulation wheel
            let cc_value = ((tick / 60) % 128) as u8;
            
            self.events.push_back(MidiEvent {
                timestamp: tick,
                message: vec![0xB0, cc_number, cc_value], // Channel 1, CC
            });
        }
    }

    /// Get MIDI events up to current time
    pub fn get_events(&mut self, current_time: u64) -> Vec<MidiEvent> {
        let mut result = Vec::new();
        
        while let Some(event) = self.events.front() {
            if event.timestamp <= current_time {
                result.push(self.events.pop_front().unwrap());
            } else {
                break;
            }
        }
        
        self.current_time = current_time;
        result
    }

    /// Convert time in samples to MIDI ticks
    pub fn samples_to_ticks(&self, samples: usize, sample_rate: f32) -> u64 {
        let seconds = samples as f32 / sample_rate;
        let ticks_per_second = 480.0;
        (seconds * ticks_per_second) as u64
    }
}

// Simple random number generator for pure Rust
mod rand {
    static mut SEED: u64 = 12345;
    
    pub fn random<T>() -> T 
    where 
        T: From<f32>
    {
        unsafe {
            SEED = SEED.wrapping_mul(1103515245).wrapping_add(12345);
            let normalized = (SEED >> 16) as f32 / 65536.0;
            T::from(normalized)
        }
    }
}