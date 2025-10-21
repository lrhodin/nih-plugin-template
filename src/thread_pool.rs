use std::sync::{Arc, Mutex};
use std::thread;
use std::collections::VecDeque;
use crossbeam_channel::{unbounded, Receiver, Sender};

/// Job type for thread pool
type Job = Box<dyn FnOnce() + Send + 'static>;

/// Thread pool for parallel processing
pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<Sender<Job>>,
}

/// Worker thread
struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl ThreadPool {
    /// Create a new thread pool with the specified number of threads
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);
        
        let (sender, receiver) = unbounded();
        let receiver = Arc::new(Mutex::new(receiver));
        
        let mut workers = Vec::with_capacity(size);
        
        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }
        
        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }
    
    /// Execute a job on the thread pool
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        self.sender.as_ref().unwrap().send(job).unwrap();
    }
    
    /// Get the number of workers in the pool
    pub fn worker_count(&self) -> usize {
        self.workers.len()
    }
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || loop {
            let job = receiver.lock().unwrap().recv();
            
            match job {
                Ok(job) => {
                    job();
                }
                Err(_) => {
                    break;
                }
            }
        });
        
        Worker { id, thread: Some(thread) }
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());
        
        for worker in &mut self.workers {
            let thread = std::mem::replace(&mut worker.thread, None);
            if let Some(thread) = thread {
                let _ = thread.join();
            }
        }
    }
}

/// Specialized thread pool for audio processing
pub struct AudioThreadPool {
    thread_pool: ThreadPool,
    audio_jobs: Arc<Mutex<VecDeque<AudioJob>>>,
}

/// Audio processing job
pub struct AudioJob {
    pub input_samples: Vec<f32>,
    pub output_samples: Vec<f32>,
    pub sample_rate: f32,
    pub timestamp: u64,
}

impl AudioThreadPool {
    pub fn new(size: usize) -> Self {
        Self {
            thread_pool: ThreadPool::new(size),
            audio_jobs: Arc::new(Mutex::new(VecDeque::new())),
        }
    }
    
    pub fn submit_audio_job(&self, job: AudioJob) {
        let audio_jobs = Arc::clone(&self.audio_jobs);
        let thread_pool = &self.thread_pool;
        
        thread_pool.execute(move || {
            // Process audio job
            let processed_job = Self::process_audio_job(job);
            
            // Store result
            if let Ok(mut jobs) = audio_jobs.lock() {
                jobs.push_back(processed_job);
            }
        });
    }
    
    fn process_audio_job(mut job: AudioJob) -> AudioJob {
        // Simple audio processing simulation
        for (i, sample) in job.input_samples.iter().enumerate() {
            if i < job.output_samples.len() {
                job.output_samples[i] = sample * 0.5; // Simple gain reduction
            }
        }
        
        job
    }
    
    pub fn get_completed_jobs(&self) -> Vec<AudioJob> {
        if let Ok(mut jobs) = self.audio_jobs.lock() {
            jobs.drain(..).collect()
        } else {
            Vec::new()
        }
    }
}

impl Default for ThreadPool {
    fn default() -> Self {
        Self::new(num_cpus::get())
    }
}

impl Default for AudioThreadPool {
    fn default() -> Self {
        Self::new(num_cpus::get())
    }
}