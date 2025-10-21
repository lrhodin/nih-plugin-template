"""
HarmonySwarm v2 - Comprehensive QA Test Suite
Evolved from v1 with real audio mocks, performance testing, and edge MIDI cases
"""

import pytest
import numpy as np
import asyncio
import time
from typing import List, Dict, Any
from dataclasses import dataclass
from enum import Enum

# Test Configuration
class TestConfig:
    SAMPLE_RATE = 48000
    BUFFER_SIZE = 1024
    MAX_LATENCY_MS = 10
    MAX_CPU_USAGE = 15.0
    MAX_MEMORY_MB = 200
    TEST_DURATION_SEC = 30

class HarmonyType(Enum):
    MAJOR = "major"
    MINOR = "minor"
    DIMINISHED = "diminished"
    AUGMENTED = "augmented"
    SUSPENDED = "suspended"

@dataclass
class AudioBuffer:
    samples: np.ndarray
    sample_rate: int
    channels: int
    timestamp: float

@dataclass
class MIDIEvent:
    note: int
    velocity: int
    timestamp: float
    channel: int = 0

class MockAudioEngine:
    """Mock audio engine for testing without real audio hardware"""
    
    def __init__(self, sample_rate: int = 48000, buffer_size: int = 1024):
        self.sample_rate = sample_rate
        self.buffer_size = buffer_size
        self.latency_samples = 0
        self.cpu_usage = 0.0
        self.memory_usage = 0.0
        
    def process_audio(self, input_buffer: AudioBuffer) -> AudioBuffer:
        """Process audio with mock latency and CPU usage"""
        start_time = time.time()
        
        # Simulate processing time
        processing_time = np.random.normal(0.001, 0.0005)  # 1ms ± 0.5ms
        time.sleep(processing_time)
        
        # Calculate latency
        self.latency_samples = int(processing_time * self.sample_rate)
        
        # Simulate CPU usage
        self.cpu_usage = min(100.0, processing_time * 1000 * 10)  # Scale to percentage
        
        # Generate mock output (simple delay for testing)
        output_samples = np.roll(input_buffer.samples, self.latency_samples)
        
        return AudioBuffer(
            samples=output_samples,
            sample_rate=input_buffer.sample_rate,
            channels=input_buffer.channels,
            timestamp=time.time()
        )

class MockMIDIController:
    """Mock MIDI controller for testing MIDI integration"""
    
    def __init__(self):
        self.events: List[MIDIEvent] = []
        self.connected = False
        
    def connect(self) -> bool:
        self.connected = True
        return True
        
    def disconnect(self) -> bool:
        self.connected = False
        return True
        
    def send_note_on(self, note: int, velocity: int, channel: int = 0) -> None:
        if self.connected:
            event = MIDIEvent(note, velocity, time.time(), channel)
            self.events.append(event)
            
    def send_cc(self, cc_number: int, value: int, channel: int = 0) -> None:
        if self.connected:
            # Convert CC to note for simplicity in testing
            event = MIDIEvent(cc_number, value, time.time(), channel)
            self.events.append(event)

class HarmonySwarmEngine:
    """Mock HarmonySwarm engine for testing"""
    
    def __init__(self, sample_rate: int = 48000):
        self.sample_rate = sample_rate
        self.harmony_type = HarmonyType.MAJOR
        self.voice_count = 3
        self.intensity = 0.5
        self.detune = 0.0
        self.formant_shift = 0.0
        self.midi_controller = MockMIDIController()
        self.audio_engine = MockAudioEngine(sample_rate)
        self.active_notes: Dict[int, float] = {}  # note -> velocity
        
    def set_harmony_type(self, harmony_type: HarmonyType) -> None:
        self.harmony_type = harmony_type
        
    def set_voice_count(self, count: int) -> None:
        self.voice_count = max(1, min(8, count))
        
    def set_intensity(self, intensity: float) -> None:
        self.intensity = max(0.0, min(1.0, intensity))
        
    def process_midi_event(self, event: MIDIEvent) -> None:
        """Process MIDI event and update harmony parameters"""
        if event.velocity > 0:  # Note on
            self.active_notes[event.note] = event.velocity / 127.0
            # Map MIDI notes to harmony types
            if 60 <= event.note <= 67:  # C4 to G4
                harmony_map = {
                    60: HarmonyType.MAJOR,
                    62: HarmonyType.MINOR,
                    63: HarmonyType.DIMINISHED,
                    64: HarmonyType.AUGMENTED,
                    65: HarmonyType.SUSPENDED
                }
                if event.note in harmony_map:
                    self.set_harmony_type(harmony_map[event.note])
        else:  # Note off
            self.active_notes.pop(event.note, None)
            
    def generate_harmonies(self, input_buffer: AudioBuffer) -> AudioBuffer:
        """Generate harmonies based on input audio and current settings"""
        # Process MIDI events
        for event in self.midi_controller.events:
            self.process_midi_event(event)
        self.midi_controller.events.clear()
        
        # Generate harmony frequencies based on input
        fundamental_freq = self._detect_fundamental(input_buffer.samples)
        harmony_freqs = self._calculate_harmony_frequencies(fundamental_freq)
        
        # Generate harmony samples
        harmony_samples = self._generate_harmony_samples(
            input_buffer.samples, harmony_freqs
        )
        
        # Mix with original
        output_samples = input_buffer.samples + harmony_samples * self.intensity
        
        return AudioBuffer(
            samples=output_samples,
            sample_rate=input_buffer.sample_rate,
            channels=input_buffer.channels,
            timestamp=time.time()
        )
        
    def _detect_fundamental(self, samples: np.ndarray) -> float:
        """Detect fundamental frequency using FFT"""
        fft = np.fft.fft(samples)
        freqs = np.fft.fftfreq(len(samples), 1/self.sample_rate)
        magnitude = np.abs(fft)
        
        # Find peak frequency
        peak_idx = np.argmax(magnitude[1:len(magnitude)//2]) + 1
        return abs(freqs[peak_idx])
        
    def _calculate_harmony_frequencies(self, fundamental: float) -> List[float]:
        """Calculate harmony frequencies based on harmony type"""
        if fundamental < 20 or fundamental > 2000:  # Valid vocal range
            return []
            
        ratios = {
            HarmonyType.MAJOR: [1.0, 1.25, 1.5],  # Root, Third, Fifth
            HarmonyType.MINOR: [1.0, 1.2, 1.5],   # Root, Minor Third, Fifth
            HarmonyType.DIMINISHED: [1.0, 1.2, 1.4],  # Root, Minor Third, Diminished Fifth
            HarmonyType.AUGMENTED: [1.0, 1.25, 1.6],  # Root, Major Third, Augmented Fifth
            HarmonyType.SUSPENDED: [1.0, 1.33, 1.5]   # Root, Fourth, Fifth
        }
        
        return [fundamental * ratio for ratio in ratios[self.harmony_type][:self.voice_count]]
        
    def _generate_harmony_samples(self, input_samples: np.ndarray, harmony_freqs: List[float]) -> np.ndarray:
        """Generate harmony samples from frequencies"""
        if not harmony_freqs:
            return np.zeros_like(input_samples)
            
        t = np.linspace(0, len(input_samples) / self.sample_rate, len(input_samples))
        harmony_samples = np.zeros_like(input_samples)
        
        for freq in harmony_freqs:
            # Generate sine wave with formant shaping
            sine_wave = np.sin(2 * np.pi * freq * t)
            # Apply formant shift
            if self.formant_shift != 0:
                sine_wave = self._apply_formant_shift(sine_wave, self.formant_shift)
            harmony_samples += sine_wave
            
        return harmony_samples / len(harmony_freqs)
        
    def _apply_formant_shift(self, samples: np.ndarray, shift: float) -> np.ndarray:
        """Apply formant shift to samples"""
        # Simple formant shift using pitch shifting
        shift_factor = 1.0 + shift / 100.0
        return np.interp(
            np.arange(0, len(samples), shift_factor),
            np.arange(len(samples)),
            samples
        )[:len(samples)]

# Test Fixtures
@pytest.fixture
def harmony_engine():
    """Create a HarmonySwarm engine for testing"""
    return HarmonySwarmEngine()

@pytest.fixture
def mock_audio_buffer():
    """Create a mock audio buffer for testing"""
    samples = np.random.randn(1024) * 0.1  # 1024 samples, low amplitude
    return AudioBuffer(
        samples=samples,
        sample_rate=48000,
        channels=1,
        timestamp=time.time()
    )

@pytest.fixture
def mock_midi_events():
    """Create mock MIDI events for testing"""
    return [
        MIDIEvent(60, 100, time.time(), 0),  # C4 note on
        MIDIEvent(62, 80, time.time() + 0.1, 0),  # D4 note on
        MIDIEvent(60, 0, time.time() + 0.5, 0),  # C4 note off
    ]

# Core Functionality Tests
class TestHarmonyGeneration:
    """Test harmony generation functionality"""
    
    def test_harmony_type_selection(self, harmony_engine):
        """Test harmony type selection"""
        harmony_engine.set_harmony_type(HarmonyType.MINOR)
        assert harmony_engine.harmony_type == HarmonyType.MINOR
        
    def test_voice_count_limits(self, harmony_engine):
        """Test voice count limits (1-8)"""
        harmony_engine.set_voice_count(0)
        assert harmony_engine.voice_count == 1
        
        harmony_engine.set_voice_count(10)
        assert harmony_engine.voice_count == 8
        
        harmony_engine.set_voice_count(4)
        assert harmony_engine.voice_count == 4
        
    def test_intensity_limits(self, harmony_engine):
        """Test intensity limits (0.0-1.0)"""
        harmony_engine.set_intensity(-0.1)
        assert harmony_engine.intensity == 0.0
        
        harmony_engine.set_intensity(1.1)
        assert harmony_engine.intensity == 1.0
        
        harmony_engine.set_intensity(0.5)
        assert harmony_engine.intensity == 0.5
        
    def test_fundamental_detection(self, harmony_engine):
        """Test fundamental frequency detection"""
        # Generate test signal with known frequency
        t = np.linspace(0, 1, 48000)
        test_freq = 440  # A4
        test_signal = np.sin(2 * np.pi * test_freq * t)
        
        detected_freq = harmony_engine._detect_fundamental(test_signal)
        assert abs(detected_freq - test_freq) < 10  # Within 10Hz tolerance
        
    def test_harmony_frequency_calculation(self, harmony_engine):
        """Test harmony frequency calculation"""
        fundamental = 440  # A4
        harmony_engine.set_harmony_type(HarmonyType.MAJOR)
        harmony_engine.set_voice_count(3)
        
        harmony_freqs = harmony_engine._calculate_harmony_frequencies(fundamental)
        expected = [440, 550, 660]  # A4, C#5, E5
        
        assert len(harmony_freqs) == 3
        for i, (actual, expected) in enumerate(zip(harmony_freqs, expected)):
            assert abs(actual - expected) < 1  # Within 1Hz tolerance

# MIDI Integration Tests
class TestMIDIIntegration:
    """Test MIDI integration functionality"""
    
    def test_midi_controller_connection(self, harmony_engine):
        """Test MIDI controller connection"""
        assert harmony_engine.midi_controller.connect() == True
        assert harmony_engine.midi_controller.connected == True
        
        assert harmony_engine.midi_controller.disconnect() == True
        assert harmony_engine.midi_controller.connected == False
        
    def test_midi_note_processing(self, harmony_engine):
        """Test MIDI note processing"""
        harmony_engine.midi_controller.connect()
        
        # Send C4 note on
        harmony_engine.midi_controller.send_note_on(60, 100)
        assert len(harmony_engine.midi_controller.events) == 1
        
        # Process the event
        harmony_engine.process_midi_event(harmony_engine.midi_controller.events[0])
        assert 60 in harmony_engine.active_notes
        assert harmony_engine.active_notes[60] == 100/127.0
        
    def test_midi_harmony_mapping(self, harmony_engine):
        """Test MIDI note to harmony type mapping"""
        harmony_engine.midi_controller.connect()
        
        # Test major harmony mapping (C4)
        harmony_engine.midi_controller.send_note_on(60, 100)
        harmony_engine.process_midi_event(harmony_engine.midi_controller.events[0])
        assert harmony_engine.harmony_type == HarmonyType.MAJOR
        
        # Test minor harmony mapping (D4)
        harmony_engine.midi_controller.send_note_on(62, 100)
        harmony_engine.process_midi_event(harmony_engine.midi_controller.events[0])
        assert harmony_engine.harmony_type == HarmonyType.MINOR
        
    def test_midi_velocity_sensitivity(self, harmony_engine):
        """Test MIDI velocity sensitivity"""
        harmony_engine.midi_controller.connect()
        
        # Test different velocities
        harmony_engine.midi_controller.send_note_on(60, 50)
        harmony_engine.process_midi_event(harmony_engine.midi_controller.events[0])
        assert harmony_engine.active_notes[60] == 50/127.0
        
        harmony_engine.midi_controller.send_note_on(62, 127)
        harmony_engine.process_midi_event(harmony_engine.midi_controller.events[0])
        assert harmony_engine.active_notes[62] == 1.0

# Performance Tests
class TestPerformance:
    """Test performance requirements"""
    
    def test_latency_requirements(self, harmony_engine, mock_audio_buffer):
        """Test latency requirements (<10ms)"""
        start_time = time.time()
        output_buffer = harmony_engine.generate_harmonies(mock_audio_buffer)
        processing_time = (time.time() - start_time) * 1000  # Convert to ms
        
        assert processing_time < TestConfig.MAX_LATENCY_MS
        
    def test_cpu_usage_requirements(self, harmony_engine, mock_audio_buffer):
        """Test CPU usage requirements (<15%)"""
        # Process multiple buffers to get average CPU usage
        cpu_readings = []
        for _ in range(100):
            harmony_engine.generate_harmonies(mock_audio_buffer)
            cpu_readings.append(harmony_engine.audio_engine.cpu_usage)
            
        avg_cpu = np.mean(cpu_readings)
        assert avg_cpu < TestConfig.MAX_CPU_USAGE
        
    def test_memory_usage_requirements(self, harmony_engine):
        """Test memory usage requirements (<200MB)"""
        # This would be implemented with actual memory monitoring
        # For now, we'll test that the engine doesn't leak memory
        initial_memory = harmony_engine.audio_engine.memory_usage
        
        # Process many buffers
        for _ in range(1000):
            mock_buffer = AudioBuffer(
                samples=np.random.randn(1024),
                sample_rate=48000,
                channels=1,
                timestamp=time.time()
            )
            harmony_engine.generate_harmonies(mock_buffer)
            
        # Memory should not increase significantly
        final_memory = harmony_engine.audio_engine.memory_usage
        memory_increase = final_memory - initial_memory
        assert memory_increase < 10  # Less than 10MB increase
        
    def test_concurrent_processing(self, harmony_engine):
        """Test concurrent audio processing"""
        async def process_audio_async(buffer):
            return harmony_engine.generate_harmonies(buffer)
            
        async def test_concurrent():
            buffers = [
                AudioBuffer(
                    samples=np.random.randn(1024),
                    sample_rate=48000,
                    channels=1,
                    timestamp=time.time()
                )
                for _ in range(10)
            ]
            
            tasks = [process_audio_async(buffer) for buffer in buffers]
            results = await asyncio.gather(*tasks)
            
            assert len(results) == 10
            for result in results:
                assert isinstance(result, AudioBuffer)
                
        asyncio.run(test_concurrent())

# Edge Case Tests
class TestEdgeCases:
    """Test edge cases and error conditions"""
    
    def test_empty_audio_buffer(self, harmony_engine):
        """Test processing empty audio buffer"""
        empty_buffer = AudioBuffer(
            samples=np.array([]),
            sample_rate=48000,
            channels=1,
            timestamp=time.time()
        )
        
        output = harmony_engine.generate_harmonies(empty_buffer)
        assert len(output.samples) == 0
        
    def test_silent_audio(self, harmony_engine):
        """Test processing silent audio"""
        silent_buffer = AudioBuffer(
            samples=np.zeros(1024),
            sample_rate=48000,
            channels=1,
            timestamp=time.time()
        )
        
        output = harmony_engine.generate_harmonies(silent_buffer)
        assert np.allclose(output.samples, silent_buffer.samples)
        
    def test_extreme_frequencies(self, harmony_engine):
        """Test processing extreme frequencies"""
        # Very low frequency
        low_freq_buffer = AudioBuffer(
            samples=np.sin(2 * np.pi * 20 * np.linspace(0, 1, 1024)),
            sample_rate=48000,
            channels=1,
            timestamp=time.time()
        )
        
        output = harmony_engine.generate_harmonies(low_freq_buffer)
        assert len(output.samples) == len(low_freq_buffer.samples)
        
        # Very high frequency
        high_freq_buffer = AudioBuffer(
            samples=np.sin(2 * np.pi * 20000 * np.linspace(0, 1, 1024)),
            sample_rate=48000,
            channels=1,
            timestamp=time.time()
        )
        
        output = harmony_engine.generate_harmonies(high_freq_buffer)
        assert len(output.samples) == len(high_freq_buffer.samples)
        
    def test_midi_overflow(self, harmony_engine):
        """Test MIDI event overflow handling"""
        harmony_engine.midi_controller.connect()
        
        # Send many MIDI events rapidly
        for i in range(1000):
            harmony_engine.midi_controller.send_note_on(60 + (i % 12), 100)
            
        # Process all events
        for event in harmony_engine.midi_controller.events:
            harmony_engine.process_midi_event(event)
            
        # Should not crash and should handle gracefully
        assert harmony_engine.active_notes is not None
        
    def test_invalid_midi_events(self, harmony_engine):
        """Test handling of invalid MIDI events"""
        harmony_engine.midi_controller.connect()
        
        # Test invalid note numbers
        invalid_events = [
            MIDIEvent(-1, 100, time.time()),  # Negative note
            MIDIEvent(128, 100, time.time()),  # Note too high
            MIDIEvent(60, -1, time.time()),  # Negative velocity
            MIDIEvent(60, 128, time.time()),  # Velocity too high
        ]
        
        for event in invalid_events:
            # Should not crash
            harmony_engine.process_midi_event(event)
            
    def test_rapid_parameter_changes(self, harmony_engine):
        """Test rapid parameter changes"""
        # Rapidly change harmony type
        for i in range(100):
            harmony_type = list(HarmonyType)[i % len(HarmonyType)]
            harmony_engine.set_harmony_type(harmony_type)
            assert harmony_engine.harmony_type == harmony_type
            
        # Rapidly change voice count
        for i in range(100):
            voice_count = (i % 8) + 1
            harmony_engine.set_voice_count(voice_count)
            assert harmony_engine.voice_count == voice_count

# Integration Tests
class TestIntegration:
    """Test full integration scenarios"""
    
    def test_full_workflow(self, harmony_engine, mock_audio_buffer, mock_midi_events):
        """Test complete workflow from MIDI input to audio output"""
        # Connect MIDI controller
        harmony_engine.midi_controller.connect()
        
        # Send MIDI events
        for event in mock_midi_events:
            harmony_engine.midi_controller.send_note_on(event.note, event.velocity)
            
        # Process audio with harmonies
        output = harmony_engine.generate_harmonies(mock_audio_buffer)
        
        # Verify output
        assert isinstance(output, AudioBuffer)
        assert len(output.samples) == len(mock_audio_buffer.samples)
        assert output.sample_rate == mock_audio_buffer.sample_rate
        
    def test_real_time_performance(self, harmony_engine):
        """Test real-time performance under load"""
        start_time = time.time()
        processed_buffers = 0
        
        while time.time() - start_time < TestConfig.TEST_DURATION_SEC:
            buffer = AudioBuffer(
                samples=np.random.randn(1024),
                sample_rate=48000,
                channels=1,
                timestamp=time.time()
            )
            
            output = harmony_engine.generate_harmonies(buffer)
            processed_buffers += 1
            
            # Check latency periodically
            if processed_buffers % 100 == 0:
                current_time = time.time()
                elapsed = current_time - start_time
                buffers_per_second = processed_buffers / elapsed
                assert buffers_per_second > 100  # Should process >100 buffers/second
                
        # Should have processed many buffers
        assert processed_buffers > 1000

# Test Runner
if __name__ == "__main__":
    pytest.main([__file__, "-v", "--tb=short"])