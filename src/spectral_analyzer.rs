use rustfft::{FftPlanner, num_complex::Complex};
use std::sync::Arc;

/// Spectral analysis result
#[derive(Debug, Clone)]
pub struct SpectralFrame {
    pub magnitude_spectrum: Vec<f32>,
    pub fundamental_frequency: f32,
    pub formants: Vec<f32>,
    pub timestamp: u64,
}

/// Spectral analyzer for real-time audio analysis
pub struct SpectralAnalyzer {
    fft_planner: FftPlanner<f32>,
    fft_size: usize,
    window_function: Vec<f32>,
    overlap_factor: f32,
    hop_size: usize,
    sample_rate: f32,
}

impl SpectralAnalyzer {
    pub fn new(fft_size: usize, overlap_factor: f32) -> Self {
        let mut planner = FftPlanner::new();
        let _fft = planner.plan_fft_forward(fft_size);
        
        // Create Hann window
        let window_function = (0..fft_size)
            .map(|i| 0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / fft_size as f32).cos()))
            .collect();
            
        let hop_size = (fft_size as f32 * (1.0 - overlap_factor)) as usize;
        
        Self {
            fft_planner: planner,
            fft_size,
            window_function,
            overlap_factor,
            hop_size,
            sample_rate: 48000.0, // Default sample rate
        }
    }
    
    pub fn set_sample_rate(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate;
    }
    
    pub fn analyze(&mut self, audio_buffer: &[f32]) -> SpectralFrame {
        let mut windowed = audio_buffer.to_vec();
        
        // Ensure we have enough samples
        if windowed.len() < self.fft_size {
            windowed.resize(self.fft_size, 0.0);
        }
        
        // Apply window function
        for (sample, window) in windowed.iter_mut().zip(self.window_function.iter()) {
            *sample *= window;
        }
        
        // Convert to complex numbers
        let mut complex_buffer: Vec<Complex<f32>> = windowed
            .iter()
            .map(|&x| Complex::new(x, 0.0))
            .collect();
            
        // Perform FFT
        let fft = self.fft_planner.plan_fft_forward(self.fft_size);
        fft.process(&mut complex_buffer);
        
        // Calculate magnitude spectrum
        let magnitude_spectrum: Vec<f32> = complex_buffer
            .iter()
            .map(|c| c.norm())
            .collect();
            
        // Detect fundamental frequency
        let fundamental = self.detect_fundamental(&magnitude_spectrum);
        
        // Detect formants
        let formants = self.detect_formants(&magnitude_spectrum);
        
        SpectralFrame {
            magnitude_spectrum,
            fundamental_frequency: fundamental,
            formants,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
        }
    }
    
    fn detect_fundamental(&self, spectrum: &[f32]) -> f32 {
        // Find peak in low frequency range (20Hz - 2000Hz)
        let bin_size = self.sample_rate / self.fft_size as f32;
        let min_bin = (20.0 / bin_size) as usize;
        let max_bin = (2000.0 / bin_size) as usize;
        
        let mut max_magnitude = 0.0;
        let mut peak_bin = min_bin;
        
        for bin in min_bin..max_bin.min(spectrum.len()) {
            if spectrum[bin] > max_magnitude {
                max_magnitude = spectrum[bin];
                peak_bin = bin;
            }
        }
        
        // If no significant peak found, return 0
        if max_magnitude < 0.01 {
            0.0
        } else {
            peak_bin as f32 * bin_size
        }
    }
    
    fn detect_formants(&self, spectrum: &[f32]) -> Vec<f32> {
        // Detect formant frequencies using peak picking
        let mut formants = Vec::new();
        let bin_size = self.sample_rate / self.fft_size as f32;
        
        // Look for peaks in different frequency ranges
        let formant_ranges = [(200.0, 800.0), (800.0, 2000.0), (2000.0, 4000.0)];
        
        for (min_freq, max_freq) in formant_ranges {
            let min_bin = (min_freq / bin_size) as usize;
            let max_bin = (max_freq / bin_size) as usize;
            
            let mut max_magnitude = 0.0;
            let mut peak_bin = min_bin;
            
            for bin in min_bin..max_bin.min(spectrum.len()) {
                if spectrum[bin] > max_magnitude {
                    max_magnitude = spectrum[bin];
                    peak_bin = bin;
                }
            }
            
            if max_magnitude > 0.1 { // Threshold for formant detection
                formants.push(peak_bin as f32 * bin_size);
            }
        }
        
        formants
    }
    
    pub fn get_fft_size(&self) -> usize {
        self.fft_size
    }
    
    pub fn get_hop_size(&self) -> usize {
        self.hop_size
    }
    
    pub fn get_frequency_resolution(&self) -> f32 {
        self.sample_rate / self.fft_size as f32
    }
}

impl Default for SpectralAnalyzer {
    fn default() -> Self {
        Self::new(4096, 0.75)
    }
}