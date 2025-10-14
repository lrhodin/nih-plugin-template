use anyhow::Result;
use hound::{WavReader, WavWriter, WavSpec, SampleFormat};
use log::info;
use std::path::PathBuf;

/// Load audio from a WAV file
pub fn load_audio_file(file_path: &PathBuf) -> Result<Vec<f32>> {
    info!("Loading audio file: {:?}", file_path);
    
    let mut reader = WavReader::open(file_path)?;
    let spec = reader.spec();
    
    info!("Audio file spec: {}Hz, {} channels, {} bits", 
          spec.sample_rate, spec.channels, spec.bits_per_sample);
    
    let mut samples = Vec::new();
    
    match spec.sample_format {
        SampleFormat::Float => {
            for sample in reader.samples::<f32>() {
                samples.push(sample?);
            }
        }
        SampleFormat::Int => {
            for sample in reader.samples::<i32>() {
                let sample_val = sample? as f32;
                // Convert from integer to float range [-1.0, 1.0]
                let max_val = (1 << (spec.bits_per_sample - 1)) as f32;
                samples.push(sample_val / max_val);
            }
        }
    }
    
    info!("Loaded {} samples", samples.len());
    Ok(samples)
}

/// Save audio to a WAV file
pub fn save_audio_file(file_path: &PathBuf, samples: &[f32], sample_rate: u32) -> Result<()> {
    info!("Saving audio file: {:?}", file_path);
    
    let spec = WavSpec {
        channels: 2, // Stereo
        sample_rate,
        bits_per_sample: 32,
        sample_format: SampleFormat::Float,
    };
    
    let mut writer = WavWriter::create(file_path, spec)?;
    
    // Write samples as stereo pairs
    for chunk in samples.chunks(2) {
        if chunk.len() == 2 {
            writer.write_sample(chunk[0])?;
            writer.write_sample(chunk[1])?;
        } else if chunk.len() == 1 {
            // Mono sample, duplicate for stereo
            writer.write_sample(chunk[0])?;
            writer.write_sample(chunk[0])?;
        }
    }
    
    writer.finalize()?;
    info!("Saved {} samples to audio file", samples.len());
    Ok(())
}

/// Generate a test tone
pub fn generate_test_tone(frequency: f32, duration: f32, sample_rate: u32) -> Vec<f32> {
    let sample_count = (sample_rate as f32 * duration) as usize;
    let mut samples = Vec::with_capacity(sample_count * 2); // Stereo
    
    for i in 0..sample_count {
        let t = i as f32 / sample_rate as f32;
        let sample = (2.0 * std::f32::consts::PI * frequency * t).sin();
        samples.push(sample); // Left channel
        samples.push(sample); // Right channel
    }
    
    samples
}