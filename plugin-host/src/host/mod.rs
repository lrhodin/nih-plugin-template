pub mod vst3_host;
pub mod audio_engine;

use anyhow::Result;
use log::info;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct PluginHost {
    vst3_host: Option<vst3_host::Vst3Host>,
    audio_engine: Arc<Mutex<audio_engine::AudioEngine>>,
}

impl PluginHost {
    pub fn new() -> Result<Self> {
        let audio_engine = Arc::new(Mutex::new(audio_engine::AudioEngine::new()?));
        
        Ok(Self {
            vst3_host: None,
            audio_engine,
        })
    }
    
    pub async fn load_plugin(&mut self, plugin_path: &PathBuf) -> Result<()> {
        info!("Loading plugin from: {:?}", plugin_path);
        
        if plugin_path.extension().and_then(|s| s.to_str()) == Some("vst3") {
            self.load_vst3_plugin(plugin_path).await?;
        } else if plugin_path.extension().and_then(|s| s.to_str()) == Some("clap") {
            return Err(anyhow::anyhow!("CLAP support not yet implemented"));
        } else {
            return Err(anyhow::anyhow!("Unsupported plugin format. Only .vst3 and .clap are supported"));
        }
        
        Ok(())
    }
    
    async fn load_vst3_plugin(&mut self, plugin_path: &PathBuf) -> Result<()> {
        let mut vst3_host = vst3_host::Vst3Host::new(plugin_path).await?;
        vst3_host.load_plugin().await?;
        self.vst3_host = Some(vst3_host);
        info!("VST3 plugin loaded successfully");
        Ok(())
    }
    
    pub async fn process_audio(&mut self, input: &[f32], output: &mut [f32]) -> Result<()> {
        if let Some(ref mut vst3_host) = self.vst3_host {
            vst3_host.process_audio(input, output).await?;
        } else {
            // If no plugin loaded, just copy input to output
            output.copy_from_slice(input);
        }
        Ok(())
    }
    
    pub async fn set_parameter(&mut self, parameter_id: &str, value: f32) -> Result<()> {
        if let Some(ref mut vst3_host) = self.vst3_host {
            vst3_host.set_parameter(parameter_id, value).await?;
        }
        Ok(())
    }
    
    pub async fn get_parameter(&mut self, parameter_id: &str) -> Result<f32> {
        if let Some(ref mut vst3_host) = self.vst3_host {
            vst3_host.get_parameter(parameter_id).await
        } else {
            Ok(0.0)
        }
    }
    
    pub async fn get_parameter_info(&mut self) -> Result<Vec<(String, f32, f32)>> {
        if let Some(ref mut vst3_host) = self.vst3_host {
            vst3_host.get_parameter_info().await
        } else {
            Ok(vec![])
        }
    }
}