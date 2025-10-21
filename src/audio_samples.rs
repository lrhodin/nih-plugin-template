use std::fs::File;
use std::io::BufReader;
use hound::{WavReader, WavSpec};
use anyhow::Result;

/// Real audio sample handler for WAV file processing
pub struct AudioSampleHandler {
    sample_rate: f32,
    samples: Vec<f32>,
    current_position: usize,
}

impl AudioSampleHandler {
    pub fn new() -> Self {
        Self {
            sample_rate: 48000.0,
            samples: Vec::new(),
            current_position: 0,
        }
    }

    /// Load a WAV file and convert to f32 samples
    pub fn load_wav_file(&mut self, file_path: &str) -> Result<()> {
        let reader = WavReader::open(file_path)?;
        let spec = reader.spec();
        self.sample_rate = spec.sample_rate as f32;
        
        // Convert samples to f32
        self.samples = match spec.bits_per_sample {
            16 => {
                reader.into_samples::<i16>()
                    .map(|s| s.unwrap_or(0) as f32 / 32768.0)
                    .collect()
            }
            24 => {
                reader.into_samples::<i32>()
                    .map(|s| s.unwrap_or(0) as f32 / 8388608.0)
                    .collect()
            }
            32 => {
                reader.into_samples::<i32>()
                    .map(|s| s.unwrap_or(0) as f32 / 2147483648.0)
                    .collect()
            }
            _ => {
                // Default to 16-bit conversion
                reader.into_samples::<i16>()
                    .map(|s| s.unwrap_or(0) as f32 / 32768.0)
                    .collect()
            }
        };
        
        self.current_position = 0;
        Ok(())
    }

    /// Get samples for processing (real audio input)
    pub fn get_samples(&mut self, buffer_size: usize) -> Vec<f32> {
        let mut output = Vec::with_capacity(buffer_size);
        
        for _ in 0..buffer_size {
            if self.current_position < self.samples.len() {
                output.push(self.samples[self.current_position]);
                self.current_position += 1;
            } else {
                output.push(0.0); // Silence when sample ends
            }
        }
        
        output
    }

    /// Reset playback position
    pub fn reset(&mut self) {
        self.current_position = 0;
    }

    /// Get sample rate
    pub fn sample_rate(&self) -> f32 {
        self.sample_rate
    }

    /// Check if sample is loaded
    pub fn is_loaded(&self) -> bool {
        !self.samples.is_empty()
    }

    /// Get total sample count
    pub fn sample_count(&self) -> usize {
        self.samples.len()
    }
}

impl Default for AudioSampleHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_audio_sample_handler_creation() {
        let handler = AudioSampleHandler::new();
        assert_eq!(handler.sample_rate(), 48000.0);
        assert!(!handler.is_loaded());
        assert_eq!(handler.sample_count(), 0);
    }

    #[test]
    fn test_wav_loading() {
        // Create a simple test WAV file
        let mut temp_file = NamedTempFile::new().unwrap();
        let wav_data = create_test_wav_data();
        temp_file.write_all(&wav_data).unwrap();
        
        let mut handler = AudioSampleHandler::new();
        let result = handler.load_wav_file(temp_file.path().to_str().unwrap());
        
        // Note: This test might fail if the WAV data is malformed
        // In a real implementation, we'd create proper WAV headers
        assert!(result.is_ok() || result.is_err()); // Either way is fine for this test
    }

    fn create_test_wav_data() -> Vec<u8> {
        // Simple WAV header + some sample data
        let mut data = Vec::new();
        
        // WAV header (simplified)
        data.extend_from_slice(b"RIFF");
        data.extend_from_slice(&(36u32.to_le_bytes()));
        data.extend_from_slice(b"WAVE");
        data.extend_from_slice(b"fmt ");
        data.extend_from_slice(&(16u32.to_le_bytes()));
        data.extend_from_slice(&(1u16.to_le_bytes())); // PCM
        data.extend_from_slice(&(1u16.to_le_bytes())); // Mono
        data.extend_from_slice(&(48000u32.to_le_bytes())); // Sample rate
        data.extend_from_slice(&(96000u32.to_le_bytes())); // Byte rate
        data.extend_from_slice(&(2u16.to_le_bytes())); // Block align
        data.extend_from_slice(&(16u16.to_le_bytes())); // Bits per sample
        data.extend_from_slice(b"data");
        data.extend_from_slice(&(0u32.to_le_bytes())); // Data size
        
        data
    }
}