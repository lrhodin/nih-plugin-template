use std::sync::mpsc::{Receiver, Sender};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
// Removed HarmonyType import - using array-based MIDI simulation

// #[cfg(feature = "real_audio")]
// use midir::{MidiInput, MidiInputPort, MidiOutput, MidiOutputPort};

/// MIDI event structure
#[derive(Debug, Clone)]
pub struct MidiEvent {
    pub message: MidiMessage,
    pub timestamp: u64,
}

/// MIDI message types
#[derive(Debug, Clone)]
pub enum MidiMessage {
    NoteOn { note: u8, velocity: u8 },
    NoteOff { note: u8, velocity: u8 },
    ControlChange { controller: u8, value: u8 },
    PitchBend { value: u16 },
}

/// MIDI handler for real-time MIDI processing
pub struct MidiHandler {
    midi_events: Arc<Mutex<(Sender<MidiEvent>, Receiver<MidiEvent>)>>,
    note_mapping: HashMap<u8, String>, // Using string keys instead of enum
    cc_mapping: HashMap<u8, String>, // Parameter ID strings
    active_notes: HashMap<u8, u8>, // note -> velocity
    connected: bool,
    // #[cfg(feature = "real_audio")]
    // midi_input: Option<MidiInput>,
    // #[cfg(feature = "real_audio")]
    // midi_output: Option<MidiOutput>,
    // #[cfg(feature = "real_audio")]
    // input_connection: Option<midir::MidiInputConnection<()>>,
}

impl MidiHandler {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (tx, rx) = std::sync::mpsc::channel();
        
        Ok(Self {
            midi_events: Arc::new(Mutex::new((tx, rx))),
            note_mapping: Self::create_default_note_mapping(),
            cc_mapping: Self::create_default_cc_mapping(),
            active_notes: HashMap::new(),
            connected: false,
        })
    }
    
    pub fn dummy() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        Self {
            midi_events: Arc::new(Mutex::new((tx, rx))),
            note_mapping: HashMap::new(),
            cc_mapping: HashMap::new(),
            active_notes: HashMap::new(),
            connected: false,
        }
    }
    
    pub fn connect(&mut self, port_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        // Simulated MIDI connection for testing
        println!("Simulating MIDI connection to: {}", port_name);
        self.connected = true;
        Ok(())
    }
    
    pub fn disconnect(&mut self) {
        self.connected = false;
    }
    
    pub fn process_events(&mut self, params: &mut crate::FlockDelayParams) {
        if let Ok(events) = self.midi_events.lock() {
            while let Ok(event) = events.1.try_recv() {
                match event.message {
                    MidiMessage::NoteOn { note, velocity } => {
                        self.active_notes.insert(note, velocity);
                if let Some(harmony_type) = self.note_mapping.get(&note) {
                    // Map harmony type to flock parameters
                    match harmony_type.as_str() {
                        "Major" => params.flock_size = 8,
                        "Minor" => params.flock_size = 6,
                        "Diminished" => params.flock_size = 4,
                        "Augmented" => params.flock_size = 10,
                        "Suspended" => params.flock_size = 7,
                        _ => params.flock_size = 8,
                    }
                }
                    }
                    MidiMessage::NoteOff { note, .. } => {
                        self.active_notes.remove(&note);
                    }
                    MidiMessage::ControlChange { controller, value } => {
                        if let Some(param_id) = self.cc_mapping.get(&controller) {
                            self.update_parameter(params, param_id, value);
                        }
                    }
                    MidiMessage::PitchBend { value } => {
                        // Map pitch bend to feedback parameter
                        let feedback = ((value as f32 - 8192.0) / 8192.0) * 0.5; // ±0.5
                        params.feedback = feedback.clamp(0.0, 0.5);
                    }
                }
            }
        }
    }
    
    fn parse_midi_message(message: &[u8]) -> Result<MidiMessage, Box<dyn std::error::Error>> {
        if message.is_empty() {
            return Err("Empty MIDI message".into());
        }
        
        let status = message[0];
        let message_type = status & 0xF0;
        
        match message_type {
            0x90 => { // Note On
                if message.len() >= 3 {
                    let note = message[1];
                    let velocity = message[2];
                    if velocity > 0 {
                        Ok(MidiMessage::NoteOn { note, velocity })
                    } else {
                        Ok(MidiMessage::NoteOff { note, velocity: 0 })
                    }
                } else {
                    Err("Incomplete Note On message".into())
                }
            }
            0x80 => { // Note Off
                if message.len() >= 3 {
                    let note = message[1];
                    let velocity = message[2];
                    Ok(MidiMessage::NoteOff { note, velocity })
                } else {
                    Err("Incomplete Note Off message".into())
                }
            }
            0xB0 => { // Control Change
                if message.len() >= 3 {
                    let controller = message[1];
                    let value = message[2];
                    Ok(MidiMessage::ControlChange { controller, value })
                } else {
                    Err("Incomplete Control Change message".into())
                }
            }
            0xE0 => { // Pitch Bend
                if message.len() >= 3 {
                    let value = ((message[2] as u16) << 7) | message[1] as u16;
                    Ok(MidiMessage::PitchBend { value })
                } else {
                    Err("Incomplete Pitch Bend message".into())
                }
            }
            _ => Err("Unsupported MIDI message type".into()),
        }
    }
    
    fn update_parameter(&self, params: &mut crate::FlockDelayParams, param_id: &str, value: u8) {
        let normalized_value = value as f32 / 127.0;
        
        match param_id {
            "intensity" => {
                params.mix = normalized_value;
            }
            "voice_count" => {
                let flock_size = (normalized_value * 15.0 + 1.0) as usize; // 1-16 flock members
                params.flock_size = flock_size;
            }
            "detune" => {
                let feedback = normalized_value * 0.5; // 0 to 0.5
                params.feedback = feedback;
            }
            "formant_shift" => {
                let entanglement_strength = normalized_value;
                params.entanglement_strength = entanglement_strength;
            }
            _ => {
                // Unknown parameter, ignore
            }
        }
    }
    
    fn create_default_note_mapping() -> HashMap<u8, String> {
        let mut mapping = HashMap::new();
        mapping.insert(60, "Major".to_string());      // C4
        mapping.insert(62, "Minor".to_string());      // D4
        mapping.insert(63, "Diminished".to_string()); // D#4
        mapping.insert(64, "Augmented".to_string());  // E4
        mapping.insert(65, "Suspended".to_string());  // F4
        mapping
    }
    
    fn create_default_cc_mapping() -> HashMap<u8, String> {
        let mut mapping = HashMap::new();
        mapping.insert(1, "intensity".to_string());       // Mod wheel
        mapping.insert(2, "voice_count".to_string());     // Breath controller
        mapping.insert(3, "detune".to_string());          // Undefined
        mapping.insert(4, "formant_shift".to_string());   // Foot controller
        mapping
    }
    
    pub fn is_connected(&self) -> bool {
        self.connected
    }
    
    pub fn get_active_notes(&self) -> &HashMap<u8, u8> {
        &self.active_notes
    }
}

impl Drop for MidiHandler {
    fn drop(&mut self) {
        self.disconnect();
    }
}