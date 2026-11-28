//! Standard MIDI File (SMF Format 0) encoder written in pure safe Rust.

use crate::schema::{Instrument, MusicPattern};

pub const DEFAULT_PPQN: u16 = 480;

/// Encode a validated `MusicPattern` into Standard MIDI File (`.mid`) bytes.
pub fn encode_smf(pattern: &MusicPattern) -> Vec<u8> {
    let ppqn = DEFAULT_PPQN;
    let ticks_per_step = u32::from(ppqn) * 4 / u32::from(pattern.steps_per_bar.max(4));

    #[derive(Clone)]
    struct RawEvent {
        tick: u32,
        order: u8,
        bytes: Vec<u8>,
    }

    let mut events: Vec<RawEvent> = Vec::new();

    // Tempo meta event: FF 51 03 tt tt tt
    let us_per_quarter: u32 = 60_000_000 / u32::from(pattern.bpm.max(40));
    events.push(RawEvent {
        tick: 0,
        order: 0,
        bytes: vec![
            0xFF,
            0x51,
            0x03,
            ((us_per_quarter >> 16) & 0xFF) as u8,
            ((us_per_quarter >> 8) & 0xFF) as u8,
            (us_per_quarter & 0xFF) as u8,
        ],
    });

    for track in &pattern.tracks {
        let ch = track.channel & 0x0F;
        if track.instrument != Instrument::Drums {
            events.push(RawEvent {
                tick: 0,
                order: 1,
                bytes: vec![0xC0 | ch, track.instrument.default_gm_program() & 0x7F],
            });
        }

        for note in &track.notes {
            let start_tick = u32::from(note.step) * ticks_per_step;
            let end_tick = start_tick + u32::from(note.duration_steps.max(1)) * ticks_per_step;

            events.push(RawEvent {
                tick: start_tick,
                order: 2,
                bytes: vec![0x90 | ch, note.pitch & 0x7F, note.velocity.clamp(1, 127)],
            });
            events.push(RawEvent {
                tick: end_tick,
                order: 1,
                bytes: vec![0x80 | ch, note.pitch & 0x7F, 0],
            });
        }
    }

    events.sort_by_key(|e| (e.tick, e.order));

    let mut track_data = Vec::new();
    let mut last_tick = 0u32;
    for ev in events {
        let delta = ev.tick.saturating_sub(last_tick);
        last_tick = ev.tick;
        write_vlq(delta, &mut track_data);
        track_data.extend_from_slice(&ev.bytes);
    }

    // End of Track meta event
    write_vlq(0, &mut track_data);
    track_data.extend_from_slice(&[0xFF, 0x2F, 0x00]);

    let mut smf = Vec::with_capacity(14 + 8 + track_data.len());
    // MThd header
    smf.extend_from_slice(b"MThd");
    smf.extend_from_slice(&6u32.to_be_bytes());
    smf.extend_from_slice(&0u16.to_be_bytes()); // Format 0
    smf.extend_from_slice(&1u16.to_be_bytes()); // 1 track
    smf.extend_from_slice(&ppqn.to_be_bytes());

    // MTrk chunk
    smf.extend_from_slice(b"MTrk");
    smf.extend_from_slice(&(track_data.len() as u32).to_be_bytes());
    smf.extend_from_slice(&track_data);
    smf
}

fn write_vlq(mut value: u32, out: &mut Vec<u8>) {
    let mut buf = [0u8; 5];
    let mut i = 0;
    buf[i] = (value & 0x7F) as u8;
    value >>= 7;
    while value > 0 {
        i += 1;
        buf[i] = ((value & 0x7F) as u8) | 0x80;
        value >>= 7;
    }
    for idx in (0..=i).rev() {
        out.push(buf[idx]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_valid_smf_header_and_track() {
        let pattern = MusicPattern::demo_preset("berlin-techno");
        let bytes = encode_smf(&pattern);
        assert_eq!(&bytes[0..4], b"MThd");
        assert_eq!(&bytes[14..18], b"MTrk");
        assert!(bytes.len() > 100);
    }
}
