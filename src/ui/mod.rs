//! Native WALL-E × Teenage Engineering industrial GUI for **NULLFUNK NF-01**
//! built with `eframe` / `egui`.
//! Features: analog 87.5–108.0 MHz FM radio tuner & signal meter, endless never-repeating
//! bar evolution, Autonomous Radio DJ (Offline Distil SLM / Gemini / local fallback),
//! radio texture & master FX strip (Energy, Mutation, Static, Tape Wear, Filter, Delay, Reverb),
//! multi-track session mixer, and interactive 16-step live grid & jam pads.

use anyhow::{Result, anyhow};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use crate::engine::generator::{LiveGenre, TrackRole, frequency_for_genre, generate_genre_session};
use crate::engine::live::{
    Clip, DelayDivision, FilterMode, LaunchQuantize, LiveEngine, SynthPatch,
};
use crate::engine::midi;
use crate::engine::midi_in::MidiController;
use crate::engine::synth;
use crate::llm::{self, Backend};
use crate::schema::{DjDirective, NoteEvent};

// WALL-E × Teenage Engineering industrial salvage palette
const BG_CONCRETE: Color32 = Color32::from_rgb(0x1A, 0x1B, 0x18); // #1A1B18
const PANEL_SALVAGE: Color32 = Color32::from_rgb(0x24, 0x26, 0x20); // #242620
const CARD_ANODIZED: Color32 = Color32::from_rgb(0x2E, 0x31, 0x29); // #2E3129
const SOLAR_OCHRE: Color32 = Color32::from_rgb(0xE8, 0xA8, 0x38); // #E8A838
const TE_ORANGE: Color32 = Color32::from_rgb(0xFF, 0x5A, 0x1F); // #FF5A1F
const AMBER_OLED: Color32 = Color32::from_rgb(0xFF, 0xB0, 0x00); // #FFB000
const PHOSPHOR_MINT: Color32 = Color32::from_rgb(0x7C, 0xE8, 0xA0); // #7CE8A0
const BONE_WHITE: Color32 = Color32::from_rgb(0xEC, 0xE8, 0xDC); // #ECE8DC
const TEXT_MUTED: Color32 = Color32::from_rgb(0x9A, 0x98, 0x8A);

enum AiEvent {
    DjDirective(DjDirective, String),
    DjError(String),
}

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
    let _ = engine.set_endless_params(Some(true), None, None, None, None);
    let _ = engine.tune_frequency(start_mhz)?;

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
            .with_title("NULLFUNK NF-01 — Post-Apocalyptic Autonomous Radio-Synth")
            .with_inner_size([1280.0, 860.0])
            .with_min_inner_size([960.0, 660.0]),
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
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_CONCRETE;
    visuals.panel_fill = BG_CONCRETE;
    visuals.extreme_bg_color = Color32::from_rgb(0x12, 0x13, 0x10);
    visuals.override_text_color = Some(BONE_WHITE);
    visuals.widgets.noninteractive.bg_fill = PANEL_SALVAGE;
    visuals.widgets.inactive.bg_fill = CARD_ANODIZED;
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x3B, 0x3F, 0x35);
    visuals.widgets.active.bg_fill = Color32::from_rgb(0x4A, 0x4E, 0x41);
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0xE8, 0xA8, 0x38, 65);
    visuals.selection.stroke = Stroke::new(1.5_f32, SOLAR_OCHRE);
    ctx.set_visuals(visuals);
}

struct NullfunkApp {
    engine: LiveEngine,
    _midi: MidiController,
    midi_label: String,
    selected_track_id: Option<String>,
    selected_bar: u8,
    live_genre: LiveGenre,
    live_key: String,
    jam_seed: u64,
    dj_prompt: String,
    ai_backend: Backend,
    auto_dj_enabled: bool,
    last_auto_dj_bar: u64,
    dj_shift_seed: u64,
    dj_busy: bool,
    status_msg: String,
    rt_handle: tokio::runtime::Handle,
    ai_tx: mpsc::Sender<AiEvent>,
    ai_rx: mpsc::Receiver<AiEvent>,
    new_track_counter: usize,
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
        Self {
            engine,
            _midi: midi,
            midi_label,
            selected_track_id,
            selected_bar: 0,
            live_genre: LiveGenre::BerlinTechno,
            live_key: "F minor".to_string(),
            jam_seed: 1,
            dj_prompt: "Late-night bunker acid techno with warm tape flutter and rising energy"
                .to_string(),
            ai_backend: Backend::Offline,
            auto_dj_enabled: false,
            last_auto_dj_bar: 0,
            dj_shift_seed: 1,
            dj_busy: false,
            status_msg: "Solar receiver online. Press PLAY or sweep the FM dial.".to_string(),
            rt_handle,
            ai_tx,
            ai_rx,
            new_track_counter: 1,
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
                "95.1 MHz BUNKER 04 TECHNO, berlin-techno, 134 BPM".to_string(),
                95.1,
            ),
        };

        self.dj_busy = true;
        self.dj_shift_seed = self.dj_shift_seed.wrapping_add(17);
        let seed = self.dj_shift_seed;
        let backend = self.ai_backend;
        let tx = self.ai_tx.clone();
        self.status_msg = format!("Contacting {:?} Radio DJ...", backend);

        self.rt_handle.spawn(async move {
            let res = match backend {
                Backend::Offline => llm::dj_direct_offline(&prompt, &state_summary).await,
                Backend::Gemini => llm::dj_direct_gemini(&prompt, &state_summary).await,
            };
            match res {
                Ok(directive) => {
                    let source = match backend {
                        Backend::Offline => "Distil SLM",
                        Backend::Gemini => "Gemini DJ",
                    };
                    let _ = tx.send(AiEvent::DjDirective(directive, source.to_string()));
                }
                Err(err) => {
                    if allow_fallback {
                        let fallback = llm::autonomous_fallback_directive(seed, current_mhz);
                        let _ = tx.send(AiEvent::DjDirective(
                            fallback,
                            "Local Heuristic (SLM offline)".to_string(),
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
                let json_p = prefix.with_extension("json");
                let mid_p = prefix.with_extension("mid");
                let wav_p = prefix.with_extension("wav");

                let write_res = (|| -> Result<()> {
                    fs::write(&json_p, serde_json::to_string_pretty(&pattern)?)?;
                    fs::write(&mid_p, midi::encode_smf(&pattern))?;
                    let pcm = synth::render_pcm(&pattern);
                    fs::write(&wav_p, synth::encode_wav(&pcm, synth::SAMPLE_RATE))?;
                    Ok(())
                })();

                match write_res {
                    Ok(()) => {
                        self.status_msg =
                            "Exported output/nullfunk_live.{json,mid,wav}".to_string();
                    }
                    Err(err) => self.status_msg = format!("Export failed: {err}"),
                }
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
            bars: 1,
            steps_per_bar: 16,
            notes: vec![
                NoteEvent {
                    step: 2,
                    pitch: 60,
                    velocity: 105,
                    duration_steps: 2,
                },
                NoteEvent {
                    step: 10,
                    pitch: 63,
                    velocity: 96,
                    duration_steps: 2,
                },
            ],
        };
        let _ = self
            .engine
            .upsert_clip(&id, default_clip, Some(LaunchQuantize::Bar));
        self.selected_track_id = Some(id.clone());
        self.status_msg = format!("Added track '{id}' (queued on next bar).");
    }
}

impl eframe::App for NullfunkApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Poll async DJ completions
        while let Ok(ev) = self.ai_rx.try_recv() {
            self.dj_busy = false;
            match ev {
                AiEvent::DjDirective(directive, source) => {
                    match self.engine.apply_dj_directive(&directive) {
                        Ok(radio) => {
                            self.live_genre = radio.current_genre;
                            self.live_key = radio.current_key.clone();
                            if let Ok(s) = self.engine.snapshot()
                                && self.selected_track_id.is_none()
                            {
                                self.selected_track_id = s.tracks.first().map(|t| t.id.clone());
                            }
                            self.status_msg = format!(
                                "{source} → {:.1} MHz {} ({} BPM, morph {} bars)",
                                directive.frequency_mhz,
                                directive.station_name,
                                directive.bpm,
                                directive.transition_bars
                            );
                        }
                        Err(err) => self.status_msg = format!("DJ apply error: {err}"),
                    }
                }
                AiEvent::DjError(err) => {
                    self.status_msg = format!("DJ error: {err}");
                }
            }
        }

        let Ok(snap) = self.engine.snapshot() else {
            return;
        };

        // Autonomous DJ shift every 8 bars when AUTO-DJ is active
        if self.auto_dj_enabled
            && snap.transport.playing
            && !self.dj_busy
            && snap.radio.bar_counter >= self.last_auto_dj_bar.saturating_add(8)
        {
            self.last_auto_dj_bar = snap.radio.bar_counter;
            self.trigger_dj_request(
                Some(
                    "Autonomous 8-bar broadcast evolution: shift atmosphere, frequency or groove smoothly."
                        .to_string(),
                ),
                true,
            );
        }

        if snap.transport.playing || self.dj_busy {
            ctx.request_repaint_after(Duration::from_millis(33));
        }

        // --- TOP ANALOG RADIO TUNER, TEXTURE & AI DJ CONSOLE ---
        egui::TopBottomPanel::top("radio_console")
            .frame(egui::Frame::new().fill(PANEL_SALVAGE).inner_margin(10.0))
            .show(ctx, |ui| {
                // Row 1: Brand, Transport, BPM/Swing, Endless & Auto-DJ toggles, Bar Counter
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("NULLFUNK NF-01")
                            .strong()
                            .size(20.0)
                            .color(TE_ORANGE),
                    );
                    ui.separator();

                    let play_label = if snap.transport.playing {
                        "■ STOP"
                    } else {
                        "▶ ON AIR"
                    };
                    let play_btn = egui::Button::new(
                        RichText::new(play_label)
                            .strong()
                            .size(14.0)
                            .color(Color32::BLACK),
                    )
                    .fill(if snap.transport.playing {
                        TE_ORANGE
                    } else {
                        SOLAR_OCHRE
                    })
                    .min_size(Vec2::new(92.0, 28.0));
                    if ui.add(play_btn).clicked() {
                        let _ = self.engine.set_playing(!snap.transport.playing);
                    }

                    let mut bpm = snap.transport.bpm;
                    ui.label(RichText::new("BPM").color(TEXT_MUTED));
                    if ui
                        .add(
                            egui::DragValue::new(&mut bpm)
                                .range(55.0..=180.0)
                                .speed(0.5)
                                .max_decimals(1),
                        )
                        .changed()
                    {
                        let _ = self.engine.set_bpm(bpm);
                    }

                    let mut swing = snap.transport.swing * 100.0;
                    ui.label(RichText::new("SWING").color(TEXT_MUTED));
                    if ui
                        .add(
                            egui::DragValue::new(&mut swing)
                                .range(0.0..=45.0)
                                .speed(0.5)
                                .suffix("%")
                                .max_decimals(0),
                        )
                        .changed()
                    {
                        let _ = self.engine.set_swing(swing / 100.0);
                    }

                    ui.separator();

                    // ENDLESS toggle (on by default)
                    let endless_btn = egui::Button::new(
                        RichText::new(if snap.radio.endless_mode {
                            "∞ ENDLESS: ON"
                        } else {
                            "∞ ENDLESS: OFF"
                        })
                        .strong()
                        .color(if snap.radio.endless_mode {
                            Color32::BLACK
                        } else {
                            BONE_WHITE
                        }),
                    )
                    .fill(if snap.radio.endless_mode {
                        PHOSPHOR_MINT
                    } else {
                        CARD_ANODIZED
                    });
                    if ui.add(endless_btn).clicked() {
                        let _ = self.engine.set_endless_params(
                            Some(!snap.radio.endless_mode),
                            None,
                            None,
                            None,
                            None,
                        );
                    }

                    // AUTO-DJ toggle (triggers shift every 8 bars)
                    let auto_dj_btn = egui::Button::new(
                        RichText::new(if self.auto_dj_enabled {
                            "◉ AUTO-DJ (8B): ON"
                        } else {
                            "○ AUTO-DJ (8B): OFF"
                        })
                        .strong()
                        .color(if self.auto_dj_enabled {
                            Color32::BLACK
                        } else {
                            BONE_WHITE
                        }),
                    )
                    .fill(if self.auto_dj_enabled {
                        SOLAR_OCHRE
                    } else {
                        CARD_ANODIZED
                    });
                    if ui.add(auto_dj_btn).clicked() {
                        self.auto_dj_enabled = !self.auto_dj_enabled;
                        self.last_auto_dj_bar = snap.radio.bar_counter;
                    }

                    ui.separator();
                    let step_in_bar = (snap.transport.current_step
                        % u16::from(snap.transport.steps_per_bar.max(1)))
                        + 1;
                    ui.monospace(
                        RichText::new(format!(
                            "BAR #{:04} · STEP {:02} · V:{:02}",
                            snap.radio.bar_counter, step_in_bar, snap.active_voices
                        ))
                        .strong()
                        .color(PHOSPHOR_MINT),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Export .mid/.wav").clicked() {
                            self.export_live_session();
                        }
                        ui.label(
                            RichText::new(format!(
                                "{} · audio={}",
                                self.midi_label,
                                if snap.audio_active { "ON" } else { "OFF" }
                            ))
                            .small()
                            .color(TEXT_MUTED),
                        );
                    });
                });

                ui.add_space(6.0);

                // Row 2: Analog FM Radio Tuner Dial + Amber OLED Readout + Signal Strength Meter
                egui::Frame::new()
                    .fill(Color32::from_rgb(0x16, 0x17, 0x14))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x40, 0x42, 0x38)))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            // Amber OLED Frequency & Station Readout
                            ui.monospace(
                                RichText::new(format!(
                                    "{:5.1} MHz · {} · {}",
                                    snap.radio.frequency_mhz,
                                    snap.radio.station_name,
                                    snap.radio.current_key
                                ))
                                .strong()
                                .size(16.0)
                                .color(AMBER_OLED),
                            );

                            ui.separator();

                            // Tactile FM Tuning Slider (87.5 – 108.0 MHz)
                            let mut freq = snap.radio.frequency_mhz;
                            ui.spacing_mut().slider_width = 300.0;
                            if ui
                                .add(
                                    egui::Slider::new(&mut freq, 87.5..=108.0)
                                        .step_by(0.1)
                                        .suffix(" MHz")
                                        .text("FM DIAL"),
                                )
                                .changed()
                                && let Ok(r) = self.engine.tune_frequency(freq)
                            {
                                self.live_genre = r.current_genre;
                                self.live_key = r.current_key;
                            }

                            ui.separator();

                            // Signal Strength Meter
                            let sig = snap.radio.signal_strength.clamp(0.0, 1.0);
                            ui.label(RichText::new("SIG").small().color(TEXT_MUTED));
                            let (sig_rect, _) = ui.allocate_exact_size(
                                Vec2::new(88.0, 14.0),
                                egui::Sense::hover(),
                            );
                            let painter = ui.painter();
                            painter.rect_filled(
                                sig_rect,
                                CornerRadius::same(3),
                                Color32::from_rgb(0x28, 0x2A, 0x24),
                            );
                            let fill_w = sig_rect.width() * sig;
                            let sig_color = if sig > 0.72 {
                                PHOSPHOR_MINT
                            } else if sig > 0.40 {
                                AMBER_OLED
                            } else {
                                TE_ORANGE
                            };
                            let filled = egui::Rect::from_min_size(
                                sig_rect.min,
                                Vec2::new(fill_w, sig_rect.height()),
                            );
                            painter.rect_filled(filled, CornerRadius::same(3), sig_color);
                            ui.monospace(
                                RichText::new(format!("{:3.0}%", sig * 100.0))
                                    .small()
                                    .color(sig_color),
                            );

                            // Compact 16-step LED playhead on the right
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let spb = u16::from(snap.transport.steps_per_bar.max(4));
                                    let cur = snap.transport.current_step % spb;
                                    for s in (0..spb).rev() {
                                        let is_cur = snap.transport.playing && s == cur;
                                        let is_beat = s.is_multiple_of(4);
                                        let color = if is_cur {
                                            TE_ORANGE
                                        } else if is_beat {
                                            Color32::from_rgb(0x4E, 0x52, 0x45)
                                        } else {
                                            Color32::from_rgb(0x2A, 0x2C, 0x25)
                                        };
                                        let (rect, _) = ui.allocate_exact_size(
                                            Vec2::new(10.0, 10.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().rect_filled(
                                            rect,
                                            CornerRadius::same(2),
                                            color,
                                        );
                                    }
                                },
                            );
                        });
                    });

                ui.add_space(6.0);

                // Row 3: Radio Texture & Evolution Strip
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("RADIO TEXTURE").strong().color(SOLAR_OCHRE));

                    let mut energy = snap.radio.energy;
                    if ui
                        .add(egui::Slider::new(&mut energy, 0.0..=1.0).text("ENERGY"))
                        .changed()
                    {
                        let _ = self
                            .engine
                            .set_endless_params(None, Some(energy), None, None, None);
                    }

                    let mut mutation = snap.radio.mutation_rate;
                    if ui
                        .add(egui::Slider::new(&mut mutation, 0.0..=1.0).text("MUTATION"))
                        .changed()
                    {
                        let _ = self.engine.set_endless_params(
                            None,
                            None,
                            Some(mutation),
                            None,
                            None,
                        );
                    }

                    let mut r_static = snap.radio.radio_static;
                    if ui
                        .add(egui::Slider::new(&mut r_static, 0.0..=1.0).text("STATIC"))
                        .changed()
                    {
                        let _ = self.engine.set_endless_params(
                            None,
                            None,
                            None,
                            Some(r_static),
                            None,
                        );
                    }

                    let mut tape = snap.radio.tape_wear;
                    if ui
                        .add(egui::Slider::new(&mut tape, 0.0..=1.0).text("TAPE WEAR"))
                        .changed()
                    {
                        let _ = self
                            .engine
                            .set_endless_params(None, None, None, None, Some(tape));
                    }

                    ui.separator();

                    let m = &snap.master_fx;
                    let mut m_mode = m.filter_mode;
                    egui::ComboBox::from_id_salt("master_filter_mode")
                        .width(62.0)
                        .selected_text(m_mode.label())
                        .show_ui(ui, |ui| {
                            for fm in [
                                FilterMode::LowPass,
                                FilterMode::HighPass,
                                FilterMode::BandPass,
                                FilterMode::Notch,
                            ] {
                                if ui.selectable_value(&mut m_mode, fm, fm.label()).changed() {
                                    let _ = self.engine.set_master_fx(
                                        None,
                                        None,
                                        Some(m_mode),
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
                        });

                    let mut m_cut = m.filter_cutoff;
                    if ui
                        .add(
                            egui::Slider::new(&mut m_cut, 80.0..=18_000.0)
                                .logarithmic(true)
                                .text("CUTOFF"),
                        )
                        .changed()
                    {
                        let _ = self.engine.set_master_fx(
                            None,
                            None,
                            None,
                            Some(m_cut),
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                        );
                    }

                    let mut m_res = m.filter_resonance;
                    if ui
                        .add(egui::Slider::new(&mut m_res, 0.0..=0.85).text("RESO"))
                        .changed()
                    {
                        let _ = self.engine.set_master_fx(
                            None,
                            None,
                            None,
                            None,
                            Some(m_res),
                            None,
                            None,
                            None,
                            None,
                            None,
                        );
                    }

                    let mut d_mix = m.delay_mix;
                    if ui
                        .add(egui::Slider::new(&mut d_mix, 0.0..=1.0).text("DELAY"))
                        .changed()
                    {
                        let _ = self.engine.set_master_fx(
                            None,
                            None,
                            None,
                            None,
                            None,
                            Some(d_mix),
                            None,
                            None,
                            None,
                            None,
                        );
                    }

                    let mut d_div = m.delay_division;
                    let div_label = |d: DelayDivision| match d {
                        DelayDivision::Quarter => "1/4",
                        DelayDivision::DottedEighth => "3/16",
                        DelayDivision::Eighth => "1/8",
                        DelayDivision::Sixteenth => "1/16",
                    };
                    egui::ComboBox::from_id_salt("master_delay_div")
                        .width(52.0)
                        .selected_text(div_label(d_div))
                        .show_ui(ui, |ui| {
                            for d in [
                                DelayDivision::Quarter,
                                DelayDivision::DottedEighth,
                                DelayDivision::Eighth,
                                DelayDivision::Sixteenth,
                            ] {
                                if ui.selectable_value(&mut d_div, d, div_label(d)).changed() {
                                    let _ = self.engine.set_master_fx(
                                        None,
                                        None,
                                        None,
                                        None,
                                        None,
                                        None,
                                        None,
                                        Some(d_div),
                                        None,
                                        None,
                                    );
                                }
                            }
                        });

                    let mut r_mix = m.reverb_mix;
                    if ui
                        .add(egui::Slider::new(&mut r_mix, 0.0..=1.0).text("REVERB"))
                        .changed()
                    {
                        let _ = self.engine.set_master_fx(
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            Some(r_mix),
                            None,
                        );
                    }
                });

                ui.add_space(6.0);

                // Row 4: AI Radio DJ Bar & Glowing Amber DJ Broadcast Log
                ui.horizontal(|ui| {
                    ui.label(RichText::new("AI RADIO DJ").strong().color(TE_ORANGE));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.dj_prompt)
                            .desired_width(440.0)
                            .hint_text("Tell the Radio DJ what vibe you want..."),
                    );
                    egui::ComboBox::from_id_salt("dj_backend_combo")
                        .selected_text(match self.ai_backend {
                            Backend::Offline => "Offline Distil SLM",
                            Backend::Gemini => "Gemini",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.ai_backend,
                                Backend::Offline,
                                "Offline Distil SLM (llama-server)",
                            );
                            ui.selectable_value(&mut self.ai_backend, Backend::Gemini, "Gemini");
                        });

                    let ask_btn = egui::Button::new(
                        RichText::new(if self.dj_busy {
                            "TUNING..."
                        } else {
                            "⚡ ASK DJ"
                        })
                        .strong()
                        .color(Color32::BLACK),
                    )
                    .fill(TE_ORANGE);
                    if ui.add_enabled(!self.dj_busy, ask_btn).clicked() {
                        self.trigger_dj_request(None, true);
                    }

                    let shift_btn = egui::Button::new(
                        RichText::new("↻ AUTO-DJ SHIFT")
                            .strong()
                            .color(Color32::BLACK),
                    )
                    .fill(SOLAR_OCHRE);
                    if ui.add_enabled(!self.dj_busy, shift_btn).clicked() {
                        self.trigger_dj_request(
                            Some(
                                "Autonomous radio shift: tune to a fresh post-apocalyptic station and evolve the broadcast."
                                    .to_string(),
                            ),
                            true,
                        );
                    }
                });

                ui.add_space(4.0);

                // Glowing Amber OLED Broadcast Log
                egui::Frame::new()
                    .fill(Color32::from_rgb(0x14, 0x15, 0x11))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x55, 0x42, 0x18)))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(egui::Margin::symmetric(8, 4))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.monospace(
                                RichText::new("DJ LOG ▶")
                                    .strong()
                                    .small()
                                    .color(TE_ORANGE),
                            );
                            ui.monospace(
                                RichText::new(&snap.radio.dj_log)
                                    .small()
                                    .color(AMBER_OLED),
                            );
                            if snap.radio.morph_bars_remaining > 0 {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.monospace(
                                            RichText::new(format!(
                                                "MORPHING: {} BARS",
                                                snap.radio.morph_bars_remaining
                                            ))
                                            .small()
                                            .color(PHOSPHOR_MINT),
                                        );
                                    },
                                );
                            }
                        });
                    });
            });

        // --- BOTTOM STEP SEQUENCER & LIVE JAM PADS ---
        egui::TopBottomPanel::bottom("jam_deck")
            .resizable(true)
            .default_height(235.0)
            .frame(egui::Frame::new().fill(PANEL_SALVAGE).inner_margin(10.0))
            .show(ctx, |ui| {
                self.render_bottom_deck(ui, &snap);
            });

        // --- CENTER MULTI-TRACK SESSION MIXER ---
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG_CONCRETE).inner_margin(12.0))
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("STATION OVERRIDE")
                            .strong()
                            .color(SOLAR_OCHRE),
                    );
                    egui::ComboBox::from_id_salt("live_genre_combo")
                        .selected_text(self.live_genre.display_name())
                        .show_ui(ui, |ui| {
                            for &g in LiveGenre::ALL {
                                ui.selectable_value(&mut self.live_genre, g, g.display_name());
                            }
                        });
                    egui::ComboBox::from_id_salt("live_key_combo")
                        .width(88.0)
                        .selected_text(&self.live_key)
                        .show_ui(ui, |ui| {
                            for k in [
                                "F minor", "C minor", "A minor", "D minor", "E minor", "G minor",
                                "C major",
                            ] {
                                ui.selectable_value(&mut self.live_key, k.to_string(), k);
                            }
                        });
                    let jam_btn = egui::Button::new(
                        RichText::new("▶ Load Genre").strong().color(Color32::BLACK),
                    )
                    .fill(SOLAR_OCHRE);
                    if ui.add(jam_btn).clicked() {
                        self.jam_seed = self.jam_seed.wrapping_add(13);
                        let pattern =
                            generate_genre_session(self.live_genre, &self.live_key, self.jam_seed);
                        if let Err(err) = self.engine.load_pattern(&pattern, true) {
                            self.status_msg = format!("Genre load error: {err}");
                        } else {
                            self.selected_track_id = pattern.tracks.first().map(|t| t.name.clone());
                            self.selected_bar = 0;
                            self.status_msg = format!(
                                "Loaded {} in {} ({} BPM)",
                                self.live_genre.display_name(),
                                self.live_key,
                                pattern.bpm
                            );
                        }
                    }

                    ui.separator();
                    ui.label(RichText::new("Patch layer:").small().color(TEXT_MUTED));
                    for (label, role) in [
                        ("+ Drums", TrackRole::Drums),
                        ("+ Bass", TrackRole::Bass),
                        ("+ Chords", TrackRole::Chords),
                        ("+ Pad", TrackRole::Pad),
                        ("+ Arp", TrackRole::Arp),
                        ("+ Lead", TrackRole::Lead),
                        ("+ Dub Stab", TrackRole::DubStab),
                    ] {
                        if ui.button(label).clicked() {
                            self.jam_seed = self.jam_seed.wrapping_add(7);
                            match self.engine.add_genre_track(
                                self.live_genre,
                                role,
                                Some(&self.live_key),
                                self.jam_seed,
                                LaunchQuantize::Bar,
                            ) {
                                Ok(id) => {
                                    self.selected_track_id = Some(id.clone());
                                    self.status_msg = format!(
                                        "Queued {} track '{id}' ({}) for next bar.",
                                        self.live_genre.display_name(),
                                        self.live_key
                                    );
                                }
                                Err(err) => self.status_msg = format!("Add track error: {err}"),
                            }
                        }
                    }
                    if ui.button("+ Blank Synth").clicked() {
                        self.add_new_track(SynthPatch::SuperSaw, "synth");
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "MIXER CHANNELS ({} tracks · {} samples)",
                            snap.tracks.len(),
                            snap.samples.len()
                        ))
                        .small()
                        .color(TEXT_MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(&self.status_msg).small().color(PHOSPHOR_MINT));
                    });
                });
                ui.add_space(6.0);

                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        let sample_names: Vec<String> =
                            snap.samples.iter().map(|s| s.name.clone()).collect();
                        for track in &snap.tracks {
                            self.render_track_strip(ui, track, &sample_names);
                            ui.add_space(8.0);
                        }
                    });
                });
            });
    }
}

impl NullfunkApp {
    fn render_track_strip(
        &mut self,
        ui: &mut egui::Ui,
        track: &crate::engine::live::TrackSummary,
        sample_names: &[String],
    ) {
        let is_selected = self.selected_track_id.as_deref() == Some(track.id.as_str());
        let border = if is_selected {
            Stroke::new(1.5_f32, SOLAR_OCHRE)
        } else {
            Stroke::new(1.0_f32, Color32::from_rgb(0x42, 0x45, 0x3B))
        };

        egui::Frame::new()
            .fill(CARD_ANODIZED)
            .stroke(border)
            .corner_radius(CornerRadius::same(6))
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.set_width(210.0);

                // Header
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(
                            is_selected,
                            RichText::new(&track.name).strong().color(BONE_WHITE),
                        )
                        .clicked()
                    {
                        self.selected_track_id = Some(track.id.clone());
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("✕").clicked() {
                            let _ = self.engine.delete_track(&track.id);
                        }
                        ui.label(
                            RichText::new(format!("CH {}", track.channel + 1))
                                .small()
                                .color(TEXT_MUTED),
                        );
                    });
                });

                // Synth / Sampler Patch Selector
                let current_patch_label = match &track.patch {
                    SynthPatch::Drums => "Drums (909 Kit)".to_string(),
                    SynthPatch::AcidBass => "Acid Bass".to_string(),
                    SynthPatch::SuperSaw => "SuperSaw".to_string(),
                    SynthPatch::WarmPad => "Warm Pad".to_string(),
                    SynthPatch::ElectricPiano => "Electric Piano".to_string(),
                    SynthPatch::FmBell => "FM Bell".to_string(),
                    SynthPatch::Sampler { sample_name, .. } => format!("Sample: {sample_name}"),
                };
                egui::ComboBox::from_id_salt(format!("patch_{}", track.id))
                    .width(190.0)
                    .selected_text(current_patch_label)
                    .show_ui(ui, |ui| {
                        let choices = [
                            ("Drums (909 Kit)", SynthPatch::Drums),
                            ("Acid Bass", SynthPatch::AcidBass),
                            ("SuperSaw", SynthPatch::SuperSaw),
                            ("Warm Pad", SynthPatch::WarmPad),
                            ("Electric Piano", SynthPatch::ElectricPiano),
                            ("FM Bell", SynthPatch::FmBell),
                        ];
                        for (label, patch) in choices {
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
                        for sname in sample_names {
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

                ui.add_space(6.0);

                // Clip Launcher Slots
                ui.label(RichText::new("CLIPS").small().color(TEXT_MUTED));
                for clip in &track.clips {
                    let is_active = track.active_clip.as_deref() == Some(clip.id.as_str());
                    let is_queued = track.queued_clip.as_ref().and_then(|q| q.as_deref())
                        == Some(clip.id.as_str());
                    let fill = if is_active {
                        SOLAR_OCHRE
                    } else if is_queued {
                        PHOSPHOR_MINT
                    } else {
                        Color32::from_rgb(0x38, 0x3B, 0x32)
                    };
                    let txt_color = if is_active || is_queued {
                        Color32::BLACK
                    } else {
                        BONE_WHITE
                    };
                    let btn = egui::Button::new(
                        RichText::new(format!("▶ {} ({})", clip.id, clip.note_count))
                            .color(txt_color)
                            .strong(),
                    )
                    .fill(fill)
                    .min_size(Vec2::new(190.0, 26.0));
                    if ui.add(btn).clicked() {
                        let _ = self.engine.launch_clip(
                            &track.id,
                            Some(clip.id.clone()),
                            LaunchQuantize::Bar,
                        );
                    }
                }
                if ui
                    .add(
                        egui::Button::new(RichText::new("■ Stop Clip").small())
                            .min_size(Vec2::new(190.0, 22.0)),
                    )
                    .clicked()
                {
                    let _ = self
                        .engine
                        .launch_clip(&track.id, None, LaunchQuantize::Bar);
                }

                ui.add_space(6.0);
                ui.separator();

                // Mute / Solo
                ui.horizontal(|ui| {
                    let mute_btn =
                        egui::Button::new(RichText::new("M").strong().color(if track.mute {
                            Color32::BLACK
                        } else {
                            BONE_WHITE
                        }))
                        .fill(if track.mute {
                            TE_ORANGE
                        } else {
                            Color32::from_rgb(0x3A, 0x3D, 0x34)
                        })
                        .min_size(Vec2::new(42.0, 24.0));
                    if ui.add(mute_btn).clicked() {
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

                    let solo_btn =
                        egui::Button::new(RichText::new("S").strong().color(if track.solo {
                            Color32::BLACK
                        } else {
                            BONE_WHITE
                        }))
                        .fill(if track.solo {
                            PHOSPHOR_MINT
                        } else {
                            Color32::from_rgb(0x3A, 0x3D, 0x34)
                        })
                        .min_size(Vec2::new(42.0, 24.0));
                    if ui.add(solo_btn).clicked() {
                        let _ = self.engine.update_track(
                            &track.id,
                            None,
                            None,
                            None,
                            Some(!track.solo),
                            None,
                            None,
                            None,
                            None,
                            None,
                        );
                    }

                    if ui.button("Audition").clicked() {
                        let pitch = if matches!(track.patch, SynthPatch::Drums) {
                            36
                        } else if matches!(track.patch, SynthPatch::AcidBass) {
                            41
                        } else {
                            60
                        };
                        let _ = self.engine.trigger_note(&track.id, pitch, 115, 280);
                    }
                });

                ui.add_space(4.0);

                // Mixer & Filter Sliders
                let mut vol = track.volume;
                if ui
                    .add(egui::Slider::new(&mut vol, 0.0..=1.5).text("Vol"))
                    .changed()
                {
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

                let mut pan = track.pan;
                if ui
                    .add(egui::Slider::new(&mut pan, -1.0..=1.0).text("Pan"))
                    .changed()
                {
                    let _ = self.engine.update_track(
                        &track.id,
                        None,
                        Some(pan),
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                    );
                }

                let mut cutoff = track.filter_cutoff;
                if ui
                    .add(
                        egui::Slider::new(&mut cutoff, 80.0..=18_000.0)
                            .logarithmic(true)
                            .suffix(" Hz")
                            .text("Cutoff"),
                    )
                    .changed()
                {
                    let _ = self.engine.update_track(
                        &track.id,
                        None,
                        None,
                        None,
                        None,
                        Some(cutoff),
                        None,
                        None,
                        None,
                        None,
                    );
                }

                let mut reso = track.filter_resonance;
                if ui
                    .add(egui::Slider::new(&mut reso, 0.0..=0.92).text("Reso"))
                    .changed()
                {
                    let _ = self.engine.update_track(
                        &track.id,
                        None,
                        None,
                        None,
                        None,
                        None,
                        Some(reso),
                        None,
                        None,
                        None,
                    );
                }

                let mut delay = track.delay_send;
                if ui
                    .add(egui::Slider::new(&mut delay, 0.0..=0.85).text("Delay"))
                    .changed()
                {
                    let _ = self.engine.update_track(
                        &track.id,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        Some(delay),
                        None,
                        None,
                    );
                }

                // Multi-mode Filter & FX Rack (Mode, LFO Wobble, Drive, Bitcrush, Chorus, Reverb)
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Filter").small().color(TEXT_MUTED));
                    for fm in [
                        FilterMode::LowPass,
                        FilterMode::HighPass,
                        FilterMode::BandPass,
                        FilterMode::Notch,
                    ] {
                        if ui
                            .selectable_label(track.filter_mode == fm, fm.label())
                            .clicked()
                        {
                            let _ = self.engine.update_track_fx(
                                &track.id,
                                Some(fm),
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
                });

                let mut rev = track.reverb_send;
                if ui
                    .add(egui::Slider::new(&mut rev, 0.0..=0.90).text("Reverb"))
                    .changed()
                {
                    let _ = self.engine.update_track_fx(
                        &track.id,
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

                let mut drv = track.drive;
                if ui
                    .add(egui::Slider::new(&mut drv, 0.0..=1.0).text("Drive"))
                    .changed()
                {
                    let _ = self.engine.update_track_fx(
                        &track.id,
                        None,
                        None,
                        None,
                        Some(drv),
                        None,
                        None,
                        None,
                        None,
                    );
                }

                let mut crush = track.bitcrush;
                if ui
                    .add(egui::Slider::new(&mut crush, 0.0..=1.0).text("Crush"))
                    .changed()
                {
                    let _ = self.engine.update_track_fx(
                        &track.id,
                        None,
                        None,
                        None,
                        None,
                        Some(crush),
                        None,
                        None,
                        None,
                    );
                }

                let mut ch = track.chorus;
                if ui
                    .add(egui::Slider::new(&mut ch, 0.0..=1.0).text("Chorus"))
                    .changed()
                {
                    let _ = self.engine.update_track_fx(
                        &track.id,
                        None,
                        None,
                        None,
                        None,
                        None,
                        Some(ch),
                        None,
                        None,
                    );
                }

                let mut lfo_r = track.lfo_rate_hz;
                if ui
                    .add(
                        egui::Slider::new(&mut lfo_r, 0.0..=12.0)
                            .suffix(" Hz")
                            .text("Wobble"),
                    )
                    .changed()
                {
                    let depth = if lfo_r > 0.05 {
                        track.lfo_depth.max(0.65)
                    } else {
                        0.0
                    };
                    let _ = self.engine.update_track_fx(
                        &track.id,
                        None,
                        Some(lfo_r),
                        Some(depth),
                        None,
                        None,
                        None,
                        None,
                        None,
                    );
                }
            });
    }

    fn render_bottom_deck(
        &mut self,
        ui: &mut egui::Ui,
        snap: &crate::engine::live::SessionSnapshot,
    ) {
        let Some(track_id) = self.selected_track_id.clone() else {
            ui.label("Select a track above to edit its 16-step grid or play live pads.");
            return;
        };

        let is_drums = snap
            .tracks
            .iter()
            .find(|t| t.id == track_id)
            .map(|t| matches!(t.patch, SynthPatch::Drums))
            .unwrap_or(false);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("LIVE SEQUENCER & PADS — {track_id}"))
                    .strong()
                    .color(SOLAR_OCHRE),
            );
            ui.separator();
            ui.label(RichText::new("Bar:").color(TEXT_MUTED));
            for b in 0..snap.transport.bars.min(4) {
                if ui
                    .selectable_label(self.selected_bar == b, format!("{}", b + 1))
                    .clicked()
                {
                    self.selected_bar = b;
                }
            }
            ui.separator();
            ui.label(RichText::new("Live Jam Keys:").color(TEXT_MUTED));
            let jam_notes: &[(&str, u8)] = if is_drums {
                &[
                    ("Kick", 36),
                    ("Rim", 37),
                    ("Snare", 38),
                    ("Clap", 39),
                    ("CHat", 42),
                    ("OHat", 46),
                ]
            } else {
                &[
                    ("F", 53),
                    ("G", 55),
                    ("Ab", 56),
                    ("Bb", 58),
                    ("C", 60),
                    ("Db", 61),
                    ("Eb", 63),
                    ("F+", 65),
                ]
            };
            for &(label, pitch) in jam_notes {
                if ui.button(label).clicked() {
                    let _ = self.engine.trigger_note(&track_id, pitch, 112, 260);
                }
            }
        });

        ui.add_space(6.0);

        // Clickable 16-step live grid for selected track & bar
        let rows: Vec<(&str, u8)> = if is_drums {
            vec![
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
                ("F4 / 65", 65),
                ("C3 / 48", 48),
                ("F2 / 41", 41),
            ]
        };

        let bar_offset = u16::from(self.selected_bar) * 16;
        let cur_step = snap.transport.current_step;

        // Copy clip notes in microseconds and release lock BEFORE drawing UI widgets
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
                        [74.0, 22.0],
                        egui::Label::new(RichText::new(row_label).small().monospace()),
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
                            Color32::from_rgb(0x36, 0x39, 0x30)
                        } else {
                            Color32::from_rgb(0x26, 0x28, 0x22)
                        };
                        let cell = egui::Button::new("")
                            .fill(fill)
                            .min_size(Vec2::new(34.0, 20.0));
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
                    velocity: 112,
                    duration_steps: 1,
                });
            }
        }
    }
}
