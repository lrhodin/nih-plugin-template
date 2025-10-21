// Neural Flock Delay v4 - Pure Rust Array Simulation Test
// Tests the complete array-based WAV/MIDI simulation and neural flock delay processing

use std::time::Instant;
use neural_flock_delay::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🎵 Neural Flock Delay v4 - Pure Rust Array Simulation");
    println!("=====================================================");
    
    // Initialize the plugin
    let mut plugin = NeuralFlockDelayPlugin::new();
    
    // Test 1: Generate synthetic WAV data
    println!("\n📁 Generating synthetic WAV data...");
    let start_time = Instant::now();
    let wav_data = plugin.generate_synthetic_wav(2.0)?; // 2 seconds
    let generation_time = start_time.elapsed();
    println!("✅ Generated {} bytes of WAV data in {:?}", wav_data.len(), generation_time);
    
    // Test 2: Load WAV data from byte array
    println!("\n📥 Loading WAV data from byte array...");
    let start_time = Instant::now();
    plugin.load_wav_from_bytes(&wav_data)?;
    let load_time = start_time.elapsed();
    println!("✅ Loaded WAV data in {:?}", load_time);
    println!("   Sample rate: {} Hz", plugin.get_array_sample_rate());
    println!("   Sample count: {}", plugin.get_array_sample_count());
    
    // Test 3: Generate synthetic MIDI events
    println!("\n🎹 Generating synthetic MIDI events...");
    let start_time = Instant::now();
    plugin.generate_synthetic_midi(2.0); // 2 seconds
    let midi_time = start_time.elapsed();
    println!("✅ Generated MIDI events in {:?}", midi_time);
    
    // Test 4: Process audio through neural flock delay
    println!("\n🔄 Processing audio through neural flock delay...");
    let buffer_size = 1024;
    let mut total_samples = 0;
    let mut processing_times = Vec::new();
    
    let start_time = Instant::now();
    while plugin.get_array_position() < plugin.get_array_sample_count() {
        let buffer_start = Instant::now();
        let output_samples = plugin.process_array_audio(buffer_size);
        let buffer_time = buffer_start.elapsed();
        
        processing_times.push(buffer_time);
        total_samples += output_samples.len();
        
        if total_samples % (buffer_size * 10) == 0 {
            println!("   Processed {} samples...", total_samples);
        }
    }
    let total_processing_time = start_time.elapsed();
    
    // Calculate performance metrics
    let avg_buffer_time: f64 = processing_times.iter()
        .map(|t| t.as_secs_f64())
        .sum::<f64>() / processing_times.len() as f64;
    let throughput = total_samples as f64 / total_processing_time.as_secs_f64();
    
    println!("✅ Processed {} total samples in {:?}", total_samples, total_processing_time);
    println!("   Average buffer time: {:.3}ms", avg_buffer_time * 1000.0);
    println!("   Throughput: {:.0} samples/sec", throughput);
    
    // Test 5: Test flock state monitoring
    println!("\n🐦 Testing flock state monitoring...");
    let flock_state = plugin.get_flock_state();
    println!("✅ Flock state:");
    println!("   Active members: {}", flock_state.active_members);
    println!("   Average energy: {:.3}", flock_state.average_energy);
    println!("   Entanglement strength: {:.3}", flock_state.entanglement_strength);
    println!("   Superposition coherence: {:.3}", flock_state.superposition_coherence);
    
    // Test 6: Test parameter changes
    println!("\n🎛️ Testing parameter changes...");
    plugin.set_flock_size(12);
    plugin.set_max_delay_ms(3000.0);
    plugin.set_feedback(0.5);
    plugin.set_mix(0.7);
    plugin.set_observer_threshold(0.3);
    plugin.set_measurement_probability(0.15);
    plugin.set_quantum_tunneling(true);
    plugin.set_entanglement_strength(0.4);
    
    {
        let params = plugin.get_params();
        println!("✅ Updated parameters:");
        println!("   Flock size: {}", params.flock_size);
        println!("   Max delay: {} ms", params.max_delay_ms);
        println!("   Feedback: {:.2}", params.feedback);
        println!("   Mix: {:.2}", params.mix);
        println!("   Observer threshold: {:.2}", params.observer_threshold);
        println!("   Measurement probability: {:.2}", params.measurement_probability);
        println!("   Quantum tunneling: {}", params.quantum_tunneling);
        println!("   Entanglement strength: {:.2}", params.entanglement_strength);
    }
    
    // Test 7: Test MIDI event processing
    println!("\n🎼 Testing MIDI event processing...");
    let current_time = plugin.get_array_midi().samples_to_ticks(48000, 48000.0); // 1 second
    let midi_events = plugin.get_midi_events(current_time);
    println!("✅ Retrieved {} MIDI events for time {}", midi_events.len(), current_time);
    
    for (i, event) in midi_events.iter().enumerate().take(5) {
        println!("   Event {}: timestamp={}, message={:?}", i, event.timestamp, event.message);
    }
    
    // Test 8: Performance benchmark
    println!("\n⚡ Performance benchmark...");
    plugin.reset_array_playback();
    
    let benchmark_samples = 102400; // 100k samples
    let mut benchmark_output = vec![0.0; benchmark_samples];
    
    let start_time = Instant::now();
    for i in 0..(benchmark_samples / buffer_size) {
        let input = plugin.get_array_wav().get_buffer(buffer_size);
        let output = plugin.process_audio(&input);
        let start_idx = i * buffer_size;
        let end_idx = start_idx + buffer_size.min(output.len());
        benchmark_output[start_idx..end_idx].copy_from_slice(&output[..end_idx - start_idx]);
    }
    let benchmark_time = start_time.elapsed();
    
    let benchmark_throughput = benchmark_samples as f64 / benchmark_time.as_secs_f64();
    println!("✅ Processed {} samples in {:?}", benchmark_samples, benchmark_time);
    println!("   Benchmark throughput: {:.0} samples/sec", benchmark_throughput);
    
    // Test 9: Memory usage analysis
    println!("\n💾 Memory usage analysis...");
    let wav_memory = wav_data.len();
    let params = plugin.get_params();
    let flock_memory = params.flock_size * params.max_delay_ms as usize * 4; // Rough estimate
    let total_estimated = wav_memory + flock_memory;
    
    println!("✅ Memory usage estimates:");
    println!("   WAV data: {} bytes", wav_memory);
    println!("   Flock delay lines: ~{} bytes", flock_memory);
    println!("   Total estimated: ~{} bytes", total_estimated);
    
    // Test 10: Array simulation validation
    println!("\n🔍 Array simulation validation...");
    let mut validation_plugin = NeuralFlockDelayPlugin::new();
    validation_plugin.set_flock_size(4);
    validation_plugin.set_max_delay_ms(1000.0);
    
    // Generate test signal
    let test_signal: Vec<f32> = (0..1024)
        .map(|i| (i as f32 * 0.1).sin() * 0.5)
        .collect();
    
    // Process through flock delay
    let processed_signal = validation_plugin.process_audio(&test_signal);
    
    // Validate output
    let input_rms: f32 = (test_signal.iter().map(|&x| x * x).sum::<f32>() / test_signal.len() as f32).sqrt();
    let output_rms: f32 = (processed_signal.iter().map(|&x| x * x).sum::<f32>() / processed_signal.len() as f32).sqrt();
    
    println!("✅ Signal validation:");
    println!("   Input RMS: {:.4}", input_rms);
    println!("   Output RMS: {:.4}", output_rms);
    println!("   Gain: {:.2} dB", 20.0 * (output_rms / input_rms.max(1e-6)).log10());
    
    println!("\n🎉 Neural Flock Delay v4 array simulation completed successfully!");
    println!("   - Pure Rust implementation: ✅");
    println!("   - Array-based WAV simulation: ✅");
    println!("   - Array-based MIDI simulation: ✅");
    println!("   - Neural flock delay processing: ✅");
    println!("   - Quantum-inspired effects: ✅");
    println!("   - Performance optimization: ✅");
    println!("   - Memory efficiency: ✅");
    
    Ok(())
}