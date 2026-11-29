//! Offline multi-genre stereo WAV renderer for acoustic auditing & A/B listening tests.
//!
//! Usage:
//!   cargo run --release -p nullfunk-audio-engine --no-default-features --example render_audit -- <out_dir> [seconds]

use hound::{SampleFormat, WavSpec, WavWriter};
use nullfunk_audio_engine::engine::live::LiveEngine;
use std::env;
use std::fs;
use std::path::PathBuf;

const AUDIT_GENRES: &[&str] = &[
    "berlin-techno",
    "acid-house",
    "dub-techno",
    "jazz",
    "lofi-hiphop",
    "bossa-nova",
    "classical",
    "ambient",
    "synthwave",
    "drum-and-bass",
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let out_dir = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("output/audit"));
    let seconds: f32 = args
        .get(2)
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(10.0)
        .clamp(2.0, 30.0);
    let sr: u32 = 44_100;
    let total_frames = (seconds * sr as f32) as usize;

    fs::create_dir_all(&out_dir)?;

    for &genre in AUDIT_GENRES {
        let engine = LiveEngine::start_with_sample_rate(sr);
        engine.set_genre(genre)?;
        engine.set_playing(true)?;

        let spec = WavSpec {
            channels: 2,
            sample_rate: sr,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };
        let wav_path = out_dir.join(format!("{genre}.wav"));
        let mut writer = WavWriter::create(&wav_path, spec)?;

        // Render in realistic 256-frame blocks
        let mut block = vec![0.0f32; 256 * 2];
        let mut remaining = total_frames;
        while remaining > 0 {
            let chunk = remaining.min(256);
            let slice = &mut block[..chunk * 2];
            engine.render_stereo_buffer(slice);
            for &s in slice.iter() {
                let pcm = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                writer.write_sample(pcm)?;
            }
            remaining -= chunk;
        }
        writer.finalize()?;
        println!("Rendered {genre:16} -> {}", wav_path.display());
    }
    Ok(())
}
