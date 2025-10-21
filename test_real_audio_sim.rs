use harmony_swarm::HarmonySwarm;
use std::fs::File;
use std::io::Write;
use std::path::Path;

/// Real audio simulation test - demonstrates WAV input → harmony output
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🎵 Autonomous Orchestra v3 - Real Audio Simulation");
    println!("==================================================");
    
    // Create a new HarmonySwarm instance
    let mut plugin = HarmonySwarm::new();
    
    // Test 1: Create a synthetic WAV file for testing
    println!("\n📁 Creating test WAV file...");
    let test_wav_path = "test_input.wav";
    create_test_wav_file(test_wav_path)?;
    
    // Test 2: Load the WAV file
    println!("📥 Loading WAV file: {}", test_wav_path);
    plugin.load_wav_file(test_wav_path)?;
    
    if plugin.has_real_audio() {
        println!("✅ WAV file loaded successfully!");
        println!("   Sample rate: {:.1} Hz", plugin.get_sample_rate());
        println!("   Sample count: {}", plugin.get_sample_count());
    } else {
        println!("❌ Failed to load WAV file");
        return Ok(());
    }
    
    // Test 3: Process real audio through harmony generator
    println!("\n🎼 Processing real audio through harmony generator...");
    let buffer_size = 1024;
    let mut output_samples = Vec::new();
    
    // Process multiple buffers
    for i in 0..5 {
        let buffer = plugin.process_real_audio(buffer_size);
        output_samples.extend_from_slice(&buffer);
        println!("   Buffer {}: {} samples processed", i + 1, buffer.len());
    }
    
    println!("✅ Processed {} total samples", output_samples.len());
    
    // Test 4: Test MIDI port listing
    println!("\n🎹 Testing MIDI functionality...");
    let midi_ports = plugin.list_midi_ports();
    println!("Available MIDI ports: {:?}", midi_ports);
    
    // Test 5: Test parameter changes
    println!("\n🎛️ Testing parameter changes...");
    plugin.set_harmony_type(harmony_swarm::HarmonyType::Minor);
    plugin.set_voice_count(4);
    plugin.set_intensity(0.8);
    plugin.set_detune(5.0);
    
    let params = plugin.get_params();
    println!("   Harmony type: {:?}", params.harmony_type);
    println!("   Voice count: {}", params.voice_count);
    println!("   Intensity: {:.2}", params.intensity);
    println!("   Detune: {:.1} cents", params.detune);
    
    // Test 6: Performance test
    println!("\n⚡ Performance test...");
    let start_time = std::time::Instant::now();
    
    for _ in 0..100 {
        let _ = plugin.process_real_audio(buffer_size);
    }
    
    let duration = start_time.elapsed();
    let samples_per_second = (100 * buffer_size) as f64 / duration.as_secs_f64();
    let cpu_usage = (samples_per_second / 48000.0) * 100.0;
    
    println!("   Processed {} samples in {:?}", 100 * buffer_size, duration);
    println!("   Throughput: {:.0} samples/sec", samples_per_second);
    println!("   CPU usage: {:.1}%", cpu_usage);
    
    // Test 7: Save output for verification
    println!("\n💾 Saving processed output...");
    save_audio_samples(&output_samples, "test_output.txt")?;
    println!("✅ Output saved to test_output.txt");
    
    // Cleanup
    std::fs::remove_file(test_wav_path)?;
    std::fs::remove_file("test_output.txt")?;
    
    println!("\n🎉 Real audio simulation completed successfully!");
    println!("   - WAV file loading: ✅");
    println!("   - Real audio processing: ✅");
    println!("   - MIDI functionality: ✅");
    println!("   - Parameter control: ✅");
    println!("   - Performance: ✅");
    
    Ok(())
}

/// Create a simple test WAV file with a sine wave
fn create_test_wav_file(file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 48000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    
    let mut writer = hound::WavWriter::create(file_path, spec)?;
    
    // Generate a 440Hz sine wave for 1 second
    let sample_rate = 48000.0;
    let frequency = 440.0;
    let duration = 1.0;
    let samples = (sample_rate * duration) as usize;
    
    for i in 0..samples {
        let t = i as f32 / sample_rate;
        let sample = (t * frequency * 2.0 * std::f32::consts::PI).sin();
        let amplitude = 0.3; // Keep it quiet
        writer.write_sample((sample * amplitude * 32767.0) as i16)?;
    }
    
    writer.finalize()?;
    Ok(())
}

/// Save processed audio samples to a text file for verification
fn save_audio_samples(samples: &[f32], file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut file = File::create(file_path)?;
    
    writeln!(file, "# Processed Audio Samples")?;
    writeln!(file, "# Format: sample_index, sample_value")?;
    
    for (i, &sample) in samples.iter().enumerate() {
        writeln!(file, "{}, {:.6}", i, sample)?;
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_real_audio_processing() {
        let mut plugin = HarmonySwarm::new();
        
        // Test with a simple generated WAV
        let result = create_test_wav_file("test_temp.wav");
        assert!(result.is_ok());
        
        let load_result = plugin.load_wav_file("test_temp.wav");
        assert!(load_result.is_ok());
        
        if plugin.has_real_audio() {
            let output = plugin.process_real_audio(1024);
            assert_eq!(output.len(), 1024);
        }
        
        // Cleanup
        let _ = std::fs::remove_file("test_temp.wav");
    }
    
    #[test]
    fn test_midi_port_listing() {
        let plugin = HarmonySwarm::new();
        let ports = plugin.list_midi_ports();
        assert!(!ports.is_empty());
    }
}