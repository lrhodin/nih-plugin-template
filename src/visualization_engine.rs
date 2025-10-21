// Visualization engine for real-time graphics
// This is a placeholder implementation for the visualization engine

use std::sync::Arc;
use std::sync::Mutex;
use std::collections::VecDeque;

/// Visualization engine for real-time graphics
pub struct VisualizationEngine {
    spectrum_data: Arc<Mutex<VecDeque<f32>>>,
    harmony_data: Arc<Mutex<VecDeque<f32>>>,
    is_running: bool,
}

/// Visualization frame data
#[derive(Debug, Clone)]
pub struct VisualizationFrame {
    pub spectrum: Vec<f32>,
    pub harmonies: Vec<f32>,
    pub timestamp: u64,
}

impl VisualizationEngine {
    pub fn new() -> Self {
        Self {
            spectrum_data: Arc::new(Mutex::new(VecDeque::new())),
            harmony_data: Arc::new(Mutex::new(VecDeque::new())),
            is_running: false,
        }
    }
    
    pub fn start(&mut self) {
        self.is_running = true;
    }
    
    pub fn stop(&mut self) {
        self.is_running = false;
    }
    
    pub fn update_spectrum(&self, spectrum: &[f32]) {
        if let Ok(mut data) = self.spectrum_data.lock() {
            for &value in spectrum {
                data.push_back(value);
                if data.len() > 1000 { // Keep only last 1000 values
                    data.pop_front();
                }
            }
        }
    }
    
    pub fn update_harmonies(&self, harmonies: &[f32]) {
        if let Ok(mut data) = self.harmony_data.lock() {
            for &value in harmonies {
                data.push_back(value);
                if data.len() > 1000 { // Keep only last 1000 values
                    data.pop_front();
                }
            }
        }
    }
    
    pub fn get_current_frame(&self) -> Option<VisualizationFrame> {
        let spectrum_data = self.spectrum_data.lock().ok()?;
        let harmony_data = self.harmony_data.lock().ok()?;
        
        if spectrum_data.is_empty() || harmony_data.is_empty() {
            return None;
        }
        
        Some(VisualizationFrame {
            spectrum: spectrum_data.iter().cloned().collect(),
            harmonies: harmony_data.iter().cloned().collect(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
        })
    }
    
    pub fn is_running(&self) -> bool {
        self.is_running
    }
    
    pub fn clear_data(&self) {
        if let Ok(mut spectrum_data) = self.spectrum_data.lock() {
            spectrum_data.clear();
        }
        if let Ok(mut harmony_data) = self.harmony_data.lock() {
            harmony_data.clear();
        }
    }
}

impl Default for VisualizationEngine {
    fn default() -> Self {
        Self::new()
    }
}

// Mock implementation for testing
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_visualization_engine_creation() {
        let engine = VisualizationEngine::new();
        assert!(!engine.is_running());
    }
    
    #[test]
    fn test_visualization_engine_start_stop() {
        let mut engine = VisualizationEngine::new();
        assert!(!engine.is_running());
        
        engine.start();
        assert!(engine.is_running());
        
        engine.stop();
        assert!(!engine.is_running());
    }
    
    #[test]
    fn test_spectrum_update() {
        let engine = VisualizationEngine::new();
        let spectrum = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        
        engine.update_spectrum(&spectrum);
        
        let frame = engine.get_current_frame();
        assert!(frame.is_some());
        assert_eq!(frame.unwrap().spectrum.len(), 5);
    }
    
    #[test]
    fn test_harmony_update() {
        let engine = VisualizationEngine::new();
        let harmonies = vec![0.5, 1.0, 1.5, 2.0];
        
        engine.update_harmonies(&harmonies);
        
        let frame = engine.get_current_frame();
        assert!(frame.is_some());
        assert_eq!(frame.unwrap().harmonies.len(), 4);
    }
}