//! Native industrial hardware GUI for **NULLFUNK NF-01** built with `eframe` / `egui`.
//! Faithfully implements the repository's reference hardware designs:
//! - `assets/ui-radio-faceplate.svg` (Main Radio-Synth Faceplate: rugged gunmetal + ochre corner armor,
//!   pure-black 4-section OP-1 OLED with FM dial, twin wireframe tape reels, interactive SVF curve,
//!   dual-trace live oscilloscope, 4 radial-tick OP-1 encoders, speaker matrix, DJ ticker, 8 station keys & transport)
//! - `assets/ui-dj-console.svg` (3-column Autonomous AI DJ Log, vertical Stem Mixer + OP-1 3D Wireframe EQ,
//!   interactive Energy/Chaos Phosphor Radar + 6 Radio DSP radial-tick encoders)

use anyhow::{Result, anyhow};
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, RichText, Stroke, Vec2};
use std::f32::consts::{PI, TAU};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use crate::engine::generator::{LiveGenre, frequency_for_genre};
use crate::engine::live::{
    Clip, FilterMode, LaunchQuantize, LiveEngine, SessionSnapshot, SynthPatch, TrackSummary,
};
use crate::engine::midi;
use crate::engine::midi_in::MidiController;
use crate::engine::synth;
use crate::llm::{self, Backend};
use crate::schema::{DjDirective, NoteEvent};

// Exact palette from `assets/ui-radio-faceplate.svg` & `assets/ui-dj-console.svg`
const BG_OUTER: Color32 = Color32::from_rgb(0x0F, 0x10, 0x0E);
const CHASSIS_TOP: Color32 = Color32::from_rgb(0x1E, 0x20, 0x1B);
const CHASSIS_BORDER: Color32 = Color32::from_rgb(0x3B, 0x3E, 0x36);
const PANEL_DARK: Color32 = Color32::from_rgb(0x14, 0x15, 0x12);
const CARD_DARK: Color32 = Color32::from_rgb(0x18, 0x1A, 0x16);
const OLED_BLACK: Color32 = Color32::from_rgb(0x05, 0x06, 0x05);
const OLED_GRID: Color32 = Color32::from_rgb(0x15, 0x18, 0x14);
const OCHRE_ARMOR: Color32 = Color32::from_rgb(0xD9, 0x9B, 0x26);
const OCHRE_GOLD: Color32 = Color32::from_rgb(0xE5, 0xA0, 0x24);
const AMBER_OLED: Color32 = Color32::from_rgb(0xFF, 0xB0, 0x00);
const TE_ORANGE: Color32 = Color32::from_rgb(0xFF, 0x5A, 0x1F);
const PHOSPHOR_GREEN: Color32 = Color32::from_rgb(0x4A, 0xDE, 0x80);
const OP1_BLUE: Color32 = Color32::from_rgb(0x5B, 0x8C, 0xFF);
const ENCODER_BLUE: Color32 = Color32::from_rgb(0x4B, 0x73, 0xB8);
const ENCODER_GREY: Color32 = Color32::from_rgb(0x9A, 0x9E, 0x94);
const BONE_WHITE: Color32 = Color32::from_rgb(0xF2, 0xEF, 0xE9);
const TEXT_LIGHT: Color32 = Color32::from_rgb(0xEC, 0xE8, 0xDC);
const TEXT_MUTED: Color32 = Color32::from_rgb(0x8C, 0x90, 0x83);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UiView {
    Faceplate,
    DjConsole,
    JamSteps,
}

enum AiEvent {
    DjDirective(
        Box<DjDirective>,
        String,
        u128,
        Option<(&'static str, &'static str)>,
    ),
    DjError(String),
    SlmHealth(bool),
}

struct DjLogEntry {
    bar: u64,
    latency_ms: u128,
    source: String,
    text: String,
}

struct DemoPreset {
    label: &'static str,
    file: &'static str,
    prompt: &'static str,
    json: &'static str,
}

const DEMO_PRESETS: &[DemoPreset] = &[
    DemoPreset {
        label: "01 ACID 303",
        file: "01_acid_reactor_303.json",
        prompt: "copper wire sparking in the bunker",
        json: include_str!("../../../../assets/demo-presets/01_acid_reactor_303.json"),
    },
    DemoPreset {
        label: "02 FUNK",
        file: "02_chrome_soul_funk.json",
        prompt: "found a warm tape under the floorboards",
        json: include_str!("../../../../assets/demo-presets/02_chrome_soul_funk.json"),
    },
    DemoPreset {
        label: "03 DUB",
        file: "03_kingston_reggae_dub.json",
        prompt: "heavy fog over the flooded subway",
        json: include_str!("../../../../assets/demo-presets/03_kingston_reggae_dub.json"),
    },
    DemoPreset {
        label: "04 MAQAM",
        file: "04_eastern_maqam_downtempo.json",
        prompt: "orange dust drifting across the dry basin",
        json: include_str!("../../../../assets/demo-presets/04_eastern_maqam_downtempo.json"),
    },
    DemoPreset {
        label: "05 JAZZ",
        file: "05_smoke_jazz_club.json",
        prompt: "last candle in the empty lounge",
        json: include_str!("../../../../assets/demo-presets/05_smoke_jazz_club.json"),
    },
    DemoPreset {
        label: "06 CLASSICAL",
        file: "06_chamber_classical.json",
        prompt: "rain on the cracked conservatory glass",
        json: include_str!("../../../../assets/demo-presets/06_chamber_classical.json"),
    },
    DemoPreset {
        label: "07 AMBIENT",
        file: "07_ash_ambient_koto.json",
        prompt: "3 AM ash snow, I can't sleep",
        json: include_str!("../../../../assets/demo-presets/07_ash_ambient_koto.json"),
    },
    DemoPreset {
        label: "08 DRONE",
        file: "08_monolith_drone.json",
        prompt: "just the reactor hum keeping the frost back",
        json: include_str!("../../../../assets/demo-presets/08_monolith_drone.json"),
    },
];

pub fn run_gui(
    initial_style: &str,
    initial_freq: Option<f32>,
    virtual_midi: bool,
    midi_port: Option<&str>,
    rt_handle: tokio::runtime::Handle,
) -> Result<()> {
    let engine = LiveEngine::start(true);
    let mut midi = MidiController::new();

    let start_genre = LiveGenre::parse(initial_style);
    let start_mhz = initial_freq.unwrap_or_else(|| frequency_for_genre(start_genre));
    let _ = engine.set_endless_params(Some(true), Some(0.48), Some(0.55), Some(0.0), Some(0.16));
    let _ = engine.set_overlays(Some(0.36), Some(0.28), Some(0.18));
    let _ = engine.set_master_fx(
        None,
        None,
        None,
        Some(4_800.0),
        Some(0.10),
        Some(0.28),
        None,
        None,
        Some(0.38),
        None,
    );
    let _ = engine.tune_frequency(start_mhz)?;
    let _ = engine.set_playing(true);

    let midi_label = if let Some(port) = midi_port {
        match midi.connect_port(port, Arc::clone(&engine.state)) {
            Ok(name) => format!("MIDI: {name}"),
            Err(err) => format!("MIDI err: {err}"),
        }
    } else if virtual_midi {
        match midi.create_virtual_port("NULLFUNK NF-01", Arc::clone(&engine.state)) {
            Ok(name) => format!("MIDI: {name}"),
            Err(err) => format!("MIDI err: {err}"),
        }
    } else {
        "MIDI: off".to_string()
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("NULLFUNK NF-01 — Autonomous Post-Apocalyptic Radio-Synth")
            .with_icon(Arc::new(build_nf01_window_icon()))
            .with_inner_size([1240.0, 720.0])
            .with_min_inner_size([1080.0, 650.0])
            .with_maximized(true),
        ..Default::default()
    };

    let selected_track = engine
        .snapshot()
        .ok()
        .and_then(|s| s.tracks.first().map(|t| t.id.clone()));
    let app = NullfunkApp::new(engine, midi, midi_label, selected_track, rt_handle);

    eframe::run_native(
        "NULLFUNK NF-01",
        options,
        Box::new(move |cc| {
            apply_nullfunk_theme(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
    .map_err(|err| anyhow!("failed to launch NULLFUNK NF-01 GUI: {err}"))
}

fn apply_nullfunk_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(10.0, 4.0);

    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_OUTER;
    visuals.panel_fill = BG_OUTER;
    visuals.extreme_bg_color = OLED_BLACK;
    visuals.override_text_color = Some(TEXT_LIGHT);

    visuals.widgets.noninteractive.bg_fill = PANEL_DARK;
    visuals.widgets.noninteractive.bg_stroke =
        Stroke::new(1.0_f32, Color32::from_rgb(0x33, 0x36, 0x2E));
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    visuals.widgets.inactive.bg_fill = Color32::from_rgb(0x1E, 0x20, 0x1B);
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(0x1E, 0x20, 0x1B);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, CHASSIS_BORDER);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x2B, 0x2E, 0x27);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x2B, 0x2E, 0x27);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, Color32::from_rgb(0x5E, 0x62, 0x55));
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = Color32::from_rgb(0x36, 0x3A, 0x31);
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(0x36, 0x3A, 0x31);
    visuals.widgets.active.bg_stroke = Stroke::new(1.4_f32, OCHRE_GOLD);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0xE5, 0xA0, 0x24, 65);
    visuals.selection.stroke = Stroke::new(1.5_f32, OCHRE_GOLD);
    style.visuals = visuals;
    ctx.set_style(style);
}

struct NullfunkApp {
    engine: LiveEngine,
    _midi: MidiController,
    midi_label: String,
    selected_track_id: Option<String>,
    selected_bar: u8,
    dj_prompt: String,
    ai_backend: Backend,
    auto_dj_enabled: bool,
    last_auto_dj_bar: u64,
    dj_shift_seed: u64,
    dj_busy: bool,
    dj_history: Vec<DjLogEntry>,
    status_msg: String,
    rt_handle: tokio::runtime::Handle,
    ai_tx: mpsc::Sender<AiEvent>,
    ai_rx: mpsc::Receiver<AiEvent>,
    new_track_counter: usize,
    reel_angle: f32,
    radar_angle: f32,
    active_view: UiView,
    slm_online: bool,
    last_slm_probe: std::time::Instant,
    eq_low: f32,
    eq_mid: f32,
    eq_high: f32,
    last_transition_label: String,
    vis_low: f32,
    vis_mid: f32,
    vis_high: f32,
    vis_time: f32,
    active_demo_preset: Option<usize>,
}

impl NullfunkApp {
    fn new(
        engine: LiveEngine,
        midi: MidiController,
        midi_label: String,
        selected_track_id: Option<String>,
        rt_handle: tokio::runtime::Handle,
    ) -> Self {
        let (ai_tx, ai_rx) = mpsc::channel();
        let initial_log = engine
            .radio_snapshot()
            .map(|r| r.dj_log)
            .unwrap_or_else(|_| {
                "NF-01 solar receiver online. Locked onto 90.9 MHz SPREE RAIN LO-FI.".to_string()
            });
        Self {
            engine,
            _midi: midi,
            midi_label,
            selected_track_id,
            selected_bar: 0,
            dj_prompt: "Rainy bunker ambient lo-fi with warm tape pads and distant kalimba echoes"
                .to_string(),
            ai_backend: Backend::Offline,
            auto_dj_enabled: false,
            last_auto_dj_bar: 0,
            dj_shift_seed: 1,
            dj_busy: false,
            dj_history: vec![DjLogEntry {
                bar: 0,
                latency_ms: 0,
                source: "BOOT".to_string(),
                text: initial_log,
            }],
            status_msg: "100% OFFLINE · READY".to_string(),
            rt_handle,
            ai_tx,
            ai_rx,
            new_track_counter: 1,
            reel_angle: 0.0,
            radar_angle: 0.0,
            active_view: match std::env::var("NF01_INITIAL_VIEW")
                .unwrap_or_default()
                .to_lowercase()
                .as_str()
            {
                "console" | "dj" => UiView::DjConsole,
                "jam" | "steps" => UiView::JamSteps,
                _ => UiView::Faceplate,
            },
            slm_online: false,
            last_slm_probe: std::time::Instant::now()
                .checked_sub(std::time::Duration::from_secs(10))
                .unwrap_or_else(std::time::Instant::now),
            eq_low: 0.52,
            eq_mid: 0.58,
            eq_high: 0.64,
            last_transition_label: "91.3 RUSTY TAPE · LOCKED".to_string(),
            vis_low: 0.0,
            vis_mid: 0.0,
            vis_high: 0.0,
            vis_time: 0.0,
            active_demo_preset: None,
        }
    }

    fn trigger_dj_request(&mut self, prompt_override: Option<String>, allow_fallback: bool) {
        if self.dj_busy {
            return;
        }
        let prompt = prompt_override.unwrap_or_else(|| self.dj_prompt.trim().to_string());
        if prompt.is_empty() {
            self.status_msg = "Enter a vibe or request for the Radio DJ first.".to_string();
            return;
        }

        let (state_summary, current_mhz) = match self.engine.snapshot() {
            Ok(s) => (
                format!(
                    "{:.1} MHz {}, {}, {:.0} BPM, {}, energy={:.2}, mutation={:.2}, static={:.2}, tape={:.2}, bar={}",
                    s.radio.frequency_mhz,
                    s.radio.station_name,
                    s.radio.current_genre.as_str(),
                    s.transport.bpm,
                    s.radio.current_key,
                    s.radio.energy,
                    s.radio.mutation_rate,
                    s.radio.radio_static,
                    s.radio.tape_wear,
                    s.radio.bar_counter
                ),
                s.radio.frequency_mhz,
            ),
            Err(_) => (
                "90.9 MHz SPREE RAIN LO-FI, lofi-hiphop, 82 BPM".to_string(),
                90.9,
            ),
        };

        self.dj_busy = true;
        self.dj_shift_seed = self.dj_shift_seed.wrapping_add(17);
        let seed = self.dj_shift_seed;
        let backend = self.ai_backend;
        let tx = self.ai_tx.clone();
        self.status_msg = format!("Tuning {:?} Radio DJ...", backend);

        self.rt_handle.spawn(async move {
            let t0 = std::time::Instant::now();
            let res = match backend {
                Backend::Offline => llm::dj_direct_offline(&prompt, &state_summary).await,
                Backend::Gemini => llm::dj_direct_gemini(&prompt, &state_summary).await,
            };
            let elapsed_ms = t0.elapsed().as_millis();
            let inst_hint = llm::extract_instrument_hint(&prompt);
            match res {
                Ok(directive) => {
                    let source = match backend {
                        Backend::Offline => "DISTIL SLM",
                        Backend::Gemini => "GEMINI DJ",
                    };
                    let _ = tx.send(AiEvent::DjDirective(
                        Box::new(directive),
                        source.to_string(),
                        elapsed_ms,
                        inst_hint,
                    ));
                }
                Err(err) => {
                    if allow_fallback || backend == Backend::Offline {
                        let fallback = llm::directive_from_prompt(&prompt, seed, current_mhz);
                        let _ = tx.send(AiEvent::DjDirective(
                            Box::new(fallback),
                            "LOCAL DJ".to_string(),
                            elapsed_ms,
                            inst_hint,
                        ));
                    } else {
                        let _ = tx.send(AiEvent::DjError(format!("{err}")));
                    }
                }
            }
        });
    }

    fn export_live_session(&mut self) {
        match self.engine.export_pattern() {
            Ok(pattern) => {
                let prefix = Path::new("output/nullfunk_live");
                let _ = fs::create_dir_all("output");
                let write_res = (|| -> Result<()> {
                    fs::write(
                        prefix.with_extension("json"),
                        serde_json::to_string_pretty(&pattern)?,
                    )?;
                    fs::write(prefix.with_extension("mid"), midi::encode_smf(&pattern))?;
                    let pcm = synth::render_pcm(&pattern);
                    fs::write(
                        prefix.with_extension("wav"),
                        synth::encode_wav(&pcm, synth::SAMPLE_RATE),
                    )?;
                    Ok(())
                })();
                self.status_msg = match write_res {
                    Ok(()) => "Exported output/nullfunk_live.{json,mid,wav}".to_string(),
                    Err(err) => format!("Export failed: {err}"),
                };
            }
            Err(err) => self.status_msg = format!("Export failed: {err}"),
        }
    }

    fn add_new_track(&mut self, patch: SynthPatch, prefix: &str) {
        let id = format!("{prefix}-{}", self.new_track_counter);
        self.new_track_counter += 1;
        let ch = ((self.new_track_counter % 8) as u8).min(8);
        if let Err(err) = self.engine.create_track(id.clone(), id.clone(), ch, patch) {
            self.status_msg = format!("Add track error: {err}");
            return;
        }
        let default_clip = Clip {
            id: "main".to_string(),
            name: format!("{id} main"),
            bars: 3,
            steps_per_bar: 16,
            notes: vec![
                NoteEvent {
                    step: 2,
                    pitch: 60,
                    velocity: 92,
                    duration_steps: 4,
                },
                NoteEvent {
                    step: 10,
                    pitch: 67,
                    velocity: 84,
                    duration_steps: 4,
                },
                NoteEvent {
                    step: 22,
                    pitch: 64,
                    velocity: 88,
                    duration_steps: 6,
                },
            ],
        };
        let _ = self
            .engine
            .upsert_clip(&id, default_clip, Some(LaunchQuantize::Bar));
        self.selected_track_id = Some(id.clone());
        self.status_msg = format!("Added polymetric layer '{id}' (bar-quantized).");
    }

    #[allow(clippy::too_many_arguments)]
    fn tune_station_preset(
        &mut self,
        mhz: f32,
        energy: f32,
        rain: f32,
        vinyl: f32,
        tape: f32,
        cutoff_hz: f32,
        reverb: f32,
    ) {
        if let Ok(r) = self.engine.tune_frequency(mhz) {
            self.status_msg = format!("LOCKED {:.1} MHz · {}", mhz, r.station_name);
        }
        let _ = self.engine.set_endless_params(
            Some(true),
            Some(energy),
            Some(0.55),
            Some(0.0),
            Some(tape),
        );
        let _ = self
            .engine
            .set_overlays(Some(rain), Some(vinyl), Some(0.16));
        let _ = self.engine.set_master_fx(
            None,
            None,
            None,
            Some(cutoff_hz),
            None,
            None,
            None,
            None,
            Some(reverb),
            None,
        );
        let _ = self.engine.set_playing(true);
        self.active_demo_preset = None;
    }

    fn apply_demo_preset(&mut self, idx: usize) {
        let Some(preset) = DEMO_PRESETS.get(idx) else {
            return;
        };
        match DjDirective::parse_and_validate(preset.json) {
            Ok(directive) => {
                let _ = self.engine.set_playing(true);
                match self.engine.apply_dj_directive(&directive) {
                    Ok(radio) => {
                        self.active_demo_preset = Some(idx);
                        self.dj_prompt = preset.prompt.to_string();
                        self.status_msg = format!(
                            "DEMO {} · {} ({}, {} BPM, {})",
                            preset.label,
                            directive.station_name,
                            directive.genre,
                            directive.bpm,
                            directive.key
                        );
                        self.last_transition_label = format!("DEMO · {}", preset.file);
                        self.dj_history.push(DjLogEntry {
                            bar: radio.bar_counter,
                            latency_ms: 0,
                            source: format!("QWEN DEMO · {}", preset.file),
                            text: format!("\"{}\" -> {}", preset.prompt, directive.dj_log),
                        });
                        if self.dj_history.len() > 24 {
                            self.dj_history.remove(0);
                        }
                    }
                    Err(err) => {
                        self.status_msg = format!("Demo preset error: {err}");
                    }
                }
            }
            Err(err) => {
                self.status_msg = format!("Invalid demo JSON {}: {err}", preset.file);
            }
        }
    }
}

impl eframe::App for NullfunkApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Instant 1 / 2 / 3 view switching when not typing in a text field
        if !ctx.wants_keyboard_input() {
            ctx.input(|i| {
                if i.key_pressed(egui::Key::Num1) {
                    self.active_view = UiView::Faceplate;
                } else if i.key_pressed(egui::Key::Num2) {
                    self.active_view = UiView::DjConsole;
                } else if i.key_pressed(egui::Key::Num3) {
                    self.active_view = UiView::JamSteps;
                }
            });
        }

        // Non-blocking loopback health probe for local Distil SLM (127.0.0.1:8080) every 4s
        if self.last_slm_probe.elapsed() >= std::time::Duration::from_secs(4) {
            self.last_slm_probe = std::time::Instant::now();
            let tx = self.ai_tx.clone();
            self.rt_handle.spawn(async move {
                let online = tokio::time::timeout(
                    std::time::Duration::from_millis(250),
                    tokio::net::TcpStream::connect("127.0.0.1:8080"),
                )
                .await
                .is_ok_and(|res| res.is_ok());
                let _ = tx.send(AiEvent::SlmHealth(online));
            });
        }

        while let Ok(ev) = self.ai_rx.try_recv() {
            match ev {
                AiEvent::SlmHealth(online) => {
                    self.slm_online = online;
                }
                AiEvent::DjDirective(directive, source, latency_ms, inst_hint) => {
                    self.dj_busy = false;
                    let prev_info = self.engine.radio_snapshot().ok();
                    match self.engine.apply_dj_directive(&directive) {
                        Ok(radio) => {
                            if let Some((role, inst)) = inst_hint {
                                let _ = self.engine.swap_track_instrument(role, inst);
                            }
                            if let Some(prev) = prev_info {
                                self.last_transition_label = format!(
                                    "{} ──▶ {}",
                                    prev.current_genre.display_name().to_uppercase(),
                                    radio.current_genre.display_name().to_uppercase()
                                );
                            }
                            self.dj_history.insert(
                                0,
                                DjLogEntry {
                                    bar: radio.bar_counter,
                                    latency_ms,
                                    source: source.clone(),
                                    text: directive.dj_log.clone(),
                                },
                            );
                            self.dj_history.truncate(8);
                            self.status_msg = format!(
                                "{source} ({latency_ms}ms) → {} · {} ({} BPM)",
                                directive.genre, directive.station_name, directive.bpm
                            );
                        }
                        Err(err) => self.status_msg = format!("DJ apply error: {err}"),
                    }
                }
                AiEvent::DjError(err) => {
                    self.dj_busy = false;
                    self.status_msg = format!("DJ error: {err}");
                }
            }
        }

        let snap = match self.engine.snapshot() {
            Ok(s) => s,
            Err(err) => {
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(BG_OUTER).inner_margin(24.0))
                    .show(ctx, |ui| {
                        ui.colored_label(TE_ORANGE, format!("Audio engine state error: {err}"));
                    });
                return;
            }
        };

        // Always keep selected_track_id valid across station switches
        let selected_valid = self
            .selected_track_id
            .as_deref()
            .is_some_and(|id| snap.tracks.iter().any(|t| t.id == id));
        if !selected_valid {
            self.selected_track_id = snap.tracks.first().map(|t| t.id.clone());
        }

        // Autonomous DJ shift every 8 bars when AUTO-DJ is active
        if self.auto_dj_enabled
            && snap.transport.playing
            && !self.dj_busy
            && snap.radio.bar_counter >= self.last_auto_dj_bar.saturating_add(8)
        {
            self.last_auto_dj_bar = snap.radio.bar_counter;
            self.trigger_dj_request(
                Some(
                    "Autonomous 8-bar post-apocalyptic broadcast evolution: shift atmosphere, filter, or station smoothly."
                        .to_string(),
                ),
                true,
            );
        }

        if snap.transport.playing {
            self.reel_angle = (self.reel_angle + snap.transport.bpm * 0.00048).rem_euclid(TAU);
            self.radar_angle = (self.radar_angle + 0.032).rem_euclid(TAU);
            // Live 3-band (LOW / MID / HIGH) energy extraction from the 128-sample scope buffer
            let (raw_lo, raw_mid, raw_hi) = extract_3band_energy(
                &snap.radio.scope_wave,
                snap.radio.meter_l.max(snap.radio.meter_r),
            );
            let smooth = |cur: f32, target: f32, atk: f32, rel: f32| -> f32 {
                let c = if target > cur { atk } else { rel };
                (cur + c * (target - cur)).clamp(0.0, 1.5)
            };
            self.vis_low = smooth(self.vis_low, raw_lo, 0.45, 0.14);
            self.vis_mid = smooth(self.vis_mid, raw_mid, 0.38, 0.14);
            self.vis_high = smooth(self.vis_high, raw_hi, 0.52, 0.18);
            self.vis_time = (self.vis_time + 0.026 + self.vis_low * 0.030 + self.vis_high * 0.022)
                .rem_euclid(TAU * 64.0);
        } else {
            self.vis_low *= 0.88;
            self.vis_mid *= 0.88;
            self.vis_high *= 0.88;
            self.vis_time = (self.vis_time + 0.008).rem_euclid(TAU * 64.0);
        }
        if snap.transport.playing || self.dj_busy {
            ctx.request_repaint_after(Duration::from_millis(33));
        }

        // Full-window rugged gunmetal enclosure matching `assets/ui-radio-faceplate.svg`
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG_OUTER).inner_margin(10.0))
            .show(ctx, |ui| {
                let panel_size = ui.available_size();
                let outer_resp = egui::Frame::new()
                    .fill(CHASSIS_TOP)
                    .stroke(Stroke::new(2.5_f32, CHASSIS_BORDER))
                    .corner_radius(CornerRadius::same(18))
                    .inner_margin(egui::Margin::symmetric(24, 16))
                    .show(ui, |ui| {
                        ui.set_min_size(Vec2::new(
                            (panel_size.x - 48.0).max(100.0),
                            (panel_size.y - 32.0).max(100.0),
                        ));
                        // --- TOP HEADER BAR (matches ui-radio-faceplate.svg lines 22-39) ---
                        self.render_header_bar(ui, &snap);
                        ui.add_space(10.0);

                        match self.active_view {
                            UiView::Faceplate => self.render_faceplate_view(ui, &snap),
                            UiView::DjConsole => self.render_dj_console_view(ui, &snap),
                            UiView::JamSteps => self.render_jam_steps_view(ui, &snap),
                        }
                    });

                // Paint COM-UNIT-07 weathered ochre corner armor L-brackets (exact match to SVG!)
                paint_ochre_corner_armor(ui.painter(), outer_resp.response.rect);
            });
    }
}

impl NullfunkApp {
    fn render_header_bar(&mut self, ui: &mut egui::Ui, snap: &SessionSnapshot) {
        ui.horizontal(|ui| {
            // Ochre NF-01 spec badge (matches assets/nullfunk-logo.svg & ui-radio-faceplate.svg)
            egui::Frame::new()
                .fill(OCHRE_GOLD)
                .corner_radius(CornerRadius::same(5))
                .inner_margin(egui::Margin::symmetric(12, 4))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("NF-01")
                            .monospace()
                            .strong()
                            .size(13.5)
                            .color(Color32::from_rgb(0x12, 0x13, 0x11)),
                    );
                });

            ui.add_space(4.0);
            ui.label(
                RichText::new("NULLFUNK")
                    .monospace()
                    .strong()
                    .size(16.0)
                    .color(BONE_WHITE),
            );
            ui.label(
                RichText::new("// AUTONOMOUS RADIO-SYNTH")
                    .monospace()
                    .size(11.0)
                    .color(TEXT_MUTED),
            );

            ui.add_space(10.0);

            // Numbered TE-style View Mode Pills
            for (view, label) in [
                (UiView::Faceplate, "01 FACEPLATE"),
                (UiView::DjConsole, "02 DJ CONSOLE"),
                (UiView::JamSteps, "03 JAM & STEPS"),
            ] {
                let active = self.active_view == view;
                let btn = egui::Button::new(
                    RichText::new(label)
                        .monospace()
                        .strong()
                        .size(10.5)
                        .color(if active { Color32::BLACK } else { TEXT_LIGHT }),
                )
                .fill(if active { OCHRE_GOLD } else { PANEL_DARK })
                .stroke(Stroke::new(
                    1.2_f32,
                    if active { OCHRE_GOLD } else { CHASSIS_BORDER },
                ))
                .corner_radius(CornerRadius::same(12))
                .min_size(Vec2::new(96.0, 24.0));
                if ui.add(btn).clicked() {
                    self.active_view = view;
                }
            }

            // Right-aligned glowing status pills (matches ui-radio-faceplate.svg lines 29-38)
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(
                        egui::Button::new(RichText::new("EXPORT").monospace().size(10.0))
                            .fill(PANEL_DARK)
                            .stroke(Stroke::new(1.0_f32, CHASSIS_BORDER))
                            .corner_radius(CornerRadius::same(12)),
                    )
                    .clicked()
                {
                    self.export_live_session();
                }

                // DISTIL SLM LOOPBACK 127.0.0.1:8080 live status pill (matches ui-dj-console.svg)
                let slm_col = if self.slm_online {
                    PHOSPHOR_GREEN
                } else {
                    AMBER_OLED
                };
                let slm_txt = if self.slm_online {
                    "● DISTIL SLM LOOPBACK 127.0.0.1:8080"
                } else {
                    "○ LOCAL DJ · 127.0.0.1:8080"
                };
                egui::Frame::new()
                    .fill(Color32::from_rgb(0x11, 0x12, 0x10))
                    .stroke(Stroke::new(1.2_f32, CHASSIS_BORDER))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::symmetric(10, 4))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{slm_txt} · BAR #{:04}",
                                snap.radio.bar_counter
                            ))
                            .monospace()
                            .strong()
                            .size(10.0)
                            .color(slm_col),
                        );
                    });

                // AUTO-DJ 8B pill toggle
                let auto_col = if self.auto_dj_enabled {
                    AMBER_OLED
                } else {
                    TEXT_MUTED
                };
                let auto_btn = egui::Button::new(
                    RichText::new(if self.auto_dj_enabled {
                        "● AUTO-DJ 8B"
                    } else {
                        "○ AUTO-DJ 8B"
                    })
                    .monospace()
                    .strong()
                    .size(10.5)
                    .color(auto_col),
                )
                .fill(Color32::from_rgb(0x11, 0x12, 0x10))
                .stroke(Stroke::new(
                    1.3_f32,
                    if self.auto_dj_enabled {
                        AMBER_OLED
                    } else {
                        CHASSIS_BORDER
                    },
                ))
                .corner_radius(CornerRadius::same(14));
                if ui.add(auto_btn).clicked() {
                    self.auto_dj_enabled = !self.auto_dj_enabled;
                    self.last_auto_dj_bar = snap.radio.bar_counter;
                }

                // ∞ ENDLESS pill toggle
                let end_col = if snap.radio.endless_mode {
                    PHOSPHOR_GREEN
                } else {
                    TEXT_MUTED
                };
                let end_btn = egui::Button::new(
                    RichText::new(if snap.radio.endless_mode {
                        "● ∞ ENDLESS"
                    } else {
                        "○ ∞ ENDLESS"
                    })
                    .monospace()
                    .strong()
                    .size(10.5)
                    .color(end_col),
                )
                .fill(Color32::from_rgb(0x11, 0x12, 0x10))
                .stroke(Stroke::new(
                    1.3_f32,
                    if snap.radio.endless_mode {
                        PHOSPHOR_GREEN
                    } else {
                        CHASSIS_BORDER
                    },
                ))
                .corner_radius(CornerRadius::same(14));
                if ui.add(end_btn).clicked() {
                    let _ = self.engine.set_endless_params(
                        Some(!snap.radio.endless_mode),
                        None,
                        None,
                        None,
                        None,
                    );
                }
            });
        });
    }

    /// View 1: Faithful implementation of `assets/ui-radio-faceplate.svg`.
    fn render_faceplate_view(&mut self, ui: &mut egui::Ui, snap: &SessionSnapshot) {
        let total_w = ui.available_width();
        let avail_h = ui.available_height();
        let col_gap = 16.0;
        let left_w = (total_w * 0.54).max(480.0);
        let right_w = (total_w - left_w - col_gap).max(380.0);
        let btn_h = (avail_h * 0.11).clamp(58.0, 82.0);
        let dj_bar_est_h = 80.0;
        let demo_bar_est_h = 38.0;
        let bottom_deck_h = 88.0_f32.max(btn_h);
        let top_h = (avail_h - bottom_deck_h - dj_bar_est_h - demo_bar_est_h - 32.0).max(260.0);

        // --- 2-COLUMN MAIN FACEPLATE ---
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = col_gap;

            // LEFT HALF: PURE BLACK 4-SECTION OP-1 OLED VIEWPORT (with 3D audio-reactive wireframes)
            let (tuned_mhz, filter_update) = draw_faceplate_oled(
                ui,
                snap,
                self.reel_angle,
                self.vis_time,
                (self.vis_low, self.vis_mid, self.vis_high),
                Vec2::new(left_w, top_h),
            );
            if let Some(mhz) = tuned_mhz
                && let Ok(r) = self.engine.tune_frequency(mhz)
            {
                self.status_msg = format!("TUNED {:.1} MHz · {}", mhz, r.station_name);
            }
            if let Some((new_cut, new_res)) = filter_update {
                let _ = self.engine.set_master_fx(
                    None,
                    None,
                    None,
                    Some(new_cut),
                    Some(new_res),
                    None,
                    None,
                    None,
                    None,
                    None,
                );
            }

            // RIGHT HALF: TELEMETRY + SPEAKER MATRIX (top) & 4 OP-1 RADIAL-TICK ENCODERS (bottom)
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, top_h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    let row_gap = 14.0;
                    ui.spacing_mut().item_spacing.y = row_gap;

                    let speaker_sz = (top_h * 0.30).clamp(104.0, 152.0);
                    let top_gap = 12.0;

                    // Top Row: Distil Labs SLM Telemetry Card + Rounded-Square Speaker Matrix
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = top_gap;
                        let card_w = (right_w - speaker_sz - top_gap).max(220.0);
                        egui::Frame::new()
                            .fill(PANEL_DARK)
                            .stroke(Stroke::new(1.5_f32, Color32::from_rgb(0x34, 0x37, 0x2F)))
                            .corner_radius(CornerRadius::same(14))
                            .inner_margin(egui::Margin::symmetric(14, 10))
                            .show(ui, |ui| {
                                ui.set_width((card_w - 28.0).max(160.0));
                                ui.set_height((speaker_sz - 20.0).max(80.0));
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 4.0;
                                    ui.label(
                                        RichText::new("DISTIL LABS SLM // LOCAL DJ")
                                            .monospace()
                                            .strong()
                                            .size(10.5)
                                            .color(OCHRE_GOLD),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "MODEL: {} · {}",
                                            match self.ai_backend {
                                                Backend::Offline => "Qwen3.5-0.8B (Q4_K_M)",
                                                Backend::Gemini => "Gemini Flash",
                                            },
                                            self.midi_label
                                        ))
                                        .monospace()
                                        .size(10.5)
                                        .color(TEXT_LIGHT),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "ARC: {} · KEY: {} · LAYERS: {}/{}",
                                            snap.radio.section_name,
                                            snap.radio.current_key,
                                            snap.radio.active_overlay_count,
                                            snap.tracks.len()
                                        ))
                                        .monospace()
                                        .size(10.5)
                                        .color(PHOSPHOR_GREEN),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "STATUS: {}",
                                            if self.dj_busy {
                                                "TUNING AI DJ..."
                                            } else {
                                                &self.status_msg
                                            }
                                        ))
                                        .monospace()
                                        .size(9.5)
                                        .color(TEXT_MUTED),
                                    );
                                });
                            });

                        draw_rounded_speaker_matrix(ui, Vec2::splat(speaker_sz));
                    });

                    // Bottom Row: PRIMARY PERFORMANCE ENCODERS + FILTER / MODE / TEXTURE / OVERLAY DECK
                    let enc_outer_h = (top_h - speaker_sz - row_gap).max(190.0);
                    let enc_inner_w = (right_w - 28.0).max(320.0);
                    let enc_inner_h = (enc_outer_h - 24.0).max(160.0);
                    egui::Frame::new()
                        .fill(CARD_DARK)
                        .stroke(Stroke::new(1.5_f32, Color32::from_rgb(0x34, 0x37, 0x2F)))
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(egui::Margin::symmetric(14, 12))
                        .show(ui, |ui| {
                            ui.set_width(enc_inner_w);
                            ui.set_height(enc_inner_h);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 8.0;

                                // Header + Inline Master Filter Mode Switcher (LP / HP / BP / NOTCH)
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("PERFORMANCE DECK")
                                            .monospace()
                                            .strong()
                                            .size(10.5)
                                            .color(TEXT_MUTED),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            for (mode, lbl) in [
                                                (FilterMode::Notch, "NOTCH"),
                                                (FilterMode::BandPass, "BP"),
                                                (FilterMode::HighPass, "HP"),
                                                (FilterMode::LowPass, "LP"),
                                            ] {
                                                let active = snap.master_fx.filter_mode == mode;
                                                let btn = egui::Button::new(
                                                    RichText::new(lbl)
                                                        .monospace()
                                                        .strong()
                                                        .size(9.5)
                                                        .color(if active {
                                                            Color32::BLACK
                                                        } else {
                                                            TEXT_LIGHT
                                                        }),
                                                )
                                                .fill(if active {
                                                    AMBER_OLED
                                                } else {
                                                    PANEL_DARK
                                                })
                                                .corner_radius(CornerRadius::same(4));
                                                if ui
                                                    .add(btn)
                                                    .on_hover_text(
                                                        "Master SVF filter mode (affects music + rain/vinyl)",
                                                    )
                                                    .clicked()
                                                {
                                                    let _ = self.engine.set_master_fx(
                                                        None,
                                                        None,
                                                        Some(mode),
                                                        None,
                                                        None,
                                                        None,
                                                        None,
                                                        None,
                                                        None,
                                                        None,
                                                    );
                                                }
                                            }
                                            ui.label(
                                                RichText::new("FILTER:")
                                                    .monospace()
                                                    .size(9.5)
                                                    .color(TEXT_MUTED),
                                            );
                                        },
                                    );
                                });

                                let enc_gap = 8.0;
                                let col_w = ((enc_inner_w - 3.0 * enc_gap) / 4.0).max(74.0);
                                let outer_r =
                                    (col_w * 0.24).min(enc_inner_h * 0.17).clamp(24.0, 38.0);

                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = enc_gap;

                                    // 1. FREQ (Blue)
                                    let mut freq = snap.radio.frequency_mhz;
                                    let freq_lbl = format!("{freq:.1}");
                                    if draw_ticked_encoder(
                                        ui,
                                        "FREQ",
                                        &freq_lbl,
                                        &mut freq,
                                        87.5..=108.0,
                                        90.9,
                                        ENCODER_BLUE,
                                        col_w,
                                        outer_r,
                                    ) && let Ok(r) =
                                        self.engine.tune_frequency((freq * 10.0).round() / 10.0)
                                    {
                                        self.status_msg = format!(
                                            "TUNED {:.1} MHz · {}",
                                            r.frequency_mhz, r.station_name
                                        );
                                    }

                                    // 2. MOOD (Ochre — Dark Bunker <-> Bright Sunlit)
                                    let mut mood = snap.radio.mood_macro;
                                    let mood_lbl = if mood < 0.33 {
                                        format!("DARK {:.0}%", mood * 100.0)
                                    } else if mood > 0.68 {
                                        format!("BRIGHT {:.0}%", mood * 100.0)
                                    } else {
                                        format!("WARM {:.0}%", mood * 100.0)
                                    };
                                    if draw_ticked_encoder(
                                        ui,
                                        "MOOD",
                                        &mood_lbl,
                                        &mut mood,
                                        0.0..=1.0,
                                        0.68,
                                        OCHRE_GOLD,
                                        col_w,
                                        outer_r,
                                    ) {
                                        let _ = self.engine.set_mood_macro(mood);
                                    }

                                    // 3. LAYERS (Warm Grey — continuous solo bed <-> full ensemble)
                                    let mut layers = snap.radio.overlay_density;
                                    let layers_lbl = format!(
                                        "{}/{} ({:.0}%)",
                                        snap.radio.active_overlay_count,
                                        snap.tracks.len(),
                                        layers * 100.0
                                    );
                                    if draw_ticked_encoder(
                                        ui,
                                        "LAYERS",
                                        &layers_lbl,
                                        &mut layers,
                                        0.0..=1.0,
                                        0.65,
                                        ENCODER_GREY,
                                        col_w,
                                        outer_r,
                                    ) {
                                        let _ = self.engine.set_overlay_density(layers);
                                    }

                                    // 4. SPACE (TE Orange — Dry Groove <-> Vast Shimmer Cathedral)
                                    let mut space = snap.radio.space_macro;
                                    let space_lbl = if space < 0.30 {
                                        format!("DRY {:.0}%", space * 100.0)
                                    } else if space > 0.70 {
                                        format!("VAST {:.0}%", space * 100.0)
                                    } else {
                                        format!("SPACE {:.0}%", space * 100.0)
                                    };
                                    if draw_ticked_encoder(
                                        ui,
                                        "SPACE",
                                        &space_lbl,
                                        &mut space,
                                        0.0..=1.0,
                                        0.48,
                                        TE_ORANGE,
                                        col_w,
                                        outer_r,
                                    ) {
                                        let _ = self.engine.set_space_macro(space);
                                    }
                                });

                                ui.separator();

                                // Row 2: Live Atmosphere Overlay Sliders (RAIN / VINYL / NIGHT / TAPE)
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 10.0;
                                    let slider_w = ((enc_inner_w - 190.0) / 4.0).clamp(52.0, 120.0);

                                    ui.label(
                                        RichText::new("RAIN")
                                            .monospace()
                                            .size(9.5)
                                            .color(OP1_BLUE),
                                    );
                                    let mut rain = snap.radio.ambience;
                                    if ui
                                        .add_sized(
                                            [slider_w, 16.0],
                                            egui::Slider::new(&mut rain, 0.0..=1.0)
                                                .show_value(false),
                                        )
                                        .on_hover_text("Rain & wind atmosphere overlay")
                                        .changed()
                                    {
                                        let _ = self.engine.set_overlays(Some(rain), None, None);
                                    }

                                    ui.label(
                                        RichText::new("VINYL")
                                            .monospace()
                                            .size(9.5)
                                            .color(OCHRE_GOLD),
                                    );
                                    let mut vinyl = snap.radio.vinyl_overlay;
                                    if ui
                                        .add_sized(
                                            [slider_w, 16.0],
                                            egui::Slider::new(&mut vinyl, 0.0..=1.0)
                                                .show_value(false),
                                        )
                                        .on_hover_text("Warm vinyl crackle overlay")
                                        .changed()
                                    {
                                        let _ = self.engine.set_overlays(None, Some(vinyl), None);
                                    }

                                    ui.label(
                                        RichText::new("NIGHT")
                                            .monospace()
                                            .size(9.5)
                                            .color(ENCODER_GREY),
                                    );
                                    let mut night = snap.radio.night_overlay;
                                    if ui
                                        .add_sized(
                                            [slider_w, 16.0],
                                            egui::Slider::new(&mut night, 0.0..=1.0)
                                                .show_value(false),
                                        )
                                        .on_hover_text("Bunker night resonance hum")
                                        .changed()
                                    {
                                        let _ = self.engine.set_overlays(None, None, Some(night));
                                    }

                                    ui.label(
                                        RichText::new("TAPE")
                                            .monospace()
                                            .size(9.5)
                                            .color(TE_ORANGE),
                                    );
                                    let mut tape = snap.radio.tape_wear;
                                    if ui
                                        .add_sized(
                                            [slider_w, 16.0],
                                            egui::Slider::new(&mut tape, 0.0..=1.0)
                                                .show_value(false),
                                        )
                                        .on_hover_text("Analog cassette wow & flutter")
                                        .changed()
                                    {
                                        let _ = self.engine.set_endless_params(
                                            None,
                                            None,
                                            None,
                                            None,
                                            Some(tape),
                                        );
                                    }
                                });

                                // Row 3: Modal Scale Switcher (changes harmonic mood instantly!)
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new("SCALE:")
                                            .monospace()
                                            .size(9.5)
                                            .color(TEXT_MUTED),
                                    );
                                    let cur_key_lower = snap.radio.current_key.to_lowercase();
                                    for (mode_key, lbl) in [
                                        ("minor", "MINOR"),
                                        ("dorian", "DORIAN"),
                                        ("lydian", "LYDIAN"),
                                        ("phrygian", "PHRYGIAN"),
                                        ("minor pentatonic", "PENTA"),
                                        ("major", "MAJOR"),
                                    ] {
                                        let active = cur_key_lower.contains(mode_key)
                                            && !(mode_key == "minor"
                                                && cur_key_lower.contains("penta"));
                                        let btn = egui::Button::new(
                                            RichText::new(lbl).monospace().size(9.0).color(
                                                if active { Color32::BLACK } else { TEXT_LIGHT },
                                            ),
                                        )
                                        .fill(if active { PHOSPHOR_GREEN } else { PANEL_DARK })
                                        .corner_radius(CornerRadius::same(4));
                                        if ui.add(btn).clicked()
                                            && let Ok(r) = self.engine.set_key_mode(mode_key)
                                        {
                                            self.status_msg = format!("MODE → {}", r.current_key);
                                        }
                                    }
                                });

                                // Row 4: Instant Acoustic Lead / Texture Hot-Swap
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new("SOUND:")
                                            .monospace()
                                            .size(9.5)
                                            .color(TEXT_MUTED),
                                    );
                                    for (inst_id, lbl) in [
                                        ("kenya-kalimba", "Kalimba"),
                                        ("marimba", "Marimba"),
                                        ("baroque-flute", "Flute"),
                                        ("concert-harp", "Harp"),
                                        ("upright-piano", "Piano"),
                                        ("fm-rhodes", "Rhodes"),
                                        ("tenor-sax", "Sax"),
                                        ("hand-chimes", "Chimes"),
                                        ("acoustic_pluck", "Karplus"),
                                    ] {
                                        let btn = egui::Button::new(
                                            RichText::new(lbl)
                                                .monospace()
                                                .size(9.0)
                                                .color(TEXT_LIGHT),
                                        )
                                        .fill(PANEL_DARK)
                                        .corner_radius(CornerRadius::same(4));
                                        if ui
                                            .add(btn)
                                            .on_hover_text(
                                                "Hot-swap live melodic stem to this studio acoustic sound",
                                            )
                                            .clicked()
                                            && let Ok((tid, _)) =
                                                self.engine.swap_track_instrument("arp", inst_id)
                                        {
                                            self.status_msg = format!("SWAPPED {tid} → {lbl}");
                                        }
                                    }
                                });
                            });
                        });
                },
            );
        });

        ui.add_space(14.0);

        // --- AI DJ TRANSMISSION TICKER BAR (matches ui-radio-faceplate.svg lines 151-155) ---
        egui::Frame::new()
            .fill(Color32::from_rgb(0x0B, 0x0C, 0x0A))
            .stroke(Stroke::new(1.5_f32, OCHRE_GOLD))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_width((total_w - 28.0).max(300.0));
                ui.horizontal(|ui| {
                    egui::Frame::new()
                        .fill(OCHRE_GOLD)
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(14, 8))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("DJ LOG ▸")
                                    .monospace()
                                    .strong()
                                    .size(12.0)
                                    .color(Color32::from_rgb(0x11, 0x12, 0x10)),
                            );
                        });

                    ui.add_space(10.0);

                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(format!("\"{}\"", snap.radio.dj_log))
                                .monospace()
                                .strong()
                                .size(13.0)
                                .color(AMBER_OLED),
                        );
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("PROMPT:")
                                    .monospace()
                                    .size(10.5)
                                    .color(TEXT_MUTED),
                            );
                            let resp = ui.add(
                                egui::TextEdit::singleline(&mut self.dj_prompt)
                                    .desired_width((ui.available_width() - 120.0).max(240.0))
                                    .font(egui::FontId::monospace(11.0)),
                            );
                            let enter =
                                resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            if (ui
                                .add_enabled(
                                    !self.dj_busy,
                                    egui::Button::new(
                                        RichText::new("SEND")
                                            .monospace()
                                            .strong()
                                            .size(10.5)
                                            .color(Color32::BLACK),
                                    )
                                    .fill(OCHRE_GOLD),
                                )
                                .clicked()
                                || enter)
                                && !self.dj_busy
                            {
                                self.trigger_dj_request(None, true);
                            }
                        });
                    });
                });
            });

        ui.add_space(6.0);

        // --- CURATED VIDEO DEMO PRESETS (exact Qwen SLM DjDirective JSONs from assets/demo-presets/) ---
        egui::Frame::new()
            .fill(Color32::from_rgb(0x14, 0x16, 0x12))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x36, 0x3A, 0x30)))
            .corner_radius(CornerRadius::same(7))
            .inner_margin(egui::Margin::symmetric(8, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    ui.label(
                        RichText::new("DEMO\nPRESETS")
                            .monospace()
                            .strong()
                            .size(8.5)
                            .color(OCHRE_GOLD),
                    );
                    let n = DEMO_PRESETS.len() as f32;
                    let avail = (ui.available_width() - 4.0).max(320.0);
                    let btn_w = ((avail - (n - 1.0) * 5.0) / n).max(58.0);
                    let btn_h = 22.0_f32;
                    for (idx, preset) in DEMO_PRESETS.iter().enumerate() {
                        let active = self.active_demo_preset == Some(idx);
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(btn_w, btn_h), egui::Sense::click());
                        let p = ui.painter();
                        let bg = if active {
                            TE_ORANGE
                        } else if resp.hovered() {
                            Color32::from_rgb(0x2B, 0x2F, 0x26)
                        } else {
                            Color32::from_rgb(0x1D, 0x20, 0x1A)
                        };
                        let stroke = if active {
                            AMBER_OLED
                        } else {
                            Color32::from_rgb(0x44, 0x48, 0x3D)
                        };
                        p.rect_filled(rect, CornerRadius::same(5), bg);
                        p.rect_stroke(
                            rect,
                            CornerRadius::same(5),
                            Stroke::new(1.2_f32, stroke),
                            egui::StrokeKind::Inside,
                        );
                        p.text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            preset.label,
                            egui::FontId::monospace(9.5),
                            if active { BONE_WHITE } else { TEXT_LIGHT },
                        );
                        if resp
                            .on_hover_text(format!(
                                "{}\nJSON: assets/demo-presets/{}",
                                preset.prompt, preset.file
                            ))
                            .clicked()
                        {
                            self.apply_demo_preset(idx);
                        }
                    }
                });
            });

        ui.add_space(6.0);

        // --- BOTTOM TACTILE 28-GENRE MATRIX & TRANSPORT DECK (frequency-free v2) ---
        ui.horizontal(|ui| {
            let gap = 6.0;
            ui.spacing_mut().item_spacing.x = gap;

            let t_btn_w = ((total_w * 0.25 - 2.0 * gap) / 3.0).clamp(86.0, 140.0);
            let grid_w = (total_w - 3.0 * t_btn_w - 4.0 * gap).max(320.0);
            let cols = 7usize;
            let pill_w = ((grid_w - (cols as f32 - 1.0) * 4.0) / cols as f32).max(52.0);
            let pill_h = 19.5_f32;

            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                for row in LiveGenre::ALL.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for &genre in row {
                            let active = snap.radio.current_genre == genre;
                            let label = match genre {
                                LiveGenre::Ambient => "AMBIENT",
                                LiveGenre::DarkAmbient => "DARK AMB",
                                LiveGenre::Drone => "DRONE",
                                LiveGenre::Classical => "CLASSICAL",
                                LiveGenre::NeoClassical => "NEO-CL",
                                LiveGenre::LofiHiphop => "LO-FI",
                                LiveGenre::Jazz => "JAZZ",
                                LiveGenre::BossaNova => "BOSSA",
                                LiveGenre::SoulFunk => "SOUL FUNK",
                                LiveGenre::ReggaeDub => "REGGAE",
                                LiveGenre::Downtempo => "DOWNTMP",
                                LiveGenre::Afrobeat => "AFROBEAT",
                                LiveGenre::BerlinTechno => "TECHNO",
                                LiveGenre::MinimalTechno => "MINIMAL",
                                LiveGenre::DubTechno => "DUB TECH",
                                LiveGenre::AcidHouse => "ACID 303",
                                LiveGenre::House => "HOUSE",
                                LiveGenre::DeepHouse => "DEEP HS",
                                LiveGenre::MelodicTechno => "MELODIC",
                                LiveGenre::Synthwave => "SYNTHWV",
                                LiveGenre::Vaporwave => "VAPORWV",
                                LiveGenre::Shoegaze => "SHOEGAZE",
                                LiveGenre::PostRock => "POST-RCK",
                                LiveGenre::Rock => "ROCK",
                                LiveGenre::Trap => "TRAP",
                                LiveGenre::Dubstep => "DUBSTEP",
                                LiveGenre::DrumAndBass => "D&B",
                                LiveGenre::LiquidDnb => "LIQ D&B",
                            };
                            let (rect, resp) = ui.allocate_exact_size(
                                Vec2::new(pill_w, pill_h),
                                egui::Sense::click(),
                            );
                            let p = ui.painter();
                            let bg = if active {
                                OCHRE_GOLD
                            } else if resp.hovered() {
                                Color32::from_rgb(0x28, 0x2B, 0x24)
                            } else {
                                Color32::from_rgb(0x1E, 0x20, 0x1B)
                            };
                            let stroke = if active {
                                AMBER_OLED
                            } else {
                                Color32::from_rgb(0x36, 0x39, 0x31)
                            };
                            p.rect_filled(rect, CornerRadius::same(5), bg);
                            p.rect_stroke(
                                rect,
                                CornerRadius::same(5),
                                Stroke::new(1.2_f32, stroke),
                                egui::StrokeKind::Inside,
                            );
                            p.text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                label,
                                egui::FontId::monospace(9.5),
                                if active { Color32::BLACK } else { TEXT_LIGHT },
                            );
                            if resp.clicked() {
                                let mhz = frequency_for_genre(genre);
                                let (energy, rain, vinyl, tape, cutoff, rev) = match genre {
                                    LiveGenre::Ambient
                                    | LiveGenre::DarkAmbient
                                    | LiveGenre::Drone => (0.32, 0.36, 0.18, 0.24, 4_200.0, 0.62),
                                    LiveGenre::Classical | LiveGenre::NeoClassical => {
                                        (0.42, 0.20, 0.16, 0.16, 6_400.0, 0.50)
                                    }
                                    LiveGenre::LofiHiphop
                                    | LiveGenre::Downtempo
                                    | LiveGenre::Vaporwave => {
                                        (0.48, 0.28, 0.24, 0.34, 5_400.0, 0.44)
                                    }
                                    LiveGenre::Jazz
                                    | LiveGenre::BossaNova
                                    | LiveGenre::SoulFunk
                                    | LiveGenre::Afrobeat => {
                                        (0.58, 0.14, 0.18, 0.14, 7_600.0, 0.34)
                                    }
                                    LiveGenre::ReggaeDub
                                    | LiveGenre::DubTechno
                                    | LiveGenre::Shoegaze
                                    | LiveGenre::PostRock => {
                                        (0.58, 0.20, 0.14, 0.20, 5_800.0, 0.52)
                                    }
                                    _ => (0.74, 0.08, 0.06, 0.10, 8_400.0, 0.28),
                                };
                                self.tune_station_preset(
                                    mhz, energy, rain, vinyl, tape, cutoff, rev,
                                );
                            }
                        }
                    });
                }
            });

            // Right 3 big tactile transport buttons: PLAY/STOP, AUTO-DJ SHIFT, MUTATE
            let play_fill = if snap.transport.playing {
                PHOSPHOR_GREEN
            } else {
                Color32::from_rgb(0x26, 0x29, 0x22)
            };
            let play_btn = egui::Button::new(
                RichText::new(if snap.transport.playing {
                    "■ STOP"
                } else {
                    "▶ PLAY"
                })
                .monospace()
                .strong()
                .size(13.5)
                .color(if snap.transport.playing {
                    Color32::BLACK
                } else {
                    PHOSPHOR_GREEN
                }),
            )
            .fill(play_fill)
            .stroke(Stroke::new(1.5_f32, PHOSPHOR_GREEN))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(t_btn_w, btn_h));
            if ui.add(play_btn).clicked() {
                let _ = self.engine.set_playing(!snap.transport.playing);
            }

            let shift_btn = egui::Button::new(
                RichText::new("AUTO-DJ\nSHIFT")
                    .monospace()
                    .strong()
                    .size(11.5)
                    .color(BONE_WHITE),
            )
            .fill(TE_ORANGE)
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(t_btn_w, btn_h));
            if ui.add_enabled(!self.dj_busy, shift_btn).clicked() {
                self.trigger_dj_request(
                    Some(
                        "Autonomous radio shift: evolve station, mood, or filter smoothly."
                            .to_string(),
                    ),
                    true,
                );
            }

            let mut_btn = egui::Button::new(
                RichText::new("MUTATE")
                    .monospace()
                    .strong()
                    .size(12.5)
                    .color(OCHRE_GOLD),
            )
            .fill(Color32::from_rgb(0x26, 0x29, 0x22))
            .stroke(Stroke::new(1.6_f32, OCHRE_GOLD))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(t_btn_w, btn_h));
            if ui.add(mut_btn).clicked()
                && let Ok(r) = self.engine.mutate_now()
            {
                self.status_msg = format!(
                    "MUTATED HARMONY & MOTIFS · BAR #{} ({})",
                    r.bar_counter, r.section_name
                );
            }
        });
    }

    /// View 2: Faithful 3-column implementation of `assets/ui-dj-console.svg`.
    fn render_dj_console_view(&mut self, ui: &mut egui::Ui, snap: &SessionSnapshot) {
        let total_w = ui.available_width();
        let col_gap = 12.0;
        let col_w = ((total_w - 2.0 * col_gap) / 3.0).max(280.0);
        let col_h = (ui.available_height() - 6.0).max(480.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = col_gap;
            // --- COLUMN 1: UNIT-07 // AUTO-DJ LOG ---
            ui.allocate_ui_with_layout(
                Vec2::new(col_w, col_h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x0A, 0x0B, 0x09))
                        .stroke(Stroke::new(1.6_f32, Color32::from_rgb(0x33, 0x36, 0x2E)))
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(12.0)
                        .show(ui, |ui| {
                            ui.set_width((col_w - 26.0).max(220.0));
                            ui.set_height(col_h - 26.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("UNIT-07 // AUTO-DJ LOG")
                                        .monospace()
                                        .strong()
                                        .size(12.0)
                                        .color(OCHRE_GOLD),
                                );
                                ui.add_space(6.0);

                                let morph_txt = if snap.radio.morph_bars_remaining > 0 {
                                    format!(
                                        "ACTIVE TRANSITION: MORPHING {} BARS",
                                        snap.radio.morph_bars_remaining
                                    )
                                } else {
                                    format!(
                                        "ARC: {} · {} · {:.0} BPM",
                                        snap.radio.section_name,
                                        snap.radio.station_name,
                                        snap.transport.bpm
                                    )
                                };
                                ui.label(
                                    RichText::new(morph_txt)
                                        .monospace()
                                        .size(10.0)
                                        .color(TEXT_MUTED),
                                );
                                let (bar_r, _) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), 10.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().rect_filled(
                                    bar_r,
                                    CornerRadius::same(5),
                                    Color32::from_rgb(0x1A, 0x1C, 0x18),
                                );
                                let fill_frac = if snap.radio.morph_bars_remaining > 0 {
                                    1.0 - (f32::from(snap.radio.morph_bars_remaining) / 8.0)
                                        .clamp(0.1, 0.9)
                                } else {
                                    snap.radio.signal_strength.clamp(0.0, 1.0)
                                };
                                ui.painter().rect_filled(
                                    Rect::from_min_size(
                                        bar_r.min,
                                        Vec2::new(bar_r.width() * fill_frac, bar_r.height()),
                                    ),
                                    CornerRadius::same(5),
                                    AMBER_OLED,
                                );
                                ui.add_space(3.0);
                                ui.label(
                                    RichText::new(&self.last_transition_label)
                                        .monospace()
                                        .strong()
                                        .size(9.5)
                                        .color(OP1_BLUE),
                                );

                                ui.add_space(8.0);

                                // Scrollable Broadcast Log Feed
                                egui::ScrollArea::vertical()
                                    .max_height((col_h - 262.0).max(150.0))
                                    .show(ui, |ui| {
                                        for (idx, entry) in self.dj_history.iter().enumerate() {
                                            let stroke_col = if idx == 0 {
                                                OCHRE_GOLD
                                            } else {
                                                Color32::from_rgb(0x28, 0x2B, 0x24)
                                            };
                                            egui::Frame::new()
                                                .fill(Color32::from_rgb(0x12, 0x14, 0x11))
                                                .stroke(Stroke::new(1.0_f32, stroke_col))
                                                .corner_radius(CornerRadius::same(8))
                                                .inner_margin(8.0)
                                                .show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    let header_line = if entry.latency_ms > 0 {
                                                        format!(
                                                            "[BAR {:04} · {}ms · {}]",
                                                            entry.bar,
                                                            entry.latency_ms,
                                                            entry.source
                                                        )
                                                    } else {
                                                        format!(
                                                            "[BAR {:04} · {}]",
                                                            entry.bar, entry.source
                                                        )
                                                    };
                                                    ui.label(
                                                        RichText::new(header_line)
                                                            .monospace()
                                                            .size(9.5)
                                                            .color(if idx == 0 {
                                                                AMBER_OLED
                                                            } else {
                                                                TEXT_MUTED
                                                            }),
                                                    );
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "\"{}\"",
                                                            entry.text
                                                        ))
                                                        .monospace()
                                                        .size(11.0)
                                                        .color(if idx == 0 {
                                                            TEXT_LIGHT
                                                        } else {
                                                            TEXT_MUTED
                                                        }),
                                                    );
                                                });
                                            ui.add_space(6.0);
                                        }
                                    });

                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("DIRECT THE RADIO DJ:")
                                            .monospace()
                                            .strong()
                                            .size(10.0)
                                            .color(TEXT_MUTED),
                                    );
                                    egui::ComboBox::from_id_salt("console_backend_combo")
                                        .selected_text(match self.ai_backend {
                                            Backend::Offline => "Distil SLM",
                                            Backend::Gemini => "Gemini",
                                        })
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(
                                                &mut self.ai_backend,
                                                Backend::Offline,
                                                "Offline Distil SLM",
                                            );
                                            ui.selectable_value(
                                                &mut self.ai_backend,
                                                Backend::Gemini,
                                                "Gemini",
                                            );
                                        });
                                });

                                ui.add(
                                    egui::TextEdit::singleline(&mut self.dj_prompt)
                                        .desired_width(ui.available_width())
                                        .font(egui::FontId::monospace(11.5)),
                                );
                                ui.add_space(8.0);

                                ui.horizontal(|ui| {
                                    let half = (ui.available_width() - 8.0) * 0.5;
                                    let send_btn = egui::Button::new(
                                        RichText::new("SEND TO DJ")
                                            .monospace()
                                            .strong()
                                            .size(11.5)
                                            .color(BONE_WHITE),
                                    )
                                    .fill(TE_ORANGE)
                                    .corner_radius(CornerRadius::same(8))
                                    .min_size(Vec2::new(half, 38.0));
                                    if ui.add_enabled(!self.dj_busy, send_btn).clicked() {
                                        self.trigger_dj_request(None, true);
                                    }

                                    let auto_btn = egui::Button::new(
                                        RichText::new("AUTO-SHIFT")
                                            .monospace()
                                            .strong()
                                            .size(11.5)
                                            .color(OCHRE_GOLD),
                                    )
                                    .fill(Color32::from_rgb(0x1E, 0x20, 0x1B))
                                    .stroke(Stroke::new(1.4_f32, OCHRE_GOLD))
                                    .corner_radius(CornerRadius::same(8))
                                    .min_size(Vec2::new(half, 38.0));
                                    if ui.add_enabled(!self.dj_busy, auto_btn).clicked() {
                                        self.trigger_dj_request(
                                            Some(
                                                "Autonomous shift to a new atmospheric station."
                                                    .to_string(),
                                            ),
                                            true,
                                        );
                                    }
                                });
                            });
                        });
                },
            );

            // --- COLUMN 2: VERTICAL STEM MIXER & OP-1 3D WIREFRAME EQ ---
            ui.allocate_ui_with_layout(
                Vec2::new(col_w, col_h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::Frame::new()
                        .fill(CARD_DARK)
                        .stroke(Stroke::new(1.6_f32, Color32::from_rgb(0x33, 0x36, 0x2E)))
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(12.0)
                        .show(ui, |ui| {
                            ui.set_width((col_w - 26.0).max(220.0));
                            ui.set_height(col_h - 26.0);
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("STEM MIXER & MUTES")
                                            .monospace()
                                            .strong()
                                            .size(12.0)
                                            .color(TEXT_LIGHT),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui.small_button("+ Pad").clicked() {
                                                self.add_new_track(SynthPatch::TapePad, "tape-pad");
                                            }
                                            if ui.small_button("+ Pluck").clicked() {
                                                self.add_new_track(
                                                    SynthPatch::GlassPluck,
                                                    "glass-pluck",
                                                );
                                            }
                                        },
                                    );
                                });
                                ui.label(
                                    RichText::new("DRAG FADER · CLICK ON/M TO MUTE")
                                        .monospace()
                                        .size(9.5)
                                        .color(TEXT_MUTED),
                                );
                                ui.add_space(10.0);

                                // Vertical colored stem faders (matches ui-dj-console.svg lines 56-91)
                                let fader_colors = [
                                    TE_ORANGE,
                                    OCHRE_GOLD,
                                    OP1_BLUE,
                                    PHOSPHOR_GREEN,
                                    Color32::from_rgb(0xA7, 0x8B, 0xFA),
                                ];
                                ui.horizontal(|ui| {
                                    for (idx, track) in snap.tracks.iter().take(5).enumerate() {
                                        let col = fader_colors[idx % fader_colors.len()];
                                        let mut vol = track.volume;
                                        let (changed, mute_toggled) = draw_vertical_stem_fader(
                                            ui,
                                            &track.id,
                                            &track.name,
                                            &mut vol,
                                            track.mute,
                                            col,
                                        );
                                        if changed {
                                            let _ = self.engine.update_track(
                                                &track.id,
                                                Some(vol),
                                                None,
                                                None,
                                                None,
                                                None,
                                                None,
                                                None,
                                                None,
                                                None,
                                            );
                                        }
                                        if mute_toggled {
                                            let _ = self.engine.update_track(
                                                &track.id,
                                                None,
                                                None,
                                                Some(!track.mute),
                                                None,
                                                None,
                                                None,
                                                None,
                                                None,
                                                None,
                                            );
                                        }
                                        ui.add_space(6.0);
                                    }
                                    // Dedicated RAIN, VINYL & NIGHT overlay faders
                                    let mut amb = snap.radio.ambience;
                                    let amb_muted = amb < 0.01;
                                    let (amb_changed, amb_toggle) = draw_vertical_stem_fader(
                                        ui, "rain_amb", "RAIN", &mut amb, amb_muted, OP1_BLUE,
                                    );
                                    if amb_changed {
                                        let _ = self.engine.set_overlays(Some(amb), None, None);
                                    }
                                    if amb_toggle {
                                        let _ = self.engine.set_overlays(
                                            Some(if amb < 0.01 { 0.38 } else { 0.0 }),
                                            None,
                                            None,
                                        );
                                    }
                                    ui.add_space(4.0);

                                    let mut vin = snap.radio.vinyl_overlay;
                                    let vin_muted = vin < 0.01;
                                    let (vin_changed, vin_toggle) = draw_vertical_stem_fader(
                                        ui,
                                        "vinyl_amb",
                                        "VINYL",
                                        &mut vin,
                                        vin_muted,
                                        OCHRE_GOLD,
                                    );
                                    if vin_changed {
                                        let _ = self.engine.set_overlays(None, Some(vin), None);
                                    }
                                    if vin_toggle {
                                        let _ = self.engine.set_overlays(
                                            None,
                                            Some(if vin < 0.01 { 0.30 } else { 0.0 }),
                                            None,
                                        );
                                    }
                                    ui.add_space(4.0);

                                    let mut ngt = snap.radio.night_overlay;
                                    let ngt_muted = ngt < 0.01;
                                    let (ngt_changed, ngt_toggle) = draw_vertical_stem_fader(
                                        ui,
                                        "night_amb",
                                        "NIGHT",
                                        &mut ngt,
                                        ngt_muted,
                                        ENCODER_GREY,
                                    );
                                    if ngt_changed {
                                        let _ = self.engine.set_overlays(None, None, Some(ngt));
                                    }
                                    if ngt_toggle {
                                        let _ = self.engine.set_overlays(
                                            None,
                                            None,
                                            Some(if ngt < 0.01 { 0.22 } else { 0.0 }),
                                        );
                                    }
                                });

                                ui.add_space(12.0);

                                // Interactive OP-1 Wireframe 3D Geometric EQ Box (drag LOW / MID / HIGH up/down!)
                                let eq_h = (ui.available_height() - 4.0).max(120.0);
                                let (low_ch, mid_ch, high_ch) = draw_op1_wireframe_eq_box(
                                    ui,
                                    snap,
                                    &mut self.eq_low,
                                    &mut self.eq_mid,
                                    &mut self.eq_high,
                                    Vec2::new(ui.available_width(), eq_h),
                                );
                                if low_ch {
                                    // LOW cylinder steers analog sub warmth (master drive) + bass stem level
                                    let _ = self.engine.set_master_fx(
                                        None,
                                        Some((self.eq_low * 0.45).clamp(0.0, 0.55)),
                                        None,
                                        None,
                                        None,
                                        None,
                                        None,
                                        None,
                                        None,
                                        None,
                                    );
                                    if let Some(bass) = snap.tracks.iter().find(|t| {
                                        t.id.contains("bass")
                                            || t.name.to_lowercase().contains("bass")
                                    }) {
                                        let _ = self.engine.update_track(
                                            &bass.id,
                                            Some((0.25 + self.eq_low * 0.90).clamp(0.1, 1.2)),
                                            None,
                                            None,
                                            None,
                                            None,
                                            None,
                                            None,
                                            None,
                                            None,
                                        );
                                    }
                                }
                                if mid_ch {
                                    // MID prism steers SVF resonance focus + tape warmth
                                    let _ = self.engine.set_master_fx(
                                        None,
                                        None,
                                        None,
                                        None,
                                        Some((0.05 + self.eq_mid * 0.50).clamp(0.05, 0.65)),
                                        None,
                                        None,
                                        None,
                                        None,
                                        None,
                                    );
                                    let _ = self.engine.set_endless_params(
                                        None,
                                        None,
                                        None,
                                        None,
                                        Some((0.04 + self.eq_mid * 0.36).clamp(0.0, 0.45)),
                                    );
                                }
                                if high_ch {
                                    // HIGH pyramid steers air/brightness (MOOD macro & master ZDF cutoff)
                                    let _ = self.engine.set_mood_macro(self.eq_high);
                                }
                            });
                        });
                },
            );

            // --- COLUMN 3: ENERGY/CHAOS PHOSPHOR RADAR + 6 RADIO DSP ENCODERS ---
            ui.allocate_ui_with_layout(
                Vec2::new(col_w, col_h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::Frame::new()
                        .fill(CARD_DARK)
                        .stroke(Stroke::new(1.6_f32, Color32::from_rgb(0x33, 0x36, 0x2E)))
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(12.0)
                        .show(ui, |ui| {
                            ui.set_width((col_w - 26.0).max(220.0));
                            ui.set_height(col_h - 26.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("RADIO DSP & EVOLUTION")
                                        .monospace()
                                        .strong()
                                        .size(12.0)
                                        .color(TEXT_LIGHT),
                                );
                                ui.add_space(8.0);

                                // Interactive Circular Phosphor Radar OLED (drag dot to steer Energy & Chaos!)
                                let mut energy = snap.radio.energy;
                                let mut chaos = snap.radio.mutation_rate;
                                if draw_energy_chaos_radar(
                                    ui,
                                    &mut energy,
                                    &mut chaos,
                                    self.radar_angle,
                                    snap.radio.bar_counter,
                                    Vec2::new(ui.available_width(), 205.0),
                                ) {
                                    let _ = self.engine.set_endless_params(
                                        None,
                                        Some(energy),
                                        Some(chaos),
                                        None,
                                        None,
                                    );
                                }

                                ui.add_space(12.0);

                                // 6 Radial-Tick Radio DSP Encoders (2 rows x 3, matches ui-dj-console.svg!)
                                let dial_w = (ui.available_width() / 3.0).max(86.0);
                                ui.horizontal(|ui| {
                                    let mut tape = snap.radio.tape_wear;
                                    if draw_ticked_encoder(
                                        ui,
                                        "TAPE WEAR",
                                        &format!("{:.0}%", tape * 100.0),
                                        &mut tape,
                                        0.0..=1.0,
                                        0.12,
                                        OCHRE_GOLD,
                                        dial_w,
                                        24.0,
                                    ) {
                                        let _ = self.engine.set_endless_params(
                                            None,
                                            None,
                                            None,
                                            None,
                                            Some(tape),
                                        );
                                    }

                                    let mut st = snap.radio.radio_static;
                                    if draw_ticked_encoder(
                                        ui,
                                        "STATIC",
                                        &format!("{:.0}%", st * 100.0),
                                        &mut st,
                                        0.0..=1.0,
                                        0.0,
                                        TE_ORANGE,
                                        dial_w,
                                        24.0,
                                    ) {
                                        let _ = self.engine.set_endless_params(
                                            None,
                                            None,
                                            None,
                                            Some(st),
                                            None,
                                        );
                                    }

                                    let mut dly = snap.master_fx.delay_mix;
                                    if draw_ticked_encoder(
                                        ui,
                                        "DUB DELAY",
                                        &format!("{:.0}%", dly * 100.0),
                                        &mut dly,
                                        0.0..=1.0,
                                        0.26,
                                        OP1_BLUE,
                                        dial_w,
                                        24.0,
                                    ) {
                                        let _ = self.engine.set_master_fx(
                                            None,
                                            None,
                                            None,
                                            None,
                                            None,
                                            Some(dly),
                                            None,
                                            None,
                                            None,
                                            None,
                                        );
                                    }
                                });

                                ui.add_space(6.0);

                                ui.horizontal(|ui| {
                                    let mut rev = snap.master_fx.reverb_mix;
                                    if draw_ticked_encoder(
                                        ui,
                                        "REVERB",
                                        &format!("{:.0}%", rev * 100.0),
                                        &mut rev,
                                        0.0..=1.0,
                                        0.32,
                                        PHOSPHOR_GREEN,
                                        dial_w,
                                        24.0,
                                    ) {
                                        let _ = self.engine.set_master_fx(
                                            None,
                                            None,
                                            None,
                                            None,
                                            None,
                                            None,
                                            None,
                                            None,
                                            Some(rev),
                                            None,
                                        );
                                    }

                                    let mut res = snap.master_fx.filter_resonance;
                                    if draw_ticked_encoder(
                                        ui,
                                        "RESONANCE",
                                        &format!("{:.2}", res),
                                        &mut res,
                                        0.0..=0.85,
                                        0.10,
                                        AMBER_OLED,
                                        dial_w,
                                        24.0,
                                    ) {
                                        let _ = self.engine.set_master_fx(
                                            None,
                                            None,
                                            None,
                                            None,
                                            Some(res),
                                            None,
                                            None,
                                            None,
                                            None,
                                            None,
                                        );
                                    }

                                    let mut drv = snap.master_fx.drive;
                                    if draw_ticked_encoder(
                                        ui,
                                        "DRIVE",
                                        &format!("{:.0}%", drv * 100.0),
                                        &mut drv,
                                        0.0..=1.0,
                                        0.02,
                                        Color32::from_rgb(0xC6, 0xC8, 0xBC),
                                        dial_w,
                                        24.0,
                                    ) {
                                        let _ = self.engine.set_master_fx(
                                            None,
                                            Some(drv),
                                            None,
                                            None,
                                            None,
                                            None,
                                            None,
                                            None,
                                            None,
                                            None,
                                        );
                                    }
                                });
                            });
                        });
                },
            );
        });
    }

    /// View 3: Clean 16-step live grid, stem patch picker, and playable jam pads.
    fn render_jam_steps_view(&mut self, ui: &mut egui::Ui, snap: &SessionSnapshot) {
        let Some(track_id) = self.selected_track_id.clone() else {
            ui.label("No active tracks.");
            return;
        };

        let active_track: Option<&TrackSummary> = snap.tracks.iter().find(|t| t.id == track_id);
        let is_drums = active_track
            .map(|t| matches!(t.patch, SynthPatch::Drums))
            .unwrap_or(false);

        // Track selector & patch switcher
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("ACTIVE STEM:")
                    .monospace()
                    .strong()
                    .color(OCHRE_GOLD),
            );
            for t in &snap.tracks {
                let sel = t.id == track_id;
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(&t.name).monospace().strong().color(if sel {
                                Color32::BLACK
                            } else {
                                TEXT_LIGHT
                            }),
                        )
                        .fill(if sel { OCHRE_GOLD } else { CARD_DARK }),
                    )
                    .clicked()
                {
                    self.selected_track_id = Some(t.id.clone());
                }
            }

            if let Some(track) = active_track {
                ui.separator();
                let sample_names: Vec<String> =
                    snap.samples.iter().map(|s| s.name.clone()).collect();
                egui::ComboBox::from_id_salt(format!("jam_patch_{}", track.id))
                    .width(210.0)
                    .selected_text(patch_display_name(&track.patch))
                    .show_ui(ui, |ui| {
                        for (label, patch) in all_synth_patch_choices() {
                            if ui.selectable_label(track.patch == patch, label).clicked() {
                                let _ = self.engine.update_track(
                                    &track.id,
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                    Some(patch),
                                    None,
                                );
                            }
                        }
                        ui.separator();
                        for sname in &sample_names {
                            let patch = SynthPatch::Sampler {
                                sample_name: sname.clone(),
                                pitched: true,
                                root_pitch: 60,
                            };
                            if ui
                                .selectable_label(track.patch == patch, format!("Sample: {sname}"))
                                .clicked()
                            {
                                let _ = self.engine.update_track(
                                    &track.id,
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                    Some(patch),
                                    None,
                                );
                            }
                        }
                    });
            }
        });

        ui.add_space(10.0);

        // Live Jam Pads
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("LIVE JAM PADS:")
                    .monospace()
                    .strong()
                    .color(TEXT_MUTED),
            );
            let jam_notes: &[(&str, u8)] = if is_drums {
                &[
                    ("Kick", 36),
                    ("Rim", 37),
                    ("Snare", 38),
                    ("Snap/Clap", 39),
                    ("CHat", 42),
                    ("Shaker", 44),
                    ("OHat", 46),
                    ("Conga", 45),
                ]
            } else {
                &[
                    ("C4", 60),
                    ("D4", 62),
                    ("Eb4", 63),
                    ("F4", 65),
                    ("G4", 67),
                    ("Ab4", 68),
                    ("Bb4", 70),
                    ("C5", 72),
                ]
            };
            for &(label, pitch) in jam_notes {
                if ui
                    .add(
                        egui::Button::new(RichText::new(label).monospace().strong())
                            .fill(CARD_DARK)
                            .stroke(Stroke::new(1.0_f32, CHASSIS_BORDER))
                            .min_size(Vec2::new(72.0, 34.0)),
                    )
                    .clicked()
                {
                    let _ = self.engine.trigger_note(&track_id, pitch, 108, 420);
                }
            }
        });

        ui.add_space(12.0);

        // Bar selector + 16-step live grid
        ui.horizontal(|ui| {
            ui.label(RichText::new("BAR:").monospace().color(TEXT_MUTED));
            for b in 0..snap.transport.bars.min(4) {
                if ui
                    .selectable_label(self.selected_bar == b, format!("{}", b + 1))
                    .clicked()
                {
                    self.selected_bar = b;
                }
            }
        });

        ui.add_space(6.0);

        let rows: Vec<(&str, u8)> = if is_drums {
            vec![
                ("Shaker 44", 44),
                ("OHat 46", 46),
                ("CHat 42", 42),
                ("Clap 39", 39),
                ("Snare 38", 38),
                ("Kick 36", 36),
            ]
        } else {
            vec![
                ("C5 / 72", 72),
                ("Ab4 / 68", 68),
                ("G4 / 67", 67),
                ("F4 / 65", 65),
                ("C4 / 60", 60),
                ("F2 / 41", 41),
            ]
        };

        let bar_offset = u16::from(self.selected_bar) * 16;
        let cur_step = snap.transport.current_step;

        let clip_snapshot = if let Ok(guard) = self.engine.state.lock()
            && let Some(tidx) = guard.find_track_index(&track_id)
        {
            let active_id = guard.tracks[tidx]
                .active_clip
                .clone()
                .unwrap_or_else(|| "main".to_string());
            guard.tracks[tidx].clips.get(&active_id).map(|clip| {
                let coords: Vec<(u16, u8)> = clip.notes.iter().map(|n| (n.step, n.pitch)).collect();
                (active_id, clip.total_steps().max(1), coords)
            })
        } else {
            None
        };

        let mut toggled: Option<(String, u16, u8, bool)> = None;
        if let Some((active_id, clip_len, note_coords)) = clip_snapshot {
            for (row_label, pitch) in rows {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [84.0, 28.0],
                        egui::Label::new(RichText::new(row_label).monospace().size(11.0)),
                    );
                    for s in 0..16u16 {
                        let abs_step = (bar_offset + s) % clip_len;
                        let has_note = note_coords
                            .iter()
                            .any(|&(st, p)| st == abs_step && p == pitch);
                        let is_playhead =
                            snap.transport.playing && (cur_step % clip_len) == abs_step;
                        let fill = if has_note && is_playhead {
                            BONE_WHITE
                        } else if has_note {
                            AMBER_OLED
                        } else if is_playhead {
                            TE_ORANGE
                        } else if s.is_multiple_of(4) {
                            Color32::from_rgb(0x2E, 0x31, 0x29)
                        } else {
                            Color32::from_rgb(0x1E, 0x20, 0x1B)
                        };
                        let cell = egui::Button::new("")
                            .fill(fill)
                            .min_size(Vec2::new(56.0, 26.0));
                        if ui.add(cell).clicked() {
                            toggled = Some((active_id.clone(), abs_step, pitch, has_note));
                        }
                    }
                });
            }
        }

        if let Some((active_id, abs_step, pitch, was_present)) = toggled
            && let Ok(mut guard) = self.engine.state.lock()
            && let Some(tidx) = guard.find_track_index(&track_id)
            && let Some(clip) = guard.tracks[tidx].clips.get_mut(&active_id)
        {
            if was_present {
                clip.notes
                    .retain(|n| !(n.step == abs_step && n.pitch == pitch));
            } else {
                clip.notes.push(NoteEvent {
                    step: abs_step,
                    pitch,
                    velocity: 108,
                    duration_steps: 2,
                });
            }
        }
    }
}

/// Paints continuous rounded WALL-E ochre corner armor wrapping the `r=18` chassis perimeter
/// plus recessed cardinal bezel hex bolts.
fn paint_ochre_corner_armor(p: &egui::Painter, r: Rect) {
    let radius = 18.0_f32;
    let arm = 34.0_f32;
    let thickness = 8.0_f32;
    let arc_steps = 10usize;
    let arc_r = (radius - thickness * 0.5).max(2.0);

    let corners = [
        (
            Pos2::new(r.left() + radius, r.top() + radius),
            PI,
            1.5 * PI,
            Pos2::new(r.left() + thickness * 0.5, r.top() + radius + arm),
            Pos2::new(r.left() + radius + arm, r.top() + thickness * 0.5),
        ),
        (
            Pos2::new(r.right() - radius, r.top() + radius),
            1.5 * PI,
            TAU,
            Pos2::new(r.right() - radius - arm, r.top() + thickness * 0.5),
            Pos2::new(r.right() - thickness * 0.5, r.top() + radius + arm),
        ),
        (
            Pos2::new(r.right() - radius, r.bottom() - radius),
            0.0,
            0.5 * PI,
            Pos2::new(r.right() - thickness * 0.5, r.bottom() - radius - arm),
            Pos2::new(r.right() - radius - arm, r.bottom() - thickness * 0.5),
        ),
        (
            Pos2::new(r.left() + radius, r.bottom() - radius),
            0.5 * PI,
            PI,
            Pos2::new(r.left() + radius + arm, r.bottom() - thickness * 0.5),
            Pos2::new(r.left() + thickness * 0.5, r.bottom() - radius - arm),
        ),
    ];

    for (center, a0, a1, p_start, p_end) in corners {
        let mut pts = Vec::with_capacity(arc_steps + 3);
        pts.push(p_start);
        for i in 0..=arc_steps {
            let t = i as f32 / arc_steps as f32;
            let a = a0 + t * (a1 - a0);
            pts.push(Pos2::new(
                center.x + a.cos() * arc_r,
                center.y + a.sin() * arc_r,
            ));
        }
        pts.push(p_end);
        p.add(egui::Shape::line(pts, Stroke::new(thickness, OCHRE_ARMOR)));
    }

    // Subtle recessed hex bolts at top/bottom midpoints
    for c in [
        Pos2::new(r.center().x, r.top() + 8.0),
        Pos2::new(r.center().x, r.bottom() - 8.0),
    ] {
        p.circle_filled(c, 3.2, Color32::from_rgb(0x11, 0x12, 0x10));
        p.circle_stroke(
            c,
            3.2,
            Stroke::new(0.9_f32, Color32::from_rgb(0x4E, 0x52, 0x48)),
        );
    }
}

/// Pure-black 4-section OP-1 OLED viewport matching `assets/ui-radio-faceplate.svg`:
/// 1) Amber MHz + Station + 6-bar green signal meter
/// 2) Interactive Analog FM Dial Ticks + Orange Needle
/// 3) Twin Wireframe Tape Reels + Interactive SVF Filter Curve
/// 4) Dual-Trace Oscilloscope Waveform (blue sub-trace + green live trace)
#[allow(clippy::type_complexity)]
fn draw_faceplate_oled(
    ui: &mut egui::Ui,
    snap: &SessionSnapshot,
    reel_angle: f32,
    vis_time: f32,
    vis_bands: (f32, f32, f32),
    size: Vec2,
) -> (Option<f32>, Option<(f32, f32)>) {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
    let p = ui.painter();

    p.rect_filled(rect, CornerRadius::same(14), OLED_BLACK);
    p.rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(2.0_f32, Color32::from_rgb(0x3E, 0x41, 0x39)),
        egui::StrokeKind::Inside,
    );

    // 4-section hairline grid dividers (giving generous space to the 3D wireframe stage at bottom)
    let y1 = rect.top() + rect.height() * 0.185;
    let y2 = rect.top() + rect.height() * 0.365;
    let y3 = rect.top() + rect.height() * 0.615;
    let x_mid = rect.left() + rect.width() * 0.50;
    for y in [y1, y2, y3] {
        p.line_segment(
            [
                Pos2::new(rect.left() + 2.0, y),
                Pos2::new(rect.right() - 2.0, y),
            ],
            Stroke::new(1.0_f32, OLED_GRID),
        );
    }
    p.line_segment(
        [Pos2::new(x_mid, y2), Pos2::new(x_mid, y3)],
        Stroke::new(1.0_f32, OLED_GRID),
    );

    // --- SECTION 1: Active Genre, Station & 6-Bar Signal Meter (frequency-free v2) ---
    let genre_clip = Rect::from_min_max(
        Pos2::new(rect.left() + 14.0, rect.top() + 8.0),
        Pos2::new(rect.left() + 250.0, y1 - 4.0),
    );
    let gp = p.with_clip_rect(genre_clip);
    gp.text(
        Pos2::new(rect.left() + 18.0, rect.top() + 14.0),
        egui::Align2::LEFT_TOP,
        snap.radio.current_genre.display_name().to_uppercase(),
        egui::FontId::monospace(20.0),
        AMBER_OLED,
    );
    gp.text(
        Pos2::new(rect.left() + 18.0, rect.top() + 40.0),
        egui::Align2::LEFT_TOP,
        format!(
            "{:.0} BPM · {}",
            snap.transport.bpm,
            snap.radio.current_key.to_uppercase()
        ),
        egui::FontId::monospace(12.0),
        Color32::from_rgb(0xB8, 0x8E, 0x3C),
    );
    // Clip station title & metadata cleanly away from the 6-bar signal meter
    let meta_clip = Rect::from_min_max(
        Pos2::new(rect.left() + 256.0, rect.top() + 6.0),
        Pos2::new(rect.right() - 106.0, y1 - 4.0),
    );
    let mp = p.with_clip_rect(meta_clip);
    mp.text(
        Pos2::new(rect.left() + 258.0, rect.top() + 18.0),
        egui::Align2::LEFT_TOP,
        &snap.radio.station_name,
        egui::FontId::monospace(13.0),
        BONE_WHITE,
    );
    mp.text(
        Pos2::new(rect.left() + 258.0, rect.top() + 39.0),
        egui::Align2::LEFT_TOP,
        format!(
            "SECTION: {} · ENERGY {:.0}%",
            snap.radio.section_name,
            snap.radio.energy * 100.0
        ),
        egui::FontId::monospace(10.5),
        OP1_BLUE,
    );

    let sig = snap.radio.signal_strength.clamp(0.0, 1.0);
    p.text(
        Pos2::new(rect.right() - 18.0, rect.top() + 12.0),
        egui::Align2::RIGHT_TOP,
        format!("SIG {:2.0}%", sig * 100.0),
        egui::FontId::monospace(10.0),
        PHOSPHOR_GREEN,
    );
    let bars_lit = (sig * 6.0).round() as usize;
    for i in 0..6 {
        let bx = rect.right() - 96.0 + i as f32 * 13.5;
        let bh = 10.0 + i as f32 * 3.2;
        let by = rect.top() + 56.0 - bh;
        let col = if i < bars_lit {
            PHOSPHOR_GREEN
        } else {
            Color32::from_rgb(0x2A, 0x2E, 0x28)
        };
        p.rect_filled(
            Rect::from_min_size(Pos2::new(bx, by), Vec2::new(9.5, bh)),
            CornerRadius::same(2),
            col,
        );
    }

    // --- SECTION 2: Interactive Analog FM Dial Ticks + Orange Needle ---
    let dial_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 20.0, y1 + 8.0),
        Pos2::new(rect.right() - 20.0, y2 - 8.0),
    );
    let dial_base_y = dial_rect.center().y + 4.0;
    let tick_count = 48usize;
    for i in 0..=tick_count {
        let t = i as f32 / tick_count as f32;
        let x = dial_rect.left() + t * dial_rect.width();
        let is_major = i.is_multiple_of(8);
        let is_mid = i.is_multiple_of(4);
        let tick_h = if is_major {
            20.0
        } else if is_mid {
            13.0
        } else {
            8.0
        };
        let col = if is_major {
            OCHRE_GOLD
        } else if is_mid {
            Color32::from_rgb(0x7A, 0x7D, 0x72)
        } else {
            Color32::from_rgb(0x3E, 0x41, 0x39)
        };
        p.line_segment(
            [
                Pos2::new(x, dial_base_y - tick_h),
                Pos2::new(x, dial_base_y),
            ],
            Stroke::new(if is_major { 1.8_f32 } else { 1.1_f32 }, col),
        );
    }
    // True-frequency scale labels so the orange tuning needle lands accurately on every MHz mark
    for (mhz, lbl) in [
        (88.0_f32, "88"),
        (91.0, "91"),
        (94.0, "94"),
        (97.0, "97"),
        (100.0, "100"),
        (103.0, "103"),
        (106.0, "106"),
        (108.0, "108"),
    ] {
        let t = ((mhz - 87.5) / (108.0 - 87.5)).clamp(0.0, 1.0);
        let x = dial_rect.left() + t * dial_rect.width();
        p.text(
            Pos2::new(x, dial_base_y + 7.0),
            egui::Align2::CENTER_TOP,
            lbl,
            egui::FontId::monospace(10.5),
            Color32::from_rgb(0x88, 0x8B, 0x7E),
        );
    }
    let freq_t = ((snap.radio.frequency_mhz - 87.5) / (108.0 - 87.5)).clamp(0.0, 1.0);
    let nx = dial_rect.left() + freq_t * dial_rect.width();
    p.line_segment(
        [
            Pos2::new(nx, dial_base_y - 26.0),
            Pos2::new(nx, dial_base_y + 4.0),
        ],
        Stroke::new(2.8_f32, TE_ORANGE),
    );
    p.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(nx - 6.0, dial_base_y - 28.0),
            Pos2::new(nx + 6.0, dial_base_y - 28.0),
            Pos2::new(nx, dial_base_y - 20.0),
        ],
        TE_ORANGE,
        Stroke::NONE,
    ));

    // --- SECTION 3 LEFT: Twin OP-1 Wireframe Tape Reels ---
    let sec3_h = (y3 - y2).max(60.0);
    let left_half_w = (x_mid - rect.left()).max(160.0);
    let reel_y = (y2 + y3) * 0.5 + 4.0;
    let r_left = Pos2::new(rect.left() + left_half_w * 0.28, reel_y);
    let r_right = Pos2::new(rect.left() + left_half_w * 0.72, reel_y);
    let outer_r = (sec3_h * 0.28).min(left_half_w * 0.14).clamp(24.0, 42.0);
    let inner_r = outer_r * 0.35;
    p.text(
        Pos2::new((r_left.x + r_right.x) * 0.5, y2 + 7.0),
        egui::Align2::CENTER_TOP,
        "∞ TAPE ENGINE",
        egui::FontId::monospace(9.5),
        TEXT_MUTED,
    );
    for center in [r_left, r_right] {
        p.circle_stroke(center, outer_r, Stroke::new(1.8_f32, BONE_WHITE));
        p.circle_stroke(
            center,
            outer_r - 7.0,
            Stroke::new(0.9_f32, Color32::from_rgb(0x4D, 0x50, 0x48)),
        );
        p.circle_stroke(center, inner_r, Stroke::new(1.5_f32, BONE_WHITE));
        p.circle_filled(center, 2.8, OCHRE_GOLD);
        for k in 0..3 {
            let a = reel_angle + (k as f32) * (TAU / 3.0);
            let p0 = Pos2::new(center.x + a.cos() * inner_r, center.y + a.sin() * inner_r);
            let p1 = Pos2::new(
                center.x + a.cos() * (outer_r - 3.0),
                center.y + a.sin() * (outer_r - 3.0),
            );
            p.line_segment([p0, p1], Stroke::new(1.7_f32, BONE_WHITE));
        }
    }
    let tape_y = reel_y + outer_r + 8.0;
    p.add(egui::Shape::line(
        vec![
            Pos2::new(r_left.x - 18.0, reel_y + 18.0),
            Pos2::new(r_left.x + 8.0, tape_y),
            Pos2::new(r_right.x - 8.0, tape_y),
            Pos2::new(r_right.x + 18.0, reel_y + 18.0),
        ],
        Stroke::new(1.6_f32, OP1_BLUE),
    ));
    p.circle_filled(
        Pos2::new((r_left.x + r_right.x) * 0.5, tape_y),
        3.8,
        OLED_BLACK,
    );
    p.circle_stroke(
        Pos2::new((r_left.x + r_right.x) * 0.5, tape_y),
        3.8,
        Stroke::new(2.0_f32, TE_ORANGE),
    );

    // --- SECTION 3 RIGHT: Live Interactive SVF Filter Curve ---
    let filt_rect = Rect::from_min_max(
        Pos2::new(x_mid + 18.0, y2 + 24.0),
        Pos2::new(rect.right() - 18.0, y3 - 14.0),
    );
    let cut_hz = snap.master_fx.filter_cutoff;
    let res = snap.master_fx.filter_resonance.clamp(0.0, 0.85);
    let cut_str = if cut_hz >= 1000.0 {
        format!("{:.1} kHz", cut_hz / 1000.0)
    } else {
        format!("{:.0} Hz", cut_hz)
    };
    p.text(
        Pos2::new(filt_rect.left(), y2 + 7.0),
        egui::Align2::LEFT_TOP,
        format!(
            "SVF FILTER · {} {}",
            snap.master_fx.filter_mode.label(),
            cut_str
        ),
        egui::FontId::monospace(9.5),
        TEXT_MUTED,
    );
    let cut_norm = ((cut_hz / 120.0).ln() / (18_000.0_f32 / 120.0).ln()).clamp(0.05, 0.95);
    let peak_x = filt_rect.left() + cut_norm * filt_rect.width();
    let peak_y = filt_rect.bottom() - (0.35 + res * 0.65) * filt_rect.height();
    let mut curve_pts = Vec::with_capacity(32);
    for i in 0..=31 {
        let t = i as f32 / 31.0;
        let x = filt_rect.left() + t * filt_rect.width();
        let dist = (t - cut_norm) * 8.0;
        let pass = if t < cut_norm {
            0.35
        } else {
            0.35 * (-((t - cut_norm) * 7.5)).exp()
        };
        let reso_bump = (res * 0.65) * (-dist * dist * 1.4).exp();
        let y = filt_rect.bottom() - (pass + reso_bump).clamp(0.02, 0.98) * filt_rect.height();
        curve_pts.push(Pos2::new(x, y));
    }
    p.add(egui::Shape::line(
        curve_pts,
        Stroke::new(2.2_f32, AMBER_OLED),
    ));
    p.line_segment(
        [
            Pos2::new(peak_x, peak_y),
            Pos2::new(peak_x, filt_rect.bottom()),
        ],
        Stroke::new(1.2_f32, OP1_BLUE),
    );
    p.circle_filled(Pos2::new(peak_x, peak_y), 4.5, OLED_BLACK);
    p.circle_stroke(
        Pos2::new(peak_x, peak_y),
        4.5,
        Stroke::new(2.2_f32, TE_ORANGE),
    );

    // --- SECTION 4: Unified 3D Audio-Displaced Wireframe Sculpture ---
    let scope_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 10.0, y3 + 4.0),
        Pos2::new(rect.right() - 10.0, rect.bottom() - 20.0),
    );
    let (vis_low, vis_mid, vis_high) = vis_bands;
    draw_3d_audio_wireframes(
        p,
        scope_rect,
        vis_time,
        vis_low,
        vis_mid,
        vis_high,
        snap.radio.space_macro,
        &snap.radio.scope_wave,
    );
    let peak_db = if snap.radio.meter_l.max(snap.radio.meter_r) > 1e-4 {
        20.0 * snap.radio.meter_l.max(snap.radio.meter_r).log10()
    } else {
        -60.0
    };
    p.text(
        Pos2::new(rect.left() + 18.0, rect.bottom() - 16.0),
        egui::Align2::LEFT_TOP,
        format!(
            "OUT {peak_db:+.1} dB  ·  LO {:2.0}%  MID {:2.0}%  HI {:2.0}%",
            (vis_low * 100.0).min(100.0),
            (vis_mid * 100.0).min(100.0),
            (vis_high * 100.0).min(100.0)
        ),
        egui::FontId::monospace(9.5),
        PHOSPHOR_GREEN,
    );
    p.text(
        Pos2::new(rect.right() - 18.0, rect.bottom() - 16.0),
        egui::Align2::RIGHT_TOP,
        "3D HARMONIC MESH",
        egui::FontId::monospace(9.5),
        TEXT_MUTED,
    );

    // Interactive OLED zones: drag FM dial (Section 2) or SVF curve (Section 3 right)
    let mut new_freq = None;
    let mut new_filter = None;
    if (resp.clicked() || resp.dragged())
        && let Some(pos) = resp.interact_pointer_pos()
    {
        if dial_rect.expand(6.0).contains(pos) {
            let t = ((pos.x - dial_rect.left()) / dial_rect.width()).clamp(0.0, 1.0);
            let raw = 87.5 + t * (108.0 - 87.5);
            new_freq = Some((raw * 10.0).round() / 10.0);
        } else if filt_rect.expand(8.0).contains(pos) {
            let tx = ((pos.x - filt_rect.left()) / filt_rect.width()).clamp(0.0, 1.0);
            let ty = (1.0 - (pos.y - filt_rect.top()) / filt_rect.height()).clamp(0.0, 1.0);
            let hz = 120.0 * (18_000.0_f32 / 120.0).powf(tx);
            let reso = (ty * 0.85).clamp(0.0, 0.85);
            new_filter = Some((hz, reso));
        }
    }

    (new_freq, new_filter)
}

/// Extract live 3-band `(low, mid, high)` normalized audio energy from the 128-sample scope buffer
/// + stereo peak meter, zero allocations and zero extra audio-thread work.
fn extract_3band_energy(wave: &[f32], meter_peak: f32) -> (f32, f32, f32) {
    if wave.len() < 4 {
        return (meter_peak * 0.5, meter_peak * 0.3, meter_peak * 0.2);
    }
    let mut lp_slow = 0.0_f32;
    let mut lp_fast = 0.0_f32;
    let mut prev = wave[0];
    let mut sum_lo = 0.0_f32;
    let mut sum_mid = 0.0_f32;
    let mut sum_hi = 0.0_f32;

    for &s in wave {
        let x = s.clamp(-1.0, 1.0);
        lp_slow += 0.14 * (x - lp_slow);
        lp_fast += 0.52 * (x - lp_fast);
        let mid = lp_fast - lp_slow;
        let hi = x - prev;
        prev = x;
        sum_lo += lp_slow * lp_slow;
        sum_mid += mid * mid;
        sum_hi += hi * hi;
    }
    let inv_n = 1.0 / (wave.len() as f32);
    let rms_lo = (sum_lo * inv_n).sqrt();
    let rms_mid = (sum_mid * inv_n).sqrt();
    let rms_hi = (sum_hi * inv_n).sqrt();

    let low = (rms_lo * 2.6 + meter_peak * 0.45).clamp(0.0, 1.3);
    let mid = (rms_mid * 4.4).clamp(0.0, 1.3);
    let high = (rms_hi * 4.8).clamp(0.0, 1.3);
    (low, mid, high)
}

/// Render a 3D perspective wireframe polyhedron stage inside the main OLED:
/// - Subtle 3D perspective horizon grid
/// - Left: Rotating 3D Octahedron / Double-Pyramid pulsing & twisting with LOW / KICK (OP-1 Blue)
///
/// Render ONE iconic, CRT-styled 3D audio-extruded wireframe sphere in the NF-01 hardware palette:
/// - Clean 16x28 spherical quad wireframe (no pinched pole cone, zero background dust noise)
/// - Dramatic multi-frequency terraced + organic radial displacement driven by LOW, MID, HIGH & live waveform
/// - NF-01 color gradient: cool OP-1 Blue recessed core -> Warm Ochre / Amber -> glowing TE Orange extruded cliffs
/// - Signature CRT RGB chromatic aberration fringing on bright foreground & displaced silhouettes
#[allow(clippy::too_many_arguments)]
fn draw_3d_audio_wireframes(
    p: &egui::Painter,
    rect: Rect,
    t: f32,
    low: f32,
    mid: f32,
    high: f32,
    space: f32,
    wave: &[f32],
) {
    let cp = p.with_clip_rect(rect);
    let center = rect.center();
    let scale = (rect.height() * 0.37)
        .min(rect.width() * 0.21)
        .clamp(34.0, 86.0);

    // Smooth 3D rotation with organic audio-reactive tilt
    let rx = 0.48 + (t * 0.27).sin() * 0.42 + low * 0.22;
    let ry = t * 0.56;
    let rz = (t * 0.19).cos() * 0.24;
    let (sx, cx) = rx.sin_cos();
    let (sy, cy) = ry.sin_cos();
    let (sz, cz) = rz.sin_cos();
    let cam_dist = 4.2_f32;

    const RINGS: usize = 16;
    const SEGS: usize = 28;

    let w_sample = |idx: usize| -> f32 {
        if wave.is_empty() {
            0.0
        } else {
            wave[idx % wave.len()].clamp(-1.0, 1.0)
        }
    };

    // High-impact multi-frequency displacement field (terraced architectural fins + harmonic waves)
    let mut grid = Vec::with_capacity((RINGS + 1) * SEGS);
    let drive_lo = (0.35 + low * 1.45).clamp(0.25, 1.85);
    let drive_mid = (0.28 + mid * 1.40).clamp(0.20, 1.80);
    let drive_hi = (0.22 + high * 1.55).clamp(0.15, 1.85);

    for r in 0..=RINGS {
        let v = (r as f32) / (RINGS as f32);
        // Smooth open polar caps (0.10*PI..0.90*PI) — eliminates any pinched cone spike
        let phi = 0.10 * PI + v * (0.80 * PI);
        let (sin_phi, cos_phi) = phi.sin_cos();
        let ring_band = r / 3;

        for s in 0..SEGS {
            let u = (s as f32) / (SEGS as f32);
            let theta = u * TAU;
            let (sin_th, cos_th) = theta.sin_cos();
            let wedge = s / 4;

            // Orbiting terraced sector gates for bold brutalist radial cliffs
            let lo_gate = ((wedge as f32 * 1.3 + t * 0.75).sin() > 0.14
                && (ring_band == 1 || ring_band == 2 || ring_band == 3))
                as u8 as f32;
            let mid_gate = ((wedge as f32 * 2.1 - t * 1.05).cos() > 0.10
                && (ring_band == 2 || ring_band == 3 || ring_band == 4))
                as u8 as f32;
            let hi_gate =
                ((s % 6 < 3) && (ring_band == 0 || ring_band == 4 || ring_band == 5)) as u8 as f32;

            // Organic spherical-harmonic wave + live waveform displacement across the whole mesh
            let w_val = w_sample((wedge * 17 + ring_band * 23 + s * 3) % 128);
            let harm_low = (2.0 * theta + t * 1.1).cos() * (2.0 * phi - t * 0.7).sin();
            let harm_mid = (3.0 * theta - t * 1.6).sin() * (4.0 * phi + t * 1.2).cos();
            let harm_hi = (6.0 * theta + t * 2.8).sin() * (5.0 * phi).cos();

            let terraced = lo_gate * (0.58 * drive_lo + 0.38 * w_val.abs())
                + mid_gate * (0.48 * drive_mid + 0.34 * w_val.abs())
                + hi_gate * (0.42 * drive_hi * (0.45 + w_val.abs()));
            let stepped = (terraced * 4.5).round() / 4.5;

            let organic = harm_low * 0.24 * drive_lo
                + harm_mid * 0.22 * drive_mid
                + harm_hi * 0.16 * drive_hi
                + w_val * 0.18 * (0.4 + mid + high);

            let base_r = 0.88 + space * 0.10;
            let rad = (base_r + stepped + organic).clamp(0.55, 2.45);
            let extrude_norm = ((rad - base_r) / 1.15).clamp(0.0, 1.0);

            let vx = sin_phi * cos_th * rad;
            let vy = cos_phi * rad;
            let vz = sin_phi * sin_th * rad;

            // 3D Rotation (X -> Y -> Z)
            let y1 = vy * cx - vz * sx;
            let z1 = vy * sx + vz * cx;
            let x2 = vx * cy + z1 * sy;
            let z2 = -vx * sy + z1 * cy;
            let x3 = x2 * cz - y1 * sz;
            let y3 = x2 * sz + y1 * cz;

            let depth = (cam_dist + z2).max(0.85);
            let persp = (cam_dist / depth) * scale;
            let screen = Pos2::new(center.x + x3 * persp, center.y - y3 * persp);
            grid.push((screen, z2, extrude_norm));
        }
    }

    // Collect all quad wireframe edges for true back-to-front depth sorting
    let mut edges: Vec<(Pos2, Pos2, f32, f32)> = Vec::with_capacity(RINGS * SEGS * 2 + SEGS);
    let idx = |r: usize, s: usize| r * SEGS + (s % SEGS);

    for r in 0..=RINGS {
        for s in 0..SEGS {
            let (p0, z0, e0) = grid[idx(r, s)];
            let (p1, z1, e1) = grid[idx(r, s + 1)];
            edges.push((p0, p1, (z0 + z1) * 0.5, e0.max(e1)));
            if r < RINGS {
                let (p2, z2, e2) = grid[idx(r + 1, s)];
                edges.push((p0, p2, (z0 + z2) * 0.5, e0.max(e2)));
            }
        }
    }

    edges.sort_by(|a, b| b.2.total_cmp(&a.2));

    // Helper for smooth RGB interpolation across the NF-01 hardware palette
    let lerp_rgb = |a: Color32, b: Color32, f: f32| -> (u8, u8, u8) {
        let k = f.clamp(0.0, 1.0);
        let ch = |c0: u8, c1: u8| (f32::from(c0) + (f32::from(c1) - f32::from(c0)) * k) as u8;
        (ch(a.r(), b.r()), ch(a.g(), b.g()), ch(a.b(), b.b()))
    };

    for (pa, pb, z_avg, ext) in edges {
        let depth_t = ((1.55 - z_avg) / 3.1).clamp(0.0, 1.0);
        let alpha = ((0.11 + depth_t * depth_t * 0.86) * 255.0) as u8;
        let stroke_w = 0.70 + depth_t * 0.75 + ext * 0.45;

        // NF-01 GUI color gradient driven by radial displacement:
        // Recessed base: OP-1 Blue -> Mid ridges: Warm Ochre/Amber -> Peak extruded cliffs: TE Orange
        let (cr, cg, cb) = if ext < 0.45 {
            lerp_rgb(OP1_BLUE, OCHRE_GOLD, ext / 0.45)
        } else {
            lerp_rgb(AMBER_OLED, TE_ORANGE, (ext - 0.45) / 0.55)
        };

        // CRT Chromatic Aberration fringing on foreground & extruded edges (green-cyan left, TE-orange right)
        if depth_t > 0.48 && (ext > 0.16 || depth_t > 0.74) {
            let ca = 1.3 + ext * 1.8;
            let ca_alpha = ((depth_t * (0.24 + ext * 0.42)) * 255.0).min(145.0) as u8;
            cp.line_segment(
                [Pos2::new(pa.x - ca, pa.y), Pos2::new(pb.x - ca, pb.y)],
                Stroke::new(
                    stroke_w,
                    Color32::from_rgba_unmultiplied(0x4A, 0xDE, 0x80, ca_alpha),
                ),
            );
            cp.line_segment(
                [Pos2::new(pa.x + ca, pa.y), Pos2::new(pb.x + ca, pb.y)],
                Stroke::new(
                    stroke_w,
                    Color32::from_rgba_unmultiplied(0xFF, 0x57, 0x22, ca_alpha),
                ),
            );
        }

        cp.line_segment(
            [pa, pb],
            Stroke::new(stroke_w, Color32::from_rgba_unmultiplied(cr, cg, cb, alpha)),
        );
    }
}

/// Rounded-square dot-matrix speaker grille matching `assets/ui-radio-faceplate.svg` lines 98-99.
fn draw_rounded_speaker_matrix(ui: &mut egui::Ui, size: Vec2) {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(
        rect,
        CornerRadius::same(14),
        Color32::from_rgb(0x2A, 0x2D, 0x27),
    );
    p.rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(1.6_f32, Color32::from_rgb(0x3F, 0x42, 0x3A)),
        egui::StrokeKind::Inside,
    );
    let center = rect.center();
    let max_r = rect.width() * 0.36;
    let step = rect.width() * 0.095;
    let dot_r = (rect.width() * 0.022).max(2.2);
    for r in -3..=3 {
        for c in -3..=3 {
            let pos = Pos2::new(center.x + c as f32 * step, center.y + r as f32 * step);
            if pos.distance(center) <= max_r {
                p.circle_filled(pos, dot_r, Color32::from_rgb(0x0E, 0x0F, 0x0D));
            }
        }
    }
}

/// OP-1 Field rotary encoder with 11 radial LED tick marks matching `assets/ui-radio-faceplate.svg`.
#[allow(clippy::too_many_arguments)]
fn draw_ticked_encoder(
    ui: &mut egui::Ui,
    label: &str,
    value_text: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    default_val: f32,
    cap_color: Color32,
    col_w: f32,
    outer_r: f32,
) -> bool {
    let min = *range.start();
    let max = *range.end();
    let mut changed = false;

    let box_sz = outer_r * 2.0 + 18.0;
    let total_h = box_sz + 36.0;
    ui.push_id(format!("enc_{label}"), |ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(col_w, total_h),
            egui::Layout::top_down(egui::Align::Center),
            |ui| {
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::splat(box_sz), egui::Sense::click_and_drag());
                if resp.double_clicked() {
                    *value = default_val;
                    changed = true;
                } else if resp.dragged() {
                    let delta = -resp.drag_delta().y * 0.006 * (max - min);
                    let next = (*value + delta).clamp(min, max);
                    if (next - *value).abs() > 1e-4 {
                        *value = next;
                        changed = true;
                    }
                } else if resp.hovered() {
                    let scroll = ui.input(|i| i.raw_scroll_delta.y);
                    if scroll.abs() > 0.1 {
                        let next = (*value + scroll * 0.0012 * (max - min)).clamp(min, max);
                        if (next - *value).abs() > 1e-4 {
                            *value = next;
                            changed = true;
                        }
                    }
                }

                let norm = ((*value - min) / (max - min).max(1e-5)).clamp(0.0, 1.0);
                let center = rect.center();
                let p = ui.painter();

                // 11 radial LED tick marks (lit in cap_color up to norm, dim beyond)
                let start_a = 0.75 * PI;
                let sweep = 1.5 * PI;
                for i in 0..11 {
                    let t = i as f32 / 10.0;
                    let a = start_a + t * sweep;
                    let lit = t <= norm + 0.03;
                    let col = if lit {
                        cap_color
                    } else {
                        Color32::from_rgb(0x3C, 0x3F, 0x37)
                    };
                    let p0 = Pos2::new(
                        center.x + a.cos() * (outer_r + 3.0),
                        center.y + a.sin() * (outer_r + 3.0),
                    );
                    let p1 = Pos2::new(
                        center.x + a.cos() * (outer_r + 7.0),
                        center.y + a.sin() * (outer_r + 7.0),
                    );
                    p.line_segment([p0, p1], Stroke::new(1.7_f32, col));
                }

                // Matte dark knob skirt + colored inner cap + pointer line
                let skirt_stroke = if resp.dragged() || resp.hovered() {
                    cap_color
                } else {
                    CHASSIS_BORDER
                };
                p.circle_filled(center, outer_r, Color32::from_rgb(0x17, 0x19, 0x16));
                p.circle_stroke(center, outer_r, Stroke::new(2.0_f32, skirt_stroke));
                let cap_r = outer_r * 0.60;
                p.circle_filled(center, cap_r, cap_color);

                let angle = start_a + norm * sweep;
                p.line_segment(
                    [
                        center,
                        Pos2::new(
                            center.x + angle.cos() * (cap_r - 1.5),
                            center.y + angle.sin() * (cap_r - 1.5),
                        ),
                    ],
                    Stroke::new(2.4_f32, Color32::from_rgb(0x11, 0x12, 0x10)),
                );

                ui.label(
                    RichText::new(label)
                        .monospace()
                        .strong()
                        .size(10.0)
                        .color(Color32::from_rgb(0xC6, 0xC8, 0xBC)),
                );
                ui.label(
                    RichText::new(value_text)
                        .monospace()
                        .strong()
                        .size(10.5)
                        .color(cap_color),
                );
            },
        );
    });

    changed
}

/// Interactive vertical stem fader + mute button matching `assets/ui-dj-console.svg` lines 56-91.
fn draw_vertical_stem_fader(
    ui: &mut egui::Ui,
    id: &str,
    name: &str,
    value: &mut f32,
    muted: bool,
    color: Color32,
) -> (bool, bool) {
    let mut changed = false;
    let mut mute_clicked = false;
    let max_v = if id.ends_with("_amb") { 1.0 } else { 1.5 };

    ui.push_id(format!("fader_{id}"), |ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(48.0, 238.0),
            egui::Layout::top_down(egui::Align::Center),
            |ui| {
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(34.0, 185.0), egui::Sense::click_and_drag());
                if (resp.clicked() || resp.dragged())
                    && let Some(pos) = resp.interact_pointer_pos()
                {
                    let norm = (1.0 - (pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
                    let next = norm * max_v;
                    if (next - *value).abs() > 1e-3 {
                        *value = next;
                        changed = true;
                    }
                }

                let norm = (*value / max_v).clamp(0.0, 1.0);
                let p = ui.painter();
                p.rect_filled(
                    rect,
                    CornerRadius::same(6),
                    Color32::from_rgb(0x0B, 0x0C, 0x0A),
                );
                p.rect_stroke(
                    rect,
                    CornerRadius::same(6),
                    Stroke::new(1.3_f32, Color32::from_rgb(0x2D, 0x30, 0x28)),
                    egui::StrokeKind::Inside,
                );
                let fill_h = (rect.height() - 10.0) * norm;
                let bar_col = if muted {
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 65)
                } else {
                    color
                };
                p.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(rect.left() + 5.0, rect.bottom() - 5.0 - fill_h),
                        Pos2::new(rect.right() - 5.0, rect.bottom() - 5.0),
                    ),
                    CornerRadius::same(3),
                    bar_col,
                );
                let cap_y =
                    (rect.bottom() - 9.0 - fill_h).clamp(rect.top() + 3.0, rect.bottom() - 10.0);
                p.rect_filled(
                    Rect::from_min_size(Pos2::new(rect.left() + 2.0, cap_y), Vec2::new(30.0, 7.0)),
                    CornerRadius::same(2),
                    TEXT_LIGHT,
                );

                let short: String = name.chars().take(6).collect::<String>().to_uppercase();
                ui.label(
                    RichText::new(short)
                        .monospace()
                        .strong()
                        .size(10.0)
                        .color(Color32::from_rgb(0xC6, 0xC8, 0xBC)),
                );

                let m_btn = egui::Button::new(
                    RichText::new(if muted { "M" } else { "ON" })
                        .monospace()
                        .strong()
                        .size(10.0)
                        .color(if muted { Color32::BLACK } else { TEXT_MUTED }),
                )
                .fill(if muted {
                    TE_ORANGE
                } else {
                    Color32::from_rgb(0x23, 0x26, 0x20)
                })
                .stroke(Stroke::new(
                    1.1_f32,
                    if muted {
                        TE_ORANGE
                    } else {
                        Color32::from_rgb(0x3D, 0x40, 0x37)
                    },
                ))
                .min_size(Vec2::new(32.0, 22.0));
                if ui.add(m_btn).clicked() {
                    mute_clicked = true;
                }
            },
        );
    });

    (changed, mute_clicked)
}

/// Interactive OP-1 Wireframe 3D Geometric EQ Box (LOW cylinder, MID prism, HIGH pyramid)
/// matching `assets/ui-dj-console.svg`. Drag vertically on any of the 3 bands to sculpt tone live!
fn draw_op1_wireframe_eq_box(
    ui: &mut egui::Ui,
    snap: &SessionSnapshot,
    eq_low: &mut f32,
    eq_mid: &mut f32,
    eq_high: &mut f32,
    size: Vec2,
) -> (bool, bool, bool) {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
    let mut low_ch = false;
    let mut mid_ch = false;
    let mut high_ch = false;

    if (resp.dragged() || resp.clicked())
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let rel_x = ((pos.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0);
        let val = (1.0 - ((pos.y - (rect.top() + 14.0)) / (rect.height() - 38.0).max(1.0)))
            .clamp(0.0, 1.0);
        if rel_x < 0.34 {
            *eq_low = val;
            low_ch = true;
        } else if rel_x < 0.67 {
            *eq_mid = val;
            mid_ch = true;
        } else {
            *eq_high = val;
            high_ch = true;
        }
    }

    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(10), OLED_BLACK);
    p.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(
            1.4_f32,
            if resp.hovered() || resp.dragged() {
                OCHRE_GOLD
            } else {
                Color32::from_rgb(0x2D, 0x30, 0x28)
            },
        ),
        egui::StrokeKind::Inside,
    );

    let lv = (snap.radio.meter_l + snap.radio.meter_r) * 0.5;
    let bounce = lv * 10.0;
    let base_y = rect.bottom() - 28.0;
    let max_h = (rect.height() - 52.0).max(36.0);

    // Subtle hint
    p.text(
        Pos2::new(rect.right() - 8.0, rect.top() + 5.0),
        egui::Align2::RIGHT_TOP,
        "DRAG 3-BAND EQ",
        egui::FontId::monospace(8.5),
        TEXT_MUTED,
    );

    // 1. Wireframe Cylinder (LOW — Blue)
    let cx1 = rect.left() + rect.width() * 0.20;
    let h1 = (18.0 + *eq_low * (max_h - 18.0) + bounce).min(max_h);
    let top1 = base_y - h1;
    p.rect_stroke(
        Rect::from_min_max(Pos2::new(cx1 - 16.0, top1), Pos2::new(cx1 + 16.0, base_y)),
        CornerRadius::same(8),
        Stroke::new(1.7_f32, OP1_BLUE),
        egui::StrokeKind::Inside,
    );
    p.text(
        Pos2::new(cx1, rect.bottom() - 18.0),
        egui::Align2::CENTER_TOP,
        format!("LOW {:.0}%", *eq_low * 100.0),
        egui::FontId::monospace(9.5),
        OP1_BLUE,
    );

    // 2. Wireframe Prism (MID — Green)
    let cx2 = rect.left() + rect.width() * 0.50;
    let h2 = (18.0 + *eq_mid * (max_h - 18.0) + bounce * 0.8).min(max_h);
    let top2 = base_y - h2;
    p.rect_stroke(
        Rect::from_min_max(Pos2::new(cx2 - 16.0, top2), Pos2::new(cx2 + 16.0, base_y)),
        CornerRadius::same(2),
        Stroke::new(1.7_f32, PHOSPHOR_GREEN),
        egui::StrokeKind::Inside,
    );
    p.rect_stroke(
        Rect::from_min_max(
            Pos2::new(cx2 - 10.0, top2 - 6.0),
            Pos2::new(cx2 + 22.0, base_y - 6.0),
        ),
        CornerRadius::same(2),
        Stroke::new(
            1.2_f32,
            Color32::from_rgba_unmultiplied(0x4A, 0xDE, 0x80, 150),
        ),
        egui::StrokeKind::Inside,
    );
    p.text(
        Pos2::new(cx2, rect.bottom() - 18.0),
        egui::Align2::CENTER_TOP,
        format!("MID {:.0}%", *eq_mid * 100.0),
        egui::FontId::monospace(9.5),
        PHOSPHOR_GREEN,
    );

    // 3. Wireframe Pyramid (HIGH — Bone White)
    let cx3 = rect.left() + rect.width() * 0.80;
    let h3 = (18.0 + *eq_high * (max_h - 18.0) + bounce * 0.6).min(max_h);
    let top3 = base_y - h3;
    let apex = Pos2::new(cx3, top3);
    let bl = Pos2::new(cx3 - 20.0, base_y);
    let br = Pos2::new(cx3 + 20.0, base_y);
    let bm = Pos2::new(cx3 + 5.0, base_y + 6.0);
    for (a, b) in [
        (apex, bl),
        (apex, br),
        (apex, bm),
        (bl, br),
        (bl, bm),
        (br, bm),
    ] {
        p.line_segment([a, b], Stroke::new(1.6_f32, BONE_WHITE));
    }
    p.text(
        Pos2::new(cx3, rect.bottom() - 18.0),
        egui::Align2::CENTER_TOP,
        format!("HIGH {:.0}%", *eq_high * 100.0),
        egui::FontId::monospace(9.5),
        BONE_WHITE,
    );

    (low_ch, mid_ch, high_ch)
}

/// Interactive Circular Energy / Chaos Phosphor Radar OLED matching `assets/ui-dj-console.svg`.
/// Drag anywhere on the radar to steer Energy (Y-axis) and Chaos/Mutation (X-axis) live!
fn draw_energy_chaos_radar(
    ui: &mut egui::Ui,
    energy: &mut f32,
    chaos: &mut f32,
    radar_angle: f32,
    bar_counter: u64,
    size: Vec2,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(12), OLED_BLACK);
    p.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.5_f32, Color32::from_rgb(0x2D, 0x30, 0x28)),
        egui::StrokeKind::Inside,
    );

    let center = rect.center();
    let max_r = (rect.height() * 0.39).min(rect.width() * 0.38);
    let ring_col = Color32::from_rgb(0x1C, 0x24, 0x1D);
    for frac in [0.33_f32, 0.66, 1.0] {
        p.circle_stroke(center, max_r * frac, Stroke::new(1.1_f32, ring_col));
    }
    p.line_segment(
        [
            Pos2::new(center.x - max_r, center.y),
            Pos2::new(center.x + max_r, center.y),
        ],
        Stroke::new(1.1_f32, ring_col),
    );
    p.line_segment(
        [
            Pos2::new(center.x, center.y - max_r),
            Pos2::new(center.x, center.y + max_r),
        ],
        Stroke::new(1.1_f32, ring_col),
    );

    // Sweeping phosphor radar beam
    let beam_end = Pos2::new(
        center.x + radar_angle.cos() * max_r,
        center.y + radar_angle.sin() * max_r,
    );
    p.line_segment([center, beam_end], Stroke::new(1.8_f32, PHOSPHOR_GREEN));

    // Interactive vector coordinate dot (X = chaos, Y = energy)
    let dot_x = center.x + (*chaos * 2.0 - 1.0) * max_r * 0.85;
    let dot_y = center.y - (*energy * 2.0 - 1.0) * max_r * 0.85;
    let dot = Pos2::new(dot_x, dot_y);
    p.circle_filled(dot, 6.5, OLED_BLACK);
    p.circle_stroke(dot, 6.5, Stroke::new(2.2_f32, TE_ORANGE));
    p.circle_filled(dot, 2.5, AMBER_OLED);

    p.text(
        Pos2::new(rect.left() + 12.0, rect.top() + 10.0),
        egui::Align2::LEFT_TOP,
        format!("ENERGY: {:.2}", *energy),
        egui::FontId::monospace(9.5),
        PHOSPHOR_GREEN,
    );
    p.text(
        Pos2::new(rect.right() - 12.0, rect.top() + 10.0),
        egui::Align2::RIGHT_TOP,
        format!("CHAOS: {:.2}", *chaos),
        egui::FontId::monospace(9.5),
        AMBER_OLED,
    );
    p.text(
        Pos2::new(rect.left() + 12.0, rect.bottom() - 18.0),
        egui::Align2::LEFT_TOP,
        format!("SEED #{:04X}", (bar_counter ^ 0x8F2A) & 0xFFFF),
        egui::FontId::monospace(9.5),
        OP1_BLUE,
    );
    p.text(
        Pos2::new(rect.right() - 12.0, rect.bottom() - 18.0),
        egui::Align2::RIGHT_TOP,
        "NEVER REPEATS",
        egui::FontId::monospace(9.5),
        TE_ORANGE,
    );

    if (resp.clicked() || resp.dragged())
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let nx = ((pos.x - center.x) / (max_r * 0.85) * 0.5 + 0.5).clamp(0.0, 1.0);
        let ny = (-(pos.y - center.y) / (max_r * 0.85) * 0.5 + 0.5).clamp(0.0, 1.0);
        *chaos = nx;
        *energy = ny;
        return true;
    }
    false
}

fn patch_display_name(patch: &SynthPatch) -> String {
    match patch {
        SynthPatch::Drums => "Drums (CC0 Kit)".to_string(),
        SynthPatch::AcidBass => "Acid Bass (303)".to_string(),
        SynthPatch::SubDrone => "Sub Drone (Cinematic)".to_string(),
        SynthPatch::SuperSaw => "SuperSaw".to_string(),
        SynthPatch::WarmPad => "Warm Pad (Juno)".to_string(),
        SynthPatch::TapePad => "Tape Pad (Lo-Fi Drift)".to_string(),
        SynthPatch::ElectricPiano => "Electric Piano (Rhodes)".to_string(),
        SynthPatch::LoFiKeys => "Lo-Fi Felt Keys".to_string(),
        SynthPatch::FmBell => "FM Bell".to_string(),
        SynthPatch::GlassPluck => "Glass Pluck (Kalimba)".to_string(),
        SynthPatch::AcousticPluck => "Acoustic Pluck (Karplus-Strong)".to_string(),
        SynthPatch::Sampler { sample_name, .. } => format!("Sample: {sample_name}"),
        SynthPatch::SoundFont { program, .. } => format!("SoundFont GM #{program}"),
    }
}

fn all_synth_patch_choices() -> [(&'static str, SynthPatch); 11] {
    [
        ("Drums (CC0 Kit)", SynthPatch::Drums),
        ("Acid Bass (303)", SynthPatch::AcidBass),
        ("Sub Drone (Cinematic)", SynthPatch::SubDrone),
        ("Tape Pad (Lo-Fi Drift)", SynthPatch::TapePad),
        ("Warm Pad (Juno)", SynthPatch::WarmPad),
        ("Lo-Fi Felt Keys", SynthPatch::LoFiKeys),
        ("Electric Piano (Rhodes)", SynthPatch::ElectricPiano),
        ("Acoustic Pluck (Karplus-Strong)", SynthPatch::AcousticPluck),
        ("Glass Pluck (Kalimba)", SynthPatch::GlassPluck),
        ("FM Bell", SynthPatch::FmBell),
        ("SuperSaw", SynthPatch::SuperSaw),
    ]
}

/// Procedurally rasterizes a crisp 64×64 RGBA window icon matching `assets/logo.svg`
/// (gunmetal tile with centered solar-ochre NF-01 badge).
fn build_nf01_window_icon() -> egui::IconData {
    const SIZE: usize = 64;
    let mut rgba = vec![0u8; SIZE * SIZE * 4];
    let mut put = |x: usize, y: usize, c: [u8; 4]| {
        if x < SIZE && y < SIZE {
            let i = (y * SIZE + x) * 4;
            rgba[i..i + 4].copy_from_slice(&c);
        }
    };

    let bg = [0x22, 0x24, 0x1F, 0xFF];
    let ochre = [0xD9, 0x9B, 0x26, 0xFF];
    let oled = [0x09, 0x0A, 0x09, 0xFF];
    let bone = [0xF0, 0xEF, 0xEA, 0xFF];
    let orange = [0xFF, 0x5A, 0x1F, 0xFF];

    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = if x < 12 {
                12 - x
            } else if x >= SIZE - 12 {
                x - (SIZE - 13)
            } else {
                0
            };
            let dy = if y < 12 {
                12 - y
            } else if y >= SIZE - 12 {
                y - (SIZE - 13)
            } else {
                0
            };
            if dx * dx + dy * dy > 144 {
                continue;
            }

            let in_oled = (7..SIZE - 7).contains(&x) && (7..SIZE - 7).contains(&y);
            if in_oled {
                put(x, y, oled);
            } else if !(16..SIZE - 16).contains(&x) && !(16..SIZE - 16).contains(&y) {
                put(x, y, ochre);
            } else {
                put(x, y, bg);
            }
        }
    }

    for y in 11..=15 {
        for x in 48..=52 {
            let d2 = (x as isize - 50).pow(2) + (y as isize - 13).pow(2);
            if d2 <= 4 {
                put(x, y, orange);
            }
        }
    }

    for y in 18..46 {
        let ny = (y - 18) as f32 / 28.0;
        for x in 15..49 {
            let nx = (x - 15) as f32 / 34.0;
            let left_stem = nx <= 0.16;
            let mid_stem = (0.50..=0.66).contains(&nx);
            let f_top = nx >= 0.50 && ny <= 0.18;
            let diag_center = 0.08 + ny * 0.50;
            let diag = (nx - diag_center).abs() <= 0.095 && (0.08..=0.62).contains(&nx);
            let f_bar = (0.72..=0.98).contains(&nx) && (0.41..=0.59).contains(&ny);
            if left_stem || mid_stem || f_top || diag {
                put(x, y, bone);
            } else if f_bar {
                put(x, y, ochre);
            }
        }
    }

    egui::IconData {
        rgba,
        width: SIZE as u32,
        height: SIZE as u32,
    }
}
