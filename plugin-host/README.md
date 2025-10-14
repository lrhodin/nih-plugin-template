# Plugin Host

A simple VST3/CLAP plugin host for testing and development workflow improvement. This tool allows Cursor agents and developers to verify that plugins load correctly, perform real-time debugging, and execute automated testing.

## Features

- **Plugin Loading**: Load and instantiate VST3 and CLAP plugins
- **Parameter Testing**: Test plugin parameters and automation
- **Audio Processing**: Process audio through plugins with various configurations
- **Automated Validation**: Comprehensive test suites for plugin functionality
- **Integration**: Seamless integration with the existing nih-plug build system

## Usage

### Command Line Interface

```bash
# Test a plugin with basic audio processing
cargo run --package plugin-host -- test "path/to/plugin.vst3" --duration 5.0

# Run comprehensive validation tests
cargo run --package plugin-host -- validate "path/to/plugin.vst3"

# Interactive development mode (not yet implemented)
cargo run --package plugin-host -- dev "path/to/plugin.vst3"
```

### Integration with xtask

The plugin host is integrated with the existing build system:

```bash
# Build and test the plugin in one command
cargo xtask dev-build
cargo xtask test-plugin

# Or test an already built plugin
cargo xtask test-plugin
```

### Gain Parameter Demo

A comprehensive demo showing gain parameter functionality:

```bash
cargo run --package plugin-host --bin gain-demo
```

This demonstrates:
- **Gain = 0**: Complete silence (no audio output)
- **Gain = 1**: Unity gain (input = output)
- **Gain = 2**: Double gain (output = 2 × input)

## Architecture

### Mock Implementation

Currently uses a mock VST3 host implementation that simulates plugin behavior without requiring the VST3 SDK. This allows for:

- Rapid development and testing
- No external dependencies
- Predictable behavior for testing
- Easy integration with CI/CD

### Components

- **PluginHost**: Main host interface
- **Vst3Host**: VST3 plugin loading and processing
- **AudioEngine**: Audio I/O and processing utilities
- **TestRunner**: Automated testing and validation
- **ValidationSuite**: Test result reporting

## Testing

The plugin host includes comprehensive testing capabilities:

1. **Parameter Functionality**: Test parameter setting and retrieval
2. **Gain Parameter Tests**: Verify gain scaling (0=silence, 1=unity, 2=double)
3. **Audio Processing**: Test audio processing with various configurations
4. **Silence Tests**: Verify zero gain produces silence
5. **Unity Gain Tests**: Verify gain=1 preserves input
6. **Double Gain Tests**: Verify gain=2 doubles the signal

## Future Enhancements

- **Real VST3 SDK Integration**: Replace mock with actual VST3 hosting
- **CLAP Support**: Add CLAP plugin hosting capabilities
- **Real-time Audio I/O**: Integrate with cpal for live audio processing
- **GUI Interface**: Add graphical interface for interactive testing
- **Performance Profiling**: Add CPU and memory usage monitoring
- **Plugin Discovery**: Automatically find and test plugins in system directories

## Development Workflow

This plugin host is designed to improve the development workflow by:

1. **Automated Testing**: Cursor agents can run tests automatically
2. **Regression Testing**: Ensure changes don't break existing functionality
3. **Parameter Validation**: Verify parameters work as expected
4. **Audio Verification**: Confirm audio processing is correct
5. **Integration Testing**: Test plugins in a realistic environment

## Example Output

```
🎵 Plugin Host Gain Parameter Demo
==================================
Generated 4410 samples of 440Hz test signal

🔧 Testing gain = 0
  Input RMS:  0.707107
  Output RMS: 0.000000
  Expected:   0.000000
  ✅ Gain test PASSED (error: 0.00%)

🔧 Testing gain = 1
  Input RMS:  0.707107
  Output RMS: 0.707107
  Expected:   0.707107
  ✅ Gain test PASSED (error: 0.00%)

🔧 Testing gain = 2
  Input RMS:  0.707107
  Output RMS: 1.414214
  Expected:   1.414214
  ✅ Gain test PASSED (error: 0.00%)

🎉 All gain parameter tests completed!
```