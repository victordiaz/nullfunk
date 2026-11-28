//! Real-time MIDI input (hardware ports + virtual ALSA/CoreMIDI port) via `midir`.

use anyhow::{Context, Result, bail};
use midir::{Ignore, MidiInput, MidiInputConnection};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

use super::live::SessionState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MidiStatus {
    pub connected_port: Option<String>,
    pub available_ports: Vec<String>,
}

pub struct MidiController {
    connection: Option<MidiInputConnection<()>>,
    connected_port: Option<String>,
}

impl Default for MidiController {
    fn default() -> Self {
        Self::new()
    }
}

impl MidiController {
    pub fn new() -> Self {
        Self {
            connection: None,
            connected_port: None,
        }
    }

    pub fn list_ports() -> Result<Vec<String>> {
        let mut midi_in =
            MidiInput::new("techno-oligarchs-list").context("failed to initialize MIDI input")?;
        midi_in.ignore(Ignore::None);
        let mut names = Vec::new();
        for port in midi_in.ports() {
            if let Ok(name) = midi_in.port_name(&port) {
                names.push(name);
            }
        }
        Ok(names)
    }

    pub fn status(&self) -> MidiStatus {
        MidiStatus {
            connected_port: self.connected_port.clone(),
            available_ports: Self::list_ports().unwrap_or_default(),
        }
    }

    pub fn disconnect(&mut self) {
        self.connection = None;
        self.connected_port = None;
    }

    /// Connect to an existing MIDI input port matching `query` (exact or case-insensitive substring).
    pub fn connect_port(
        &mut self,
        query: &str,
        session: Arc<Mutex<SessionState>>,
    ) -> Result<String> {
        let mut midi_in =
            MidiInput::new("techno-oligarchs-in").context("failed to initialize MIDI input")?;
        midi_in.ignore(Ignore::None);

        let ports = midi_in.ports();
        let q = query.trim().to_lowercase();
        let matched = ports.into_iter().find_map(|p| {
            let name = midi_in.port_name(&p).ok()?;
            if name.to_lowercase().contains(&q) {
                Some((p, name))
            } else {
                None
            }
        });

        let Some((port, port_name)) = matched else {
            bail!("no MIDI input port matching '{query}'");
        };

        let conn = midi_in
            .connect(
                &port,
                "techno-oligarchs-live",
                move |_stamp, message, _| {
                    if let Ok(mut guard) = session.lock() {
                        guard.handle_midi_message(message);
                    }
                },
                (),
            )
            .map_err(|e| anyhow::anyhow!("failed to connect MIDI port '{port_name}': {e}"))?;

        self.connection = Some(conn);
        self.connected_port = Some(port_name.clone());
        Ok(port_name)
    }

    /// Create a virtual MIDI input port on Unix (Linux ALSA / macOS CoreMIDI) so any DAW,
    /// controller, or sequencer (`aconnect`, `vkeybd`, Ableton, etc.) can send live MIDI.
    #[cfg(unix)]
    pub fn create_virtual_port(
        &mut self,
        port_name: &str,
        session: Arc<Mutex<SessionState>>,
    ) -> Result<String> {
        use midir::os::unix::VirtualInput;

        let mut midi_in = MidiInput::new("techno-oligarchs-virtual")
            .context("failed to initialize virtual MIDI input")?;
        midi_in.ignore(Ignore::None);

        let clean_name = if port_name.trim().is_empty() {
            "Techno-Oligarchs Live"
        } else {
            port_name.trim()
        };

        let conn = midi_in
            .create_virtual(
                clean_name,
                move |_stamp, message, _| {
                    if let Ok(mut guard) = session.lock() {
                        guard.handle_midi_message(message);
                    }
                },
                (),
            )
            .map_err(|e| anyhow::anyhow!("failed to create virtual MIDI port: {e}"))?;

        self.connection = Some(conn);
        self.connected_port = Some(format!("virtual:{clean_name}"));
        Ok(format!("virtual:{clean_name}"))
    }

    #[cfg(not(unix))]
    pub fn create_virtual_port(
        &mut self,
        _port_name: &str,
        _session: Arc<Mutex<SessionState>>,
    ) -> Result<String> {
        bail!("virtual MIDI ports are only supported on Linux/macOS")
    }
}
