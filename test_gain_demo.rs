use anyhow::Result;
use plugin_host::host::PluginHost;
use plugin_host::utils::audio_io;
use std::path::PathBuf;

#[tokio::main]
async fn main() -> Result<()> {
    println!("🎵 Plugin Host Gain Parameter Demo");
    println!("==================================");
    
    // Load the plugin
    let mut host = PluginHost::new()?;
    let plugin_path = PathBuf::from("target/bundled/Nih Plug Template.vst3");
    host.load_plugin(&plugin_path).await?;
    
    // Generate a test signal (440Hz sine wave)
    let test_signal = audio_io::generate_test_tone(440.0, 0.1, 44100);
    println!("Generated {} samples of 440Hz test signal", test_signal.len() / 2);
    
    // Test different gain values
    let test_gains = vec![0.0, 0.5, 1.0, 2.0];
    
    for gain in test_gains {
        println!("\n🔧 Testing gain = {}", gain);
        
        // Set the gain parameter
        host.set_parameter("gain", gain).await?;
        
        // Process the audio
        let mut output = vec![0.0; test_signal.len()];
        host.process_audio(&test_signal, &mut output).await?;
        
        // Calculate RMS (Root Mean Square) to measure signal level
        let rms: f32 = (output.iter().map(|&x| x * x).sum::<f32>() / output.len() as f32).sqrt();
        let expected_rms = (test_signal.iter().map(|&x| x * x).sum::<f32>() / test_signal.len() as f32).sqrt() * gain;
        
        println!("  Input RMS:  {:.6}", (test_signal.iter().map(|&x| x * x).sum::<f32>() / test_signal.len() as f32).sqrt());
        println!("  Output RMS: {:.6}", rms);
        println!("  Expected:   {:.6}", expected_rms);
        
        // Verify the gain is applied correctly (within 1% tolerance)
        let error = (rms - expected_rms).abs() / expected_rms.max(1e-6);
        if error < 0.01 {
            println!("  ✅ Gain test PASSED (error: {:.2}%)", error * 100.0);
        } else {
            println!("  ❌ Gain test FAILED (error: {:.2}%)", error * 100.0);
        }
        
        // Show first few samples for verification
        println!("  First 4 samples: {:?}", &output[0..4.min(output.len())]);
    }
    
    // Test silence (gain = 0)
    println!("\n🔇 Testing silence (gain = 0)");
    host.set_parameter("gain", 0.0).await?;
    let mut silence_output = vec![0.0; test_signal.len()];
    host.process_audio(&test_signal, &mut silence_output).await?;
    
    let max_amplitude = silence_output.iter().map(|&x| x.abs()).fold(0.0, f32::max);
    if max_amplitude < 1e-6 {
        println!("  ✅ Silence test PASSED (max amplitude: {:.2e})", max_amplitude);
    } else {
        println!("  ❌ Silence test FAILED (max amplitude: {:.2e})", max_amplitude);
    }
    
    // Test unity gain (gain = 1)
    println!("\n🔊 Testing unity gain (gain = 1)");
    host.set_parameter("gain", 1.0).await?;
    let mut unity_output = vec![0.0; test_signal.len()];
    host.process_audio(&test_signal, &mut unity_output).await?;
    
    let input_rms = (test_signal.iter().map(|&x| x * x).sum::<f32>() / test_signal.len() as f32).sqrt();
    let output_rms = (unity_output.iter().map(|&x| x * x).sum::<f32>() / unity_output.len() as f32).sqrt();
    let unity_error = (output_rms - input_rms).abs() / input_rms.max(1e-6);
    
    if unity_error < 0.01 {
        println!("  ✅ Unity gain test PASSED (error: {:.2}%)", unity_error * 100.0);
    } else {
        println!("  ❌ Unity gain test FAILED (error: {:.2}%)", unity_error * 100.0);
    }
    
    // Test double gain (gain = 2)
    println!("\n🔊 Testing double gain (gain = 2)");
    host.set_parameter("gain", 2.0).await?;
    let mut double_output = vec![0.0; test_signal.len()];
    host.process_audio(&test_signal, &mut double_output).await?;
    
    let expected_double_rms = input_rms * 2.0;
    let double_rms = (double_output.iter().map(|&x| x * x).sum::<f32>() / double_output.len() as f32).sqrt();
    let double_error = (double_rms - expected_double_rms).abs() / expected_double_rms.max(1e-6);
    
    if double_error < 0.01 {
        println!("  ✅ Double gain test PASSED (error: {:.2}%)", double_error * 100.0);
    } else {
        println!("  ❌ Double gain test FAILED (error: {:.2}%)", double_error * 100.0);
    }
    
    println!("\n🎉 All gain parameter tests completed!");
    
    Ok(())
}