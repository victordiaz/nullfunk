//! Native Ableton Live-inspired GUI for Taktwerk built with `eframe` / `egui`.
//! Features: live transport & 16-step playhead, AI composer bar (Offline SLM / Gemini + Tavily),
//! multi-track session mixer (clips, mute/solo, volume, pan, resonant filter, dub delay),
//! interactive 16-step live grid editor, and playable synth/sample pads.

use anyhow::{Result, anyhow};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use crate::engine::generator::{LiveGenre, TrackRole, generate_genre_session};
use crate::engine::live::{
    Clip, DelayDivision, FilterMode, LaunchQuantize, LiveEngine, SynthPatch,
};
use crate::engine::midi;
use crate::engine::midi_in::MidiController;
use crate::engine::synth;
use crate::integrations::tavily;
use crate::llm::{self, Backend};
use crate::schema::{MusicPattern, NoteEvent};

const BG_DARK: Color32 = Color32::from_rgb(11, 12, 14);
const PANEL_BG: Color32 = Color32::from_rgb(20, 23, 28);
const CARD_BG: Color32 = Color32::from_rgb(26, 30, 38);
const ACCENT_LIME: Color32 = Color32::from_rgb(184, 255, 0);
const ACCENT_CYAN: Color32 = Color32::from_rgb(0, 229, 255);
const ACCENT_RED: Color32 = Color32::from_rgb(255, 77, 109);
const TEXT_MUTED: Color32 = Color32::from_rgb(140, 149, 166);

enum AiEvent {
    Success(MusicPattern),
    Error(String),
}

pub fn run_gui(
    initial_style: &str,
    virtual_midi: bool,
    midi_port: Option<&str>,
    rt_handle: tokio::runtime::Handle,
) -> Result<()> {
    let engine = LiveEngine::start(true);
    let mut midi = MidiController::new();

    let preset = MusicPattern::demo_preset(initial_style);
    engine.load_pattern(&preset, false)?;

    let midi_label = if let Some(port) = midi_port {
        match midi.connect_port(port, Arc::clone(&engine.state)) {
            Ok(name) => format!("MIDI: {name}"),
            Err(err) => format!("MIDI err: {err}"),
        }
    } else if virtual_midi {
        match midi.create_virtual_port("Techno-Oligarchs Live", Arc::clone(&engine.state)) {
            Ok(name) => format!("MIDI: {name}"),
            Err(err) => format!("MIDI err: {err}"),
        }
    } else {
        "MIDI: off (pass --virtual-midi)".to_string()
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("TAKTWERK — Offline AI Live DAW")
            .with_inner_size([1240.0, 820.0])
            .with_min_inner_size([920.0, 640.0]),
        ..Default::default()
    };

    let selected_track = preset.tracks.first().map(|t| t.name.clone());
    let app = TaktwerkApp::new(engine, midi, midi_label, selected_track, rt_handle);

    eframe::run_native(
        "TAKTWERK",
        options,
        Box::new(move |cc| {
            apply_studio_theme(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
    .map_err(|err| anyhow!("failed to launch Taktwerk GUI: {err}"))
}

fn apply_studio_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_DARK;
    visuals.panel_fill = BG_DARK;
    visuals.extreme_bg_color = Color32::from_rgb(15, 17, 21);
    visuals.widgets.noninteractive.bg_fill = PANEL_BG;
    visuals.widgets.inactive.bg_fill = CARD_BG;
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(38, 44, 56);
    visuals.widgets.active.bg_fill = Color32::from_rgb(48, 56, 70);
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(184, 255, 0, 50);
    visuals.selection.stroke = Stroke::new(1.5_f32, ACCENT_LIME);
    ctx.set_visuals(visuals);
}

struct TaktwerkApp {
    engine: LiveEngine,
    _midi: MidiController,
    midi_label: String,
    selected_track_id: Option<String>,
    selected_bar: u8,
    live_genre: LiveGenre,
    live_key: String,
    jam_seed: u64,
    prompt_input: String,
    ai_backend: Backend,
    use_tavily: bool,
    generating: bool,
    status_msg: String,
    rt_handle: tokio::runtime::Handle,
    ai_tx: mpsc::Sender<AiEvent>,
    ai_rx: mpsc::Receiver<AiEvent>,
    new_track_counter: usize,
}

impl TaktwerkApp {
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
            prompt_input: "Dark Berlin warehouse techno, 134 BPM, F minor, driving acid bass"
                .to_string(),
            ai_backend: Backend::Gemini,
            use_tavily: false,
            generating: false,
            status_msg: "Ready — press PLAY or click clips/pads to jam live.".to_string(),
            rt_handle,
            ai_tx,
            ai_rx,
            new_track_counter: 1,
        }
    }

    fn trigger_ai_generate(&mut self) {
        if self.generating {
            return;
        }
        let prompt = self.prompt_input.trim().to_string();
        if prompt.is_empty() {
            self.status_msg = "Enter a musical prompt first.".to_string();
            return;
        }
        self.generating = true;
        self.status_msg = format!(
            "Composing with {:?}{}...",
            self.ai_backend,
            if self.use_tavily { " + Tavily" } else { "" }
        );
        let backend = self.ai_backend;
        let use_tavily = self.use_tavily;
        let tx = self.ai_tx.clone();

        self.rt_handle.spawn(async move {
            let full_prompt = if use_tavily {
                match tavily::research_style(&prompt).await {
                    Ok(brief) => {
                        let ctx = tavily::format_context(&brief);
                        format!("{prompt}\n\nStyle theory context:\n{ctx}")
                    }
                    Err(err) => {
                        let _ = tx.send(AiEvent::Error(format!("Tavily error: {err}")));
                        return;
                    }
                }
            } else {
                prompt
            };

            let res = match backend {
                Backend::Offline => llm::generate_offline(&full_prompt).await,
                Backend::Gemini => llm::generate_gemini(&full_prompt).await,
            };
            match res {
                Ok(pattern) => {
                    let _ = tx.send(AiEvent::Success(pattern));
                }
                Err(err) => {
                    let _ = tx.send(AiEvent::Error(format!("{err}")));
                }
            }
        });
    }

    fn export_live_session(&mut self) {
        match self.engine.export_pattern() {
            Ok(pattern) => {
                let prefix = Path::new("output/taktwerk_live");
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
                            "Exported output/taktwerk_live.{json,mid,wav}".to_string();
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

impl eframe::App for TaktwerkApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Poll async AI generation completions
        while let Ok(ev) = self.ai_rx.try_recv() {
            self.generating = false;
            match ev {
                AiEvent::Success(pattern) => {
                    let title = pattern.title.clone();
                    let bpm = pattern.bpm;
                    let key = pattern.key.clone();
                    if let Err(err) = self.engine.load_pattern(&pattern, true) {
                        self.status_msg = format!("Failed to load generated pattern: {err}");
                    } else {
                        self.selected_track_id = pattern.tracks.first().map(|t| t.name.clone());
                        self.selected_bar = 0;
                        self.status_msg = format!("Loaded live: '{title}' ({bpm} BPM, {key})");
                    }
                }
                AiEvent::Error(err) => {
                    self.status_msg = format!("AI error: {err}");
                }
            }
        }

        let Ok(snap) = self.engine.snapshot() else {
            return;
        };

        if snap.transport.playing || self.generating {
            ctx.request_repaint_after(Duration::from_millis(33));
        }

        // --- TOP TRANSPORT & AI BAR ---
        egui::TopBottomPanel::top("transport_bar")
            .frame(egui::Frame::new().fill(PANEL_BG).inner_margin(10.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("TAKTWERK")
                            .strong()
                            .size(20.0)
                            .color(ACCENT_LIME),
                    );
                    ui.separator();

                    let play_label = if snap.transport.playing {
                        "■ STOP"
                    } else {
                        "▶ PLAY"
                    };
                    let play_btn = egui::Button::new(
                        RichText::new(play_label)
                            .strong()
                            .size(14.0)
                            .color(Color32::BLACK),
                    )
                    .fill(if snap.transport.playing {
                        ACCENT_RED
                    } else {
                        ACCENT_LIME
                    })
                    .min_size(Vec2::new(86.0, 30.0));
                    if ui.add(play_btn).clicked() {
                        let _ = self.engine.set_playing(!snap.transport.playing);
                    }

                    let mut bpm = snap.transport.bpm;
                    ui.label(RichText::new("BPM").color(TEXT_MUTED));
                    if ui
                        .add(
                            egui::DragValue::new(&mut bpm)
                                .range(40.0..=240.0)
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
                    let bar_num = snap.transport.current_bar + 1;
                    let step_in_bar = (snap.transport.current_step
                        % u16::from(snap.transport.steps_per_bar.max(1)))
                        + 1;
                    ui.monospace(
                        RichText::new(format!(
                            "BAR {bar_num:02} · STEP {step_in_bar:02} · VOICES {:02}",
                            snap.active_voices
                        ))
                        .color(ACCENT_CYAN),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Export .mid/.wav").clicked() {
                            self.export_live_session();
                        }
                        for (label, style) in [
                            ("Synthwave", "synthwave"),
                            ("Lo-Fi", "lofi-hiphop"),
                            ("Berlin Techno", "berlin-techno"),
                        ] {
                            if ui.button(label).clicked() {
                                let p = MusicPattern::demo_preset(style);
                                let _ = self.engine.load_pattern(&p, true);
                                self.selected_track_id = p.tracks.first().map(|t| t.name.clone());
                                self.selected_bar = 0;
                                self.status_msg = format!("Loaded preset: {}", p.title);
                            }
                        }
                    });
                });

                ui.add_space(6.0);

                // Animated 16-step LED playhead bar
                ui.horizontal(|ui| {
                    let spb = u16::from(snap.transport.steps_per_bar.max(4));
                    let cur = snap.transport.current_step % spb;
                    for s in 0..spb {
                        let is_cur = snap.transport.playing && s == cur;
                        let is_beat = s.is_multiple_of(4);
                        let color = if is_cur {
                            ACCENT_LIME
                        } else if is_beat {
                            Color32::from_rgb(54, 62, 76)
                        } else {
                            Color32::from_rgb(30, 34, 42)
                        };
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::new(26.0, 10.0), egui::Sense::hover());
                        ui.painter().rect_filled(rect, CornerRadius::same(2), color);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} · {} · audio={}",
                                snap.title,
                                self.midi_label,
                                if snap.audio_active { "ON" } else { "OFF" }
                            ))
                            .small()
                            .color(TEXT_MUTED),
                        );
                    });
                });

                ui.add_space(6.0);

                // AI Live Composer Bar
                ui.horizontal(|ui| {
                    ui.label(RichText::new("AI PROMPT").strong().color(ACCENT_LIME));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.prompt_input)
                            .desired_width(480.0)
                            .hint_text("Describe style, BPM, key, groove..."),
                    );
                    egui::ComboBox::from_id_salt("ai_backend_combo")
                        .selected_text(match self.ai_backend {
                            Backend::Offline => "Offline SLM",
                            Backend::Gemini => "Gemini",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.ai_backend,
                                Backend::Offline,
                                "Offline SLM (llama-server)",
                            );
                            ui.selectable_value(&mut self.ai_backend, Backend::Gemini, "Gemini");
                        });
                    ui.checkbox(&mut self.use_tavily, "Tavily Theory");
                    let gen_btn = egui::Button::new(if self.generating {
                        "Generating..."
                    } else {
                        "⚡ Generate Live"
                    });
                    if ui.add_enabled(!self.generating, gen_btn).clicked() {
                        self.trigger_ai_generate();
                    }
                });

                ui.add_space(4.0);

                // Master Bus FX Strip (DJ Filter, Delay, Reverb, Drive)
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("MASTER FX").strong().color(ACCENT_CYAN));
                    let m = &snap.master_fx;
                    let mut m_mode = m.filter_mode;
                    egui::ComboBox::from_id_salt("master_filter_mode")
                        .width(64.0)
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
                            egui::Slider::new(&mut m_cut, 50.0..=18_000.0)
                                .logarithmic(true)
                                .text("DJ Cut"),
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

                    let mut d_mix = m.delay_mix;
                    if ui
                        .add(egui::Slider::new(&mut d_mix, 0.0..=1.0).text("Delay"))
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
                        .width(56.0)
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
                        .add(egui::Slider::new(&mut r_mix, 0.0..=1.0).text("Reverb"))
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

                    let mut m_drv = m.drive;
                    if ui
                        .add(egui::Slider::new(&mut m_drv, 0.0..=1.0).text("Drive"))
                        .changed()
                    {
                        let _ = self.engine.set_master_fx(
                            None,
                            Some(m_drv),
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

        // --- BOTTOM STEP SEQUENCER & LIVE JAM PADS ---
        egui::TopBottomPanel::bottom("jam_deck")
            .resizable(true)
            .default_height(250.0)
            .frame(egui::Frame::new().fill(PANEL_BG).inner_margin(10.0))
            .show(ctx, |ui| {
                self.render_bottom_deck(ui, &snap);
            });

        // --- CENTER ABLETON-STYLE SESSION MIXER ---
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG_DARK).inner_margin(12.0))
            .show(ctx, |ui| {
                // LIVE GENRE MODE: Instant on-the-fly genre jam & single-track layer builder
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("LIVE GENRE MODE").strong().color(ACCENT_LIME));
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
                        RichText::new("▶ New Genre Jam")
                            .strong()
                            .color(Color32::BLACK),
                    )
                    .fill(ACCENT_LIME);
                    if ui.add(jam_btn).clicked() {
                        self.jam_seed = self.jam_seed.wrapping_add(13);
                        let pattern =
                            generate_genre_session(self.live_genre, &self.live_key, self.jam_seed);
                        if let Err(err) = self.engine.load_pattern(&pattern, true) {
                            self.status_msg = format!("Genre jam error: {err}");
                        } else {
                            self.selected_track_id = pattern.tracks.first().map(|t| t.name.clone());
                            self.selected_bar = 0;
                            self.status_msg = format!(
                                "Live {} jam in {} ({} BPM)",
                                self.live_genre.display_name(),
                                self.live_key,
                                pattern.bpm
                            );
                        }
                    }

                    ui.separator();
                    ui.label(RichText::new("Add on the fly:").small().color(TEXT_MUTED));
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
                            "SESSION VIEW ({} tracks · {} samples loaded)",
                            snap.tracks.len(),
                            snap.samples.len()
                        ))
                        .small()
                        .color(TEXT_MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(&self.status_msg).small().color(ACCENT_CYAN));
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

impl TaktwerkApp {
    fn render_track_strip(
        &mut self,
        ui: &mut egui::Ui,
        track: &crate::engine::live::TrackSummary,
        sample_names: &[String],
    ) {
        let is_selected = self.selected_track_id.as_deref() == Some(track.id.as_str());
        let border = if is_selected {
            Stroke::new(1.5_f32, ACCENT_LIME)
        } else {
            Stroke::new(1.0_f32, Color32::from_rgb(40, 46, 58))
        };

        egui::Frame::new()
            .fill(CARD_BG)
            .stroke(border)
            .corner_radius(CornerRadius::same(8))
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.set_width(210.0);

                // Header
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(
                            is_selected,
                            RichText::new(&track.name).strong().color(Color32::WHITE),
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
                        ACCENT_LIME
                    } else if is_queued {
                        ACCENT_CYAN
                    } else {
                        Color32::from_rgb(38, 43, 54)
                    };
                    let txt_color = if is_active || is_queued {
                        Color32::BLACK
                    } else {
                        Color32::WHITE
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
                            Color32::WHITE
                        }))
                        .fill(if track.mute {
                            ACCENT_RED
                        } else {
                            Color32::from_rgb(42, 47, 58)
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
                            Color32::WHITE
                        }))
                        .fill(if track.solo {
                            ACCENT_CYAN
                        } else {
                            Color32::from_rgb(42, 47, 58)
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
                    .color(ACCENT_LIME),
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
                            Color32::WHITE
                        } else if has_note {
                            ACCENT_LIME
                        } else if is_playhead {
                            Color32::from_rgb(56, 70, 90)
                        } else if s.is_multiple_of(4) {
                            Color32::from_rgb(36, 41, 52)
                        } else {
                            Color32::from_rgb(24, 28, 35)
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
