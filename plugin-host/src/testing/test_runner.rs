use anyhow::Result;
use log::{info, error};
use std::path::PathBuf;
use crate::host::PluginHost;
use crate::utils::audio_io;

pub struct TestRunner {
    host: PluginHost,
}

impl TestRunner {
    pub fn new(host: PluginHost) -> Self {
        Self { host }
    }
    
    /// Run basic audio processing test
    pub async fn run_basic_test(
        &mut self,
        input_file: Option<PathBuf>,
        output_file: Option<PathBuf>,
        duration: f64,
    ) -> Result<()> {
        info!("Running basic audio processing test");
        
        // Generate test audio if no input file provided
        let input_audio = if let Some(input_path) = input_file {
            audio_io::load_audio_file(&input_path)?
        } else {
            // Generate a 440Hz sine wave for testing
            let sample_rate = 44100;
            let sample_count = (sample_rate as f32 * duration as f32) as usize;
            let mut samples = Vec::with_capacity(sample_count * 2); // Stereo
            
            for i in 0..sample_count {
                let t = i as f32 / sample_rate as f32;
                let sample = (2.0 * std::f32::consts::PI * 440.0 * t).sin();
                samples.push(sample); // Left channel
                samples.push(sample); // Right channel
            }
            
            samples
        };
        
        info!("Generated {} samples of test audio", input_audio.len() / 2);
        
        // Process audio through the plugin
        let mut output_audio = vec![0.0; input_audio.len()];
        self.host.process_audio(&input_audio, &mut output_audio).await?;
        
        // Save output if requested
        if let Some(output_path) = output_file {
            audio_io::save_audio_file(&output_path, &output_audio, 44100)?;
            info!("Saved processed audio to: {:?}", output_path);
        }
        
        info!("Basic audio processing test completed successfully");
        Ok(())
    }
    
    /// Run comprehensive validation tests
    pub async fn run_validation_tests(&mut self, output_dir: &PathBuf) -> Result<()> {
        info!("Running comprehensive validation tests");
        
        // Create output directory if it doesn't exist
        std::fs::create_dir_all(output_dir)?;
        
        // Test 1: Parameter functionality
        self.test_parameter_functionality(output_dir).await?;
        
        // Test 2: Gain parameter specific tests
        self.test_gain_parameter(output_dir).await?;
        
        // Test 3: Audio processing tests
        self.test_audio_processing(output_dir).await?;
        
        info!("All validation tests completed successfully");
        Ok(())
    }
    
    async fn test_parameter_functionality(&mut self, _output_dir: &PathBuf) -> Result<()> {
        info!("Testing parameter functionality");
        
        // Get parameter info
        let param_info = self.host.get_parameter_info().await?;
        info!("Found {} parameters", param_info.len());
        
        for (name, current_value, default_value) in param_info {
            info!("Parameter: {} = {} (default: {})", name, current_value, default_value);
        }
        
        Ok(())
    }
    
    async fn test_gain_parameter(&mut self, _output_dir: &PathBuf) -> Result<()> {
        info!("Testing gain parameter functionality");
        
        // Test different gain values
        let test_values = vec![0.0, 0.5, 1.0, 2.0, 5.0];
        
        for gain in test_values {
            info!("Testing gain = {}", gain);
            
            // Set the gain parameter
            self.host.set_parameter("gain", gain).await?;
            
            // Verify the parameter was set correctly
            let actual_gain = self.host.get_parameter("gain").await?;
            if (actual_gain - gain).abs() > 0.001 {
                error!("Gain parameter mismatch: expected {}, got {}", gain, actual_gain);
                return Err(anyhow::anyhow!("Gain parameter test failed"));
            }
            
            // Test audio processing with this gain
            let input = vec![1.0, 1.0, 0.5, 0.5, 0.0, 0.0]; // Stereo test signal
            let mut output = vec![0.0; input.len()];
            self.host.process_audio(&input, &mut output).await?;
            
            // Verify the output is scaled correctly
            for (i, &expected) in input.iter().enumerate() {
                let actual = output[i];
                let expected_scaled = expected * gain;
                if (actual - expected_scaled).abs() > 0.001 {
                    error!("Audio processing mismatch at sample {}: expected {}, got {}", 
                           i, expected_scaled, actual);
                    return Err(anyhow::anyhow!("Audio processing test failed"));
                }
            }
            
            info!("Gain = {} test passed", gain);
        }
        
        info!("Gain parameter tests completed successfully");
        Ok(())
    }
    
    async fn test_audio_processing(&mut self, _output_dir: &PathBuf) -> Result<()> {
        info!("Testing audio processing");
        
        // Test with silence (gain = 0)
        self.host.set_parameter("gain", 0.0).await?;
        let silence_input = vec![1.0, 1.0, 0.5, 0.5];
        let mut silence_output = vec![0.0; silence_input.len()];
        self.host.process_audio(&silence_input, &mut silence_output).await?;
        
        // Verify silence output
        for &sample in &silence_output {
            if sample.abs() > 0.001 {
                error!("Expected silence but got non-zero sample: {}", sample);
                return Err(anyhow::anyhow!("Silence test failed"));
            }
        }
        info!("Silence test passed");
        
        // Test with unity gain (gain = 1)
        self.host.set_parameter("gain", 1.0).await?;
        let unity_input = vec![1.0, 1.0, 0.5, 0.5];
        let mut unity_output = vec![0.0; unity_input.len()];
        self.host.process_audio(&unity_input, &mut unity_output).await?;
        
        // Verify unity gain
        for (i, &expected) in unity_input.iter().enumerate() {
            let actual = unity_output[i];
            if (actual - expected).abs() > 0.001 {
                error!("Unity gain test failed at sample {}: expected {}, got {}", 
                       i, expected, actual);
                return Err(anyhow::anyhow!("Unity gain test failed"));
            }
        }
        info!("Unity gain test passed");
        
        // Test with double gain (gain = 2)
        self.host.set_parameter("gain", 2.0).await?;
        let double_input = vec![1.0, 1.0, 0.5, 0.5];
        let mut double_output = vec![0.0; double_input.len()];
        self.host.process_audio(&double_input, &mut double_output).await?;
        
        // Verify double gain
        for (i, &expected) in double_input.iter().enumerate() {
            let actual = double_output[i];
            let expected_doubled = expected * 2.0;
            if (actual - expected_doubled).abs() > 0.001 {
                error!("Double gain test failed at sample {}: expected {}, got {}", 
                       i, expected_doubled, actual);
                return Err(anyhow::anyhow!("Double gain test failed"));
            }
        }
        info!("Double gain test passed");
        
        info!("Audio processing tests completed successfully");
        Ok(())
    }
}