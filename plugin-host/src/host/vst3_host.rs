use anyhow::Result;
use log::info;
use std::path::PathBuf;
use std::collections::HashMap;

/// Mock VST3 host for testing plugin functionality without requiring VST3 SDK
pub struct Vst3Host {
    plugin_path: PathBuf,
    is_loaded: bool,
    parameters: HashMap<String, f32>,
    sample_rate: u32,
    buffer_size: u32,
}

impl Vst3Host {
    pub async fn new(plugin_path: &PathBuf) -> Result<Self> {
        info!("Mock VST3 Host: Initializing for plugin: {:?}", plugin_path);
        
        // Check if the plugin file exists
        if !plugin_path.exists() {
            return Err(anyhow::anyhow!("Plugin file not found: {:?}", plugin_path));
        }
        
        // Check if it's a VST3 plugin
        if plugin_path.extension().and_then(|s| s.to_str()) != Some("vst3") {
            return Err(anyhow::anyhow!("Not a VST3 plugin: {:?}", plugin_path));
        }
        
        let mut host = Self {
            plugin_path: plugin_path.clone(),
            is_loaded: false,
            parameters: HashMap::new(),
            sample_rate: 44100,
            buffer_size: 512,
        };
        
        // Initialize with default parameters for nih-plug template
        host.initialize_default_parameters();
        
        Ok(host)
    }
    
    fn initialize_default_parameters(&mut self) {
        // Based on the nih-plug template, we know it has a gain parameter
        self.parameters.insert("gain".to_string(), 1.0);
        info!("Mock VST3 Host: Initialized with default parameters");
    }
    
    pub async fn load_plugin(&mut self) -> Result<()> {
        info!("Mock VST3 Host: Loading plugin from {:?}", self.plugin_path);
        
        // Simulate plugin loading
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        
        self.is_loaded = true;
        info!("Mock VST3 Host: Plugin loaded successfully");
        Ok(())
    }
    
    pub async fn process_audio(&mut self, input: &[f32], output: &mut [f32]) -> Result<()> {
        if !self.is_loaded {
            return Err(anyhow::anyhow!("Plugin not loaded"));
        }
        
        // Get the current gain value
        let gain = self.parameters.get("gain").copied().unwrap_or(1.0);
        
        // Apply gain to the audio
        for (i, &sample) in input.iter().enumerate() {
            if i < output.len() {
                output[i] = sample * gain;
            }
        }
        
        Ok(())
    }
    
    pub async fn set_parameter(&mut self, parameter_id: &str, value: f32) -> Result<()> {
        if !self.is_loaded {
            return Err(anyhow::anyhow!("Plugin not loaded"));
        }
        
        // Clamp the value to reasonable range (0.0 to 10.0 for gain)
        let clamped_value = value.clamp(0.0, 10.0);
        
        self.parameters.insert(parameter_id.to_string(), clamped_value);
        info!("Mock VST3 Host: Set parameter '{}' to {}", parameter_id, clamped_value);
        Ok(())
    }
    
    pub async fn get_parameter(&mut self, parameter_id: &str) -> Result<f32> {
        if !self.is_loaded {
            return Err(anyhow::anyhow!("Plugin not loaded"));
        }
        
        Ok(self.parameters.get(parameter_id).copied().unwrap_or(0.0))
    }
    
    pub async fn get_parameter_info(&mut self) -> Result<Vec<(String, f32, f32)>> {
        if !self.is_loaded {
            return Err(anyhow::anyhow!("Plugin not loaded"));
        }
        
        // Return parameter info: (name, current_value, default_value)
        let mut info = Vec::new();
        for (name, &value) in &self.parameters {
            let default_value = if name == "gain" { 1.0 } else { 0.0 };
            info.push((name.clone(), value, default_value));
        }
        
        Ok(info)
    }
    
    pub fn is_loaded(&self) -> bool {
        self.is_loaded
    }
    
    pub fn get_plugin_path(&self) -> &PathBuf {
        &self.plugin_path
    }
}