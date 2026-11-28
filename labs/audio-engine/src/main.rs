#![forbid(unsafe_code)]
#![recursion_limit = "256"]

mod engine;
mod integrations;
mod llm;
mod mcp;
mod schema;
#[cfg(feature = "gui")]
mod ui;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use engine::live::LiveEngine;
use engine::midi_in::MidiController;
use engine::{midi, synth};
use integrations::{f13, tavily};
use llm::Backend;
use mcp::McpServer;
use schema::MusicPattern;

#[derive(Parser)]
#[command(
    name = "nullfunk",
    version,
    about = "NULLFUNK NF-01 — Post-apocalyptic offline autonomous radio-synth & endless AI audio engine (Team techno-oligarchs · BIG BERLIN HACK)"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a MIDI + WAV demo immediately from built-in presets (zero network)
    Demo {
        /// Preset style: berlin-techno, lofi-hiphop, or synthwave
        #[arg(long, default_value = "berlin-techno")]
        style: String,
        /// Output path prefix (writes <out>.json, <out>.mid, <out>.wav)
        #[arg(long, default_value = "output/demo")]
        out: PathBuf,
    },
    /// Generate a new multi-track MIDI pattern via Offline Distil SLM or Gemini
    Generate {
        /// Musical prompt (style, mood, BPM, key)
        #[arg(long)]
        prompt: String,
        /// Inference backend: offline (Distil Labs SLM via llama-server) or gemini
        #[arg(long, value_enum, default_value_t = Backend::Offline)]
        backend: Backend,
        /// Enrich prompt with real-time Tavily music theory research (requires internet)
        #[arg(long, default_value_t = false)]
        research: bool,
        /// Output path prefix (writes <out>.json, <out>.mid, <out>.wav)
        #[arg(long, default_value = "output/generated")]
        out: PathBuf,
    },
    /// Research authentic genre theory (BPM, scale, chords, groove) via Tavily
    ResearchStyle {
        /// Musical style or genre to research
        style: String,
    },
    /// Generate precision cover artwork via F13
    CoverArt {
        /// Visual prompt for the album/track cover
        #[arg(long)]
        prompt: String,
        /// Output file path prefix (extension auto-matched to svg/png)
        #[arg(long, default_value = "output/cover")]
        out: PathBuf,
    },
    /// Validate a Distil Labs JSONL dataset against the Rust MusicPattern schema
    ValidateDataset {
        /// Path to JSONL file (question/answer rows)
        #[arg(default_value = "distil/train.jsonl")]
        path: PathBuf,
    },
    /// Start the Ableton-style live audio engine controlled via MCP (stdio JSON-RPC 2.0) and MIDI
    Mcp {
        /// Run headless without opening a live audio output stream
        #[arg(long, default_value_t = false)]
        no_audio: bool,
        /// Create a virtual MIDI input port ("Techno-Oligarchs Live") on Linux/macOS
        #[arg(long, default_value_t = false)]
        virtual_midi: bool,
        /// Connect to an existing hardware/software MIDI input port (substring match)
        #[arg(long)]
        midi_port: Option<String>,
        /// Optionally pre-load a preset (berlin-techno, lofi-hiphop, synthwave)
        #[arg(long)]
        preset: Option<String>,
    },
    /// Play a live endless radio session directly in the terminal (Ctrl+C to stop)
    Live {
        /// Preset style or genre (e.g. berlin-techno, lofi-hiphop, synthwave, ambient)
        #[arg(long, default_value = "berlin-techno")]
        style: String,
        /// Optional FM frequency to tune into (87.5..=108.0 MHz)
        #[arg(long)]
        freq: Option<f32>,
        /// Enable never-repeating endless procedural bar evolution
        #[arg(long, default_value_t = true)]
        endless: bool,
        /// Create a virtual MIDI input port so external controllers/DAWs can jam live
        #[arg(long, default_value_t = false)]
        virtual_midi: bool,
        /// Connect to an existing MIDI input port (substring match)
        #[arg(long)]
        midi_port: Option<String>,
    },
    /// Launch the NULLFUNK NF-01 native autonomous radio-synth GUI
    Gui {
        /// Initial station style: berlin-techno, lofi-hiphop, synthwave, etc.
        #[arg(long, default_value = "berlin-techno")]
        style: String,
        /// Optional starting FM frequency (87.5..=108.0 MHz)
        #[arg(long)]
        freq: Option<f32>,
        /// Create a virtual MIDI input port so external controllers/DAWs can jam live
        #[arg(long, default_value_t = false)]
        virtual_midi: bool,
        /// Connect to an existing MIDI input port (substring match)
        #[arg(long)]
        midi_port: Option<String>,
    },
    /// Launch NULLFUNK NF-01 in endless autonomous radio mode (GUI by default, or --headless for terminal/daemon playback)
    Radio {
        /// Starting FM frequency (87.5..=108.0 MHz; default 91.3 MHz RUSTY TAPE // LO-FI SHELTER)
        #[arg(long, default_value_t = 91.3)]
        freq: f32,
        /// Run completely headless in the terminal without loading any GUI/display server
        #[arg(long, default_value_t = false)]
        headless: bool,
        /// Create a virtual MIDI input port so external controllers/DAWs can jam live
        #[arg(long, default_value_t = false)]
        virtual_midi: bool,
        /// Connect to an existing MIDI input port (substring match)
        #[arg(long)]
        midi_port: Option<String>,
    },
    /// Request a single validated Autonomous Radio DjDirective from Offline SLM or Gemini
    Dj {
        /// Listener request or mood shift prompt
        #[arg(long)]
        prompt: String,
        /// Inference backend: offline (Distil Labs SLM via llama-server) or gemini
        #[arg(long, value_enum, default_value_t = Backend::Offline)]
        backend: Backend,
        /// Current radio state summary for context
        #[arg(
            long,
            default_value = "95.1 MHz BUNKER 04 TECHNO, berlin-techno, 134 BPM, F minor, energy 0.72"
        )]
        state: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let _ = dotenvy::dotenv();
    let cli = Cli::parse();

    match cli.command {
        Commands::Demo { style, out } => {
            let safe_out = sanitize_output_path(&out)?;
            let pattern = MusicPattern::demo_preset(&style);
            render_outputs(&pattern, &safe_out)?;
        }
        Commands::Generate {
            prompt,
            backend,
            research,
            out,
        } => {
            let safe_out = sanitize_output_path(&out)?;
            let full_prompt = if research {
                println!("Researching style theory via Tavily...");
                let brief = tavily::research_style(&prompt).await?;
                let context = tavily::format_context(&brief);
                println!("Tavily brief:\n{context}\n");
                format!("{prompt}\n\nStyle theory context:\n{context}")
            } else {
                prompt
            };

            let t0 = Instant::now();
            let pattern = match backend {
                Backend::Offline => llm::generate_offline(&full_prompt).await?,
                Backend::Gemini => llm::generate_gemini(&full_prompt).await?,
            };
            let elapsed_ms = t0.elapsed().as_millis();
            println!(
                "Generated '{}' ({}, {} BPM, {}) in {} ms",
                pattern.title, pattern.style, pattern.bpm, pattern.key, elapsed_ms
            );

            render_outputs(&pattern, &safe_out)?;
        }
        Commands::ResearchStyle { style } => {
            let result = tavily::research_style(&style).await?;
            println!("=== Tavily Music Style Brief: {style} ===\n");
            println!("{}", tavily::format_context(&result));
        }
        Commands::CoverArt { prompt, out } => {
            let safe_out = sanitize_output_path(&out)?;
            let (bytes, ext) = f13::generate_cover_art(&prompt).await?;
            let path = safe_out.with_extension(ext);
            if let Some(parent) = path.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            fs::write(&path, bytes)?;
            println!("Saved F13 cover art to {}", path.display());
        }
        Commands::ValidateDataset { path } => {
            let content = fs::read_to_string(&path)
                .with_context(|| format!("failed to read {}", path.display()))?;
            let mut valid = 0usize;
            for (idx, line) in content.lines().enumerate() {
                if line.trim().is_empty() {
                    continue;
                }
                let row: serde_json::Value = serde_json::from_str(line)
                    .with_context(|| format!("line {} invalid JSON", idx + 1))?;
                let answer = row["answer"]
                    .as_str()
                    .with_context(|| format!("line {} missing 'answer' string", idx + 1))?;
                MusicPattern::parse_and_validate(answer)
                    .with_context(|| format!("line {} failed MusicPattern validation", idx + 1))?;
                valid += 1;
            }
            println!(
                "Validated {valid} dataset rows in {} — 100% OK.",
                path.display()
            );
        }
        Commands::Mcp {
            no_audio,
            virtual_midi,
            midi_port,
            preset,
        } => {
            let mut server = McpServer::new(
                !no_audio,
                virtual_midi,
                midi_port.as_deref(),
                preset.as_deref(),
            );
            server.run_stdio().await?;
        }
        Commands::Live {
            style,
            freq,
            endless,
            virtual_midi,
            midi_port,
        } => {
            let engine = LiveEngine::start(true);
            let mut midi = MidiController::new();
            let _ = engine.set_endless_params(Some(endless), None, None, None, None)?;
            if let Some(mhz) = freq {
                engine.tune_frequency(mhz)?;
                engine.set_playing(true)?;
            } else {
                let pattern = MusicPattern::demo_preset(&style);
                engine.load_pattern(&pattern, true)?;
            }

            if let Some(ref port) = midi_port {
                let connected = midi.connect_port(port, Arc::clone(&engine.state))?;
                println!("MIDI input connected: {connected}");
            } else if virtual_midi {
                let created =
                    midi.create_virtual_port("NULLFUNK NF-01", Arc::clone(&engine.state))?;
                println!("Virtual MIDI input ready: {created}");
            }

            let radio = engine.radio_snapshot()?;
            println!(
                "NULLFUNK NF-01 LIVE: {:.1} MHz · {} ({}, {}, endless={}) — audio_active={}. Press Ctrl+C to stop.",
                radio.frequency_mhz,
                radio.station_name,
                radio.current_genre.display_name(),
                radio.current_key,
                radio.endless_mode,
                engine.audio_active()
            );
            tokio::signal::ctrl_c().await?;
            engine.set_playing(false)?;
            println!("\nTransmission ended.");
        }
        Commands::Gui {
            style,
            freq,
            virtual_midi,
            midi_port,
        } => {
            #[cfg(feature = "gui")]
            {
                let rt_handle = tokio::runtime::Handle::current();
                ui::run_gui(&style, freq, virtual_midi, midi_port.as_deref(), rt_handle)?;
            }
            #[cfg(not(feature = "gui"))]
            {
                let _ = (style, freq, virtual_midi, midi_port);
                bail!(
                    "GUI feature is disabled (compiled with --no-default-features). Use 'mcp', 'live', 'radio --headless', or rebuild with '--features gui'."
                );
            }
        }
        Commands::Radio {
            freq,
            headless,
            virtual_midi,
            midi_port,
        } => {
            if headless || !cfg!(feature = "gui") {
                run_headless_radio(freq, true, virtual_midi, midi_port.as_deref()).await?;
            } else {
                #[cfg(feature = "gui")]
                {
                    let rt_handle = tokio::runtime::Handle::current();
                    ui::run_gui(
                        "lofi-hiphop",
                        Some(freq),
                        virtual_midi,
                        midi_port.as_deref(),
                        rt_handle,
                    )?;
                }
            }
        }
        Commands::Dj {
            prompt,
            backend,
            state,
        } => {
            let t0 = Instant::now();
            let directive = match backend {
                Backend::Offline => llm::dj_direct_offline(&prompt, &state).await?,
                Backend::Gemini => llm::dj_direct_gemini(&prompt, &state).await?,
            };
            let elapsed_ms = t0.elapsed().as_millis();
            println!(
                "{}",
                serde_json::to_string_pretty(&directive)
                    .context("failed to serialize DjDirective")?
            );
            eprintln!(
                "DJ directive generated via {:?} in {} ms ({:.1} MHz · {})",
                backend, elapsed_ms, directive.frequency_mhz, directive.station_name
            );
        }
    }

    Ok(())
}

async fn run_headless_radio(
    freq: f32,
    endless: bool,
    virtual_midi: bool,
    midi_port: Option<&str>,
) -> Result<()> {
    let engine = LiveEngine::start(true);
    let mut midi = MidiController::new();
    let _ = engine.set_endless_params(Some(endless), None, None, None, None)?;
    engine.tune_frequency(freq)?;
    engine.set_playing(true)?;

    if let Some(port) = midi_port {
        let connected = midi.connect_port(port, Arc::clone(&engine.state))?;
        println!("MIDI input connected: {connected}");
    } else if virtual_midi {
        let created = midi.create_virtual_port("NULLFUNK NF-01", Arc::clone(&engine.state))?;
        println!("Virtual MIDI input ready: {created}");
    }

    let radio = engine.radio_snapshot()?;
    println!(
        "NULLFUNK NF-01 HEADLESS RADIO: {:.1} MHz · {} ({}, {}, endless={}) — audio_active={}. Press Ctrl+C to stop.",
        radio.frequency_mhz,
        radio.station_name,
        radio.current_genre.display_name(),
        radio.current_key,
        radio.endless_mode,
        engine.audio_active()
    );
    tokio::signal::ctrl_c().await?;
    engine.set_playing(false)?;
    println!("\nTransmission ended.");
    Ok(())
}

fn sanitize_output_path(path: &Path) -> Result<PathBuf> {
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            bail!(
                "Refusing output path '{}' containing parent directory traversal ('..')",
                path.display()
            );
        }
    }
    Ok(path.to_path_buf())
}

fn render_outputs(pattern: &MusicPattern, prefix: &Path) -> Result<()> {
    let json_path = prefix.with_extension("json");
    let mid_path = prefix.with_extension("mid");
    let wav_path = prefix.with_extension("wav");

    if let Some(parent) = json_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    fs::write(&json_path, serde_json::to_string_pretty(pattern)?)?;
    fs::write(&mid_path, midi::encode_smf(pattern))?;
    let pcm = synth::render_pcm(pattern);
    fs::write(&wav_path, synth::encode_wav(&pcm, synth::SAMPLE_RATE))?;

    println!("Wrote:");
    println!("  JSON: {}", json_path.display());
    println!("  MIDI: {}", mid_path.display());
    println!("  WAV:  {}", wav_path.display());
    Ok(())
}
