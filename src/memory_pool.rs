use std::collections::VecDeque;
use std::sync::Mutex;

/// Memory pool for efficient buffer management
pub struct MemoryPool<T> {
    pool: Mutex<VecDeque<Vec<T>>>,
    buffer_size: usize,
    max_pool_size: usize,
}

impl<T> MemoryPool<T> {
    /// Create a new memory pool with specified buffer size
    pub fn new(buffer_size: usize) -> Self {
        Self {
            pool: Mutex::new(VecDeque::new()),
            buffer_size,
            max_pool_size: 10, // Maximum number of buffers to keep in pool
        }
    }
    
    /// Create a new memory pool with custom max pool size
    pub fn with_max_size(buffer_size: usize, max_pool_size: usize) -> Self {
        Self {
            pool: Mutex::new(VecDeque::new()),
            buffer_size,
            max_pool_size,
        }
    }
    
    /// Get a buffer from the pool
    pub fn get_buffer(&self) -> Vec<T> {
        let mut pool = self.pool.lock().unwrap();
        pool.pop_front().unwrap_or_else(|| Vec::with_capacity(self.buffer_size))
    }
    
    /// Return a buffer to the pool
    pub fn return_buffer(&self, mut buffer: Vec<T>) {
        buffer.clear();
        let mut pool = self.pool.lock().unwrap();
        
        // Only keep buffers if pool is not full
        if pool.len() < self.max_pool_size {
            pool.push_back(buffer);
        }
    }
    
    /// Get the current pool size
    pub fn pool_size(&self) -> usize {
        self.pool.lock().unwrap().len()
    }
    
    /// Clear the entire pool
    pub fn clear(&self) {
        let mut pool = self.pool.lock().unwrap();
        pool.clear();
    }
}

/// Specialized memory pool for audio buffers
pub struct AudioBufferPool {
    memory_pool: MemoryPool<f32>,
    sample_rate: f32,
    channels: usize,
}

impl AudioBufferPool {
    pub fn new(buffer_size: usize, sample_rate: f32, channels: usize) -> Self {
        Self {
            memory_pool: MemoryPool::new(buffer_size),
            sample_rate,
            channels,
        }
    }
    
    pub fn get_audio_buffer(&self) -> Vec<f32> {
        self.memory_pool.get_buffer()
    }
    
    pub fn return_audio_buffer(&self, buffer: Vec<f32>) {
        self.memory_pool.return_buffer(buffer);
    }
    
    pub fn get_sample_rate(&self) -> f32 {
        self.sample_rate
    }
    
    pub fn get_channels(&self) -> usize {
        self.channels
    }
    
    pub fn pool_size(&self) -> usize {
        self.memory_pool.pool_size()
    }
}

/// Memory pool for spectral analysis buffers
pub struct SpectralBufferPool {
    memory_pool: MemoryPool<f32>,
    fft_size: usize,
}

impl SpectralBufferPool {
    pub fn new(fft_size: usize) -> Self {
        Self {
            memory_pool: MemoryPool::new(fft_size),
            fft_size,
        }
    }
    
    pub fn get_spectral_buffer(&self) -> Vec<f32> {
        self.memory_pool.get_buffer()
    }
    
    pub fn return_spectral_buffer(&self, buffer: Vec<f32>) {
        self.memory_pool.return_buffer(buffer);
    }
    
    pub fn get_fft_size(&self) -> usize {
        self.fft_size
    }
    
    pub fn pool_size(&self) -> usize {
        self.memory_pool.pool_size()
    }
}

/// Memory pool for MIDI events
pub struct MidiEventPool {
    memory_pool: MemoryPool<u8>,
    event_size: usize,
}

impl MidiEventPool {
    pub fn new(event_size: usize) -> Self {
        Self {
            memory_pool: MemoryPool::new(event_size),
            event_size,
        }
    }
    
    pub fn get_midi_buffer(&self) -> Vec<u8> {
        self.memory_pool.get_buffer()
    }
    
    pub fn return_midi_buffer(&self, buffer: Vec<u8>) {
        self.memory_pool.return_buffer(buffer);
    }
    
    pub fn get_event_size(&self) -> usize {
        self.event_size
    }
    
    pub fn pool_size(&self) -> usize {
        self.memory_pool.pool_size()
    }
}

impl<T> Default for MemoryPool<T> {
    fn default() -> Self {
        Self::new(1024)
    }
}

impl Default for AudioBufferPool {
    fn default() -> Self {
        Self::new(1024, 48000.0, 1)
    }
}

impl Default for SpectralBufferPool {
    fn default() -> Self {
        Self::new(4096)
    }
}

impl Default for MidiEventPool {
    fn default() -> Self {
        Self::new(3) // Typical MIDI message size
    }
}