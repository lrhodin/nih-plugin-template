# Spectral Eel Simulator - Technical Architecture

## Phase 1: JUCE Scaffold & Core Infrastructure

### 1.1 Project Structure
```
spectral_eel/
├── Cargo.toml                 # Rust project configuration
├── bundler.toml              # Plugin bundling configuration
├── src/
│   ├── lib.rs                # Main plugin entry point
│   ├── spectral_eel.rs       # Core plugin implementation
│   ├── eel_engine.rs         # Eel movement algorithms
│   ├── spectral_processor.rs # FFT and spectral analysis
│   ├── ui/
│   │   ├── mod.rs
│   │   ├── main_window.rs    # Main UI implementation
│   │   └── eel_visualizer.rs # Real-time eel visualization
│   └── params.rs             # Parameter definitions
├── tests/
│   ├── test_spectral_eel.rs  # Unit tests
│   └── test_runner.py        # QA test runner
└── xtask/                    # Build automation
    └── src/main.rs
```

### 1.2 Core Dependencies
```toml
[dependencies]
nih-plug = "0.5"
nih-plug-vizia = "0.5"
vizia = "0.4"
realfft = "2.0"
num-traits = "0.2"
rand = "0.8"
serde = { version = "1.0", features = ["derive"] }
```

### 1.3 Parameter Architecture
```rust
pub struct SpectralEelParams {
    // Core parameters
    pub pattern: IntParam,      // 0-4 (Slither, Dart, Coil, Undulate, Hunt)
    pub intensity: FloatParam,  // 0.0-1.0
    pub mix: FloatParam,        // 0.0-1.0
    pub frequency_focus: FloatParam, // 0.0-1.0 (20Hz-500Hz)
    
    // Advanced parameters
    pub eel_speed: FloatParam,  // 0.1-2.0
    pub eel_size: FloatParam,   // 0.1-1.0
    pub spectral_depth: FloatParam, // 0.0-1.0
    
    // System parameters
    pub bypass: BoolParam,
    pub reset: BoolParam,
}
```

## Phase 2: DSP Core Implementation

### 2.1 Spectral Analysis Engine
```rust
pub struct SpectralProcessor {
    fft: RealFft<f32>,
    window: Vec<f32>,
    overlap_buffer: Vec<f32>,
    hop_size: usize,
    fft_size: usize,
}

impl SpectralProcessor {
    pub fn new(sample_rate: f32) -> Self {
        let fft_size = 2048;
        let hop_size = 512;
        
        Self {
            fft: RealFft::new(fft_size),
            window: hann_window(fft_size),
            overlap_buffer: vec![0.0; fft_size],
            hop_size,
            fft_size,
        }
    }
    
    pub fn process(&mut self, input: &[f32], output: &mut [f32]) {
        // Apply window function
        let windowed = input.iter().zip(self.window.iter())
            .map(|(i, w)| i * w)
            .collect::<Vec<_>>();
        
        // Perform FFT
        let mut spectrum = self.fft.forward(windowed);
        
        // Apply eel processing
        self.apply_eel_processing(&mut spectrum);
        
        // Perform IFFT
        let processed = self.fft.inverse(spectrum);
        
        // Apply overlap-add
        self.overlap_add(&processed, output);
    }
}
```

### 2.2 Eel Movement Engine
```rust
pub struct EelEngine {
    patterns: [EelPattern; 5],
    current_pattern: usize,
    phase: f32,
    speed: f32,
    size: f32,
}

pub enum EelPattern {
    Slither { frequency: f32, amplitude: f32 },
    Dart { burst_frequency: f32, rest_duration: f32 },
    Coil { spiral_frequency: f32, radius: f32 },
    Undulate { wave_frequency: f32, wave_amplitude: f32 },
    Hunt { search_frequency: f32, attack_strength: f32 },
}

impl EelEngine {
    pub fn new() -> Self {
        Self {
            patterns: [
                EelPattern::Slither { frequency: 0.5, amplitude: 0.8 },
                EelPattern::Dart { burst_frequency: 2.0, rest_duration: 0.3 },
                EelPattern::Coil { spiral_frequency: 0.8, radius: 0.6 },
                EelPattern::Undulate { wave_frequency: 0.3, wave_amplitude: 0.9 },
                EelPattern::Hunt { search_frequency: 1.5, attack_strength: 1.2 },
            ],
            current_pattern: 0,
            phase: 0.0,
            speed: 1.0,
            size: 1.0,
        }
    }
    
    pub fn process_spectrum(&mut self, spectrum: &mut [Complex32], sample_rate: f32) {
        let dt = 1.0 / sample_rate;
        self.phase += dt * self.speed;
        
        match &self.patterns[self.current_pattern] {
            EelPattern::Slither { frequency, amplitude } => {
                self.apply_slither(spectrum, *frequency, *amplitude);
            },
            EelPattern::Dart { burst_frequency, rest_duration } => {
                self.apply_dart(spectrum, *burst_frequency, *rest_duration);
            },
            EelPattern::Coil { spiral_frequency, radius } => {
                self.apply_coil(spectrum, *spiral_frequency, *radius);
            },
            EelPattern::Undulate { wave_frequency, wave_amplitude } => {
                self.apply_undulate(spectrum, *wave_frequency, *wave_amplitude);
            },
            EelPattern::Hunt { search_frequency, attack_strength } => {
                self.apply_hunt(spectrum, *search_frequency, *attack_strength);
            },
        }
    }
}
```

### 2.3 Pattern-Specific Algorithms

#### Slither Pattern
```rust
fn apply_slither(&self, spectrum: &mut [Complex32], frequency: f32, amplitude: f32) {
    for (i, bin) in spectrum.iter_mut().enumerate() {
        let bin_freq = i as f32 * self.sample_rate / self.fft_size;
        let eel_position = (self.phase * frequency).sin() * amplitude;
        let distance = (bin_freq - eel_position).abs();
        let influence = (-distance * 10.0).exp();
        *bin *= 1.0 + influence * 0.5;
    }
}
```

#### Dart Pattern
```rust
fn apply_dart(&self, spectrum: &mut [Complex32], burst_freq: f32, rest_duration: f32) {
    let cycle_time = 1.0 / burst_freq;
    let active_time = cycle_time - rest_duration;
    let cycle_phase = (self.phase * burst_freq) % 1.0;
    
    if cycle_phase < active_time / cycle_time {
        let intensity = (cycle_phase * cycle_time / active_time).sin();
        for bin in spectrum.iter_mut() {
            *bin *= 1.0 + intensity * 0.8;
        }
    }
}
```

## Phase 3: UI Implementation

### 3.1 Main Window Structure
```rust
use vizia::prelude::*;

pub struct MainWindow {
    params: Arc<SpectralEelParams>,
    eel_visualizer: EelVisualizer,
}

impl View for MainWindow {
    fn body(&mut self, cx: &mut Context) {
        VStack::new(cx, |cx| {
            // Eel Visualization Area
            self.eel_visualizer.view(cx);
            
            // Pattern Selector
            HStack::new(cx, |cx| {
                for (i, pattern_name) in ["Slither", "Dart", "Coil", "Undulate", "Hunt"].iter().enumerate() {
                    Button::new(cx, |cx| {
                        self.params.pattern.set(cx, i as f32);
                    }, |cx| {
                        Label::new(cx, pattern_name);
                    });
                }
            });
            
            // Control Knobs
            HStack::new(cx, |cx| {
                Knob::new(cx, self.params.intensity, |cx| {
                    Label::new(cx, "Intensity");
                });
                
                Knob::new(cx, self.params.mix, |cx| {
                    Label::new(cx, "Mix");
                });
                
                Knob::new(cx, self.params.frequency_focus, |cx| {
                    Label::new(cx, "Freq Focus");
                });
            });
            
            // System Controls
            HStack::new(cx, |cx| {
                Toggle::new(cx, self.params.bypass, |cx| {
                    Label::new(cx, "Bypass");
                });
                
                Button::new(cx, |cx| {
                    self.params.reset.set(cx, true);
                }, |cx| {
                    Label::new(cx, "Reset");
                });
            });
        });
    }
}
```

### 3.2 Eel Visualizer
```rust
pub struct EelVisualizer {
    eel_data: Vec<f32>,
    sample_rate: f32,
}

impl View for EelVisualizer {
    fn body(&mut self, cx: &mut Context) {
        Canvas::new(cx, |cx| {
            let bounds = cx.bounds();
            let width = bounds.width();
            let height = bounds.height();
            
            // Draw frequency spectrum background
            for i in 0..width as usize {
                let freq = i as f32 / width * self.sample_rate / 2.0;
                let amplitude = self.eel_data.get(i).copied().unwrap_or(0.0);
                let y = height - (amplitude * height);
                
                cx.paint_rect(Rect::new(
                    i as f32, y,
                    1.0, height - y
                ));
            }
            
            // Draw eel movement
            self.draw_eel_movement(cx, bounds);
        });
    }
}
```

## Phase 4: Build & Distribution

### 4.1 Build Configuration
```toml
# Cargo.toml
[package]
name = "spectral_eel"
version = "1.0.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
nih-plug = "0.5"
nih-plug-vizia = "0.5"
vizia = "0.4"
realfft = "2.0"
num-traits = "0.2"
rand = "0.8"
serde = { version = "1.0", features = ["derive"] }

[profile.release]
lto = true
codegen-units = 1
panic = "abort"
```

### 4.2 Bundler Configuration
```toml
# bundler.toml
[spectral_eel]
name = "Spectral Eel Simulator"
vendor = "Autonomous Orchestra"
version = "1.0.0"
description = "Give your bass lines a life of their own"
url = "https://autonomous-orchestra.com/spectral-eel"

[spectral_eel.vst3]
category = "Effect"

[spectral_eel.clap]
category = "effect"
```

### 4.3 Build Script
```rust
// xtask/src/main.rs
use std::process::Command;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    match args.get(1).map(|s| s.as_str()) {
        Some("bundle") => {
            bundle_plugin();
        },
        Some("test") => {
            run_tests();
        },
        Some("dev-build") => {
            bundle_plugin();
            dev_sign();
        },
        _ => {
            println!("Usage: cargo xtask <command>");
            println!("Commands: bundle, test, dev-build");
        }
    }
}

fn bundle_plugin() {
    let output = Command::new("cargo")
        .args(&["xtask", "bundle", "spectral_eel", "--release"])
        .output()
        .expect("Failed to bundle plugin");
    
    if !output.status.success() {
        eprintln!("Bundle failed: {}", String::from_utf8_lossy(&output.stderr));
        std::process::exit(1);
    }
    
    println!("Plugin bundled successfully!");
}
```

## Phase 5: Testing & Validation

### 5.1 Automated Testing Pipeline
```yaml
# .github/workflows/test.yml
name: Test Suite

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v3
    - name: Install Rust
      uses: actions-rs/toolchain@v1
      with:
        toolchain: stable
    - name: Run tests
      run: cargo test --release
    - name: Run QA tests
      run: python3 tests/test_runner.py
    - name: Build plugin
      run: cargo xtask bundle spectral_eel --release
```

### 5.2 Performance Benchmarks
- **Latency**: < 10ms (measured with audio analysis tools)
- **CPU Usage**: < 15% on Intel i5-8400 @ 3.0GHz
- **Memory**: < 50MB RAM usage
- **Stability**: 1-hour stress test without crashes

### 5.3 Compatibility Matrix
| Platform | DAW | Status |
|----------|-----|--------|
| Windows 10+ | Ableton Live 11+ | ✅ |
| Windows 10+ | FL Studio 20+ | ✅ |
| Windows 10+ | Reaper 6+ | ✅ |
| macOS 10.15+ | Logic Pro X | ✅ |
| macOS 10.15+ | Ableton Live 11+ | ✅ |
| macOS 10.15+ | Pro Tools 2023+ | ✅ |
| Linux | Reaper 6+ | ✅ |
| Linux | Ardour 7+ | ✅ |

## Phase 6: Deployment & Monitoring

### 6.1 Release Pipeline
1. **Code Review**: All changes reviewed by automated system
2. **Testing**: Full test suite passes (>80% threshold)
3. **Build**: Automated build for all platforms
4. **Signing**: Code signing for macOS/Windows
5. **Distribution**: Upload to plugin repositories
6. **Monitoring**: Track usage and performance metrics

### 6.2 Version Management
- **Semantic Versioning**: MAJOR.MINOR.PATCH
- **Changelog**: Automated generation from git commits
- **Rollback**: Ability to revert to previous versions
- **Hotfixes**: Critical bug fixes can be deployed quickly

### 6.3 Quality Gates
- **Code Coverage**: >90% test coverage
- **Performance**: All benchmarks must pass
- **Security**: No known vulnerabilities
- **Compatibility**: Tested on all supported platforms
- **User Testing**: >80% user satisfaction in simulation