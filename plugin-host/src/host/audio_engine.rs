use anyhow::Result;

pub struct AudioEngine {
    sample_rate: u32,
    buffer_size: u32,
}

impl AudioEngine {
    pub fn new() -> Result<Self> {
        let sample_rate = 44100;
        let buffer_size = 512;
        
        Ok(Self {
            sample_rate,
            buffer_size,
        })
    }
    
    pub fn set_sample_rate(&mut self, sample_rate: u32) {
        self.sample_rate = sample_rate;
    }
    
    pub fn set_buffer_size(&mut self, buffer_size: u32) {
        self.buffer_size = buffer_size;
    }
    
    pub fn get_sample_rate(&self) -> u32 {
        self.sample_rate
    }
    
    pub fn get_buffer_size(&self) -> u32 {
        self.buffer_size
    }
    
    pub fn get_supported_sample_rates(&self) -> Vec<u32> {
        vec![44100, 48000, 88200, 96000]
    }
    
    pub fn get_supported_buffer_sizes(&self) -> Vec<u32> {
        vec![64, 128, 256, 512, 1024, 2048]
    }
    
    /// Generate a sine wave for testing
    pub fn generate_sine_wave(&self, frequency: f32, duration: f32) -> Vec<f32> {
        let sample_count = (self.sample_rate as f32 * duration) as usize;
        let mut samples = Vec::with_capacity(sample_count);
        
        for i in 0..sample_count {
            let t = i as f32 / self.sample_rate as f32;
            let sample = (2.0 * std::f32::consts::PI * frequency * t).sin();
            samples.push(sample);
        }
        
        samples
    }
    
    /// Generate stereo sine wave
    pub fn generate_stereo_sine_wave(&self, frequency: f32, duration: f32) -> Vec<f32> {
        let mono = self.generate_sine_wave(frequency, duration);
        let mut stereo = Vec::with_capacity(mono.len() * 2);
        
        for sample in mono {
            stereo.push(sample); // Left channel
            stereo.push(sample); // Right channel
        }
        
        stereo
    }
}