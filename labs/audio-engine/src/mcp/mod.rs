//! Model Context Protocol (MCP) stdio server (JSON-RPC 2.0) for controlling the
//! Ableton Live-inspired real-time audio engine from any AI model or MCP client.

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

use crate::engine::generator::{LiveGenre, TrackRole, frequency_for_genre, generate_genre_session};
use crate::engine::live::{
    Clip, DelayDivision, FilterMode, LaunchQuantize, LiveEngine, SynthPatch,
};
use crate::engine::midi;
use crate::engine::midi_in::MidiController;
use crate::engine::synth;
use crate::integrations::{f13, tavily};
use crate::llm::{self, Backend};
use crate::schema::{DjDirective, MusicPattern, NoteEvent, VALID_TRACK_ROLES};

pub struct McpServer {
    engine: LiveEngine,
    midi: MidiController,
}

impl McpServer {
    pub fn new(
        enable_audio: bool,
        virtual_midi: bool,
        midi_port: Option<&str>,
        initial_preset: Option<&str>,
    ) -> Self {
        let engine = LiveEngine::start(enable_audio);
        let mut midi = MidiController::new();

        if let Some(style) = initial_preset {
            let pattern = MusicPattern::demo_preset(style);
            if let Err(err) = engine.load_pattern(&pattern, false) {
                eprintln!("[mcp] Failed to load initial preset '{style}': {err}");
            }
        }

        if let Some(port) = midi_port {
            match midi.connect_port(port, Arc::clone(&engine.state)) {
                Ok(name) => eprintln!("[mcp] Connected MIDI input port: {name}"),
                Err(err) => eprintln!("[mcp] Failed to connect MIDI port '{port}': {err}"),
            }
        } else if virtual_midi {
            match midi.create_virtual_port("Techno-Oligarchs Live", Arc::clone(&engine.state)) {
                Ok(name) => eprintln!("[mcp] Created virtual MIDI input: {name}"),
                Err(err) => eprintln!("[mcp] Failed to create virtual MIDI port: {err}"),
            }
        }

        Self { engine, midi }
    }

    /// Run the newline-delimited JSON-RPC 2.0 MCP loop on stdin/stdout.
    pub async fn run_stdio(&mut self) -> Result<()> {
        eprintln!(
            "[mcp] techno-oligarchs-live MCP server ready (audio_active={}). Waiting for JSON-RPC on stdin...",
            self.engine.audio_active()
        );

        let stdin = tokio::io::stdin();
        let mut stdout = tokio::io::stdout();
        let mut lines = BufReader::new(stdin).lines();

        while let Some(line) = lines.next_line().await? {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let req: Value = match serde_json::from_str(trimmed) {
                Ok(v) => v,
                Err(err) => {
                    let resp = json!({
                        "jsonrpc": "2.0",
                        "id": Value::Null,
                        "error": {
                            "code": -32700,
                            "message": format!("Parse error: {err}")
                        }
                    });
                    write_json_line(&mut stdout, &resp).await?;
                    continue;
                }
            };

            if let Some(resp) = self.handle_request(req).await {
                write_json_line(&mut stdout, &resp).await?;
            }
        }

        Ok(())
    }

    /// Handle a single JSON-RPC 2.0 request. Returns `None` for notifications (no `id`).
    pub async fn handle_request(&mut self, req: Value) -> Option<Value> {
        let id = req.get("id").cloned();
        let method = req.get("method").and_then(Value::as_str).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

        // JSON-RPC notifications have no "id" and must not receive a response.
        if id.is_none() || method.starts_with("notifications/") {
            return None;
        }
        let id = id.unwrap_or(Value::Null);

        match method {
            "initialize" => {
                let requested_version = params
                    .get("protocolVersion")
                    .and_then(Value::as_str)
                    .unwrap_or("2024-11-05");
                Some(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "protocolVersion": requested_version,
                        "capabilities": {
                            "tools": {
                                "listChanged": false
                            }
                        },
                        "serverInfo": {
                            "name": "nullfunk-audio-engine",
                            "version": env!("CARGO_PKG_VERSION")
                        }
                    }
                }))
            }
            "ping" => Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {}
            })),
            "tools/list" => Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "tools": tool_definitions()
                }
            })),
            "tools/call" => {
                let tool_name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));

                match self.dispatch_tool(tool_name, args).await {
                    Ok(payload) => Some(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [
                                {
                                    "type": "text",
                                    "text": serde_json::to_string_pretty(&payload).unwrap_or_else(|_| payload.to_string())
                                }
                            ],
                            "isError": false
                        }
                    })),
                    Err(err) => Some(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [
                                {
                                    "type": "text",
                                    "text": format!("Error: {err}")
                                }
                            ],
                            "isError": true
                        }
                    })),
                }
            }
            _ => Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {
                    "code": -32601,
                    "message": format!("Method not found: {method}")
                }
            })),
        }
    }

    async fn dispatch_tool(&mut self, name: &str, args: Value) -> Result<Value> {
        match name {
            "get_session_state" => {
                let snap = self.engine.snapshot()?;
                let midi = self.midi.status();
                Ok(json!({
                    "session": snap,
                    "midi": midi
                }))
            }
            "transport" => {
                let action = req_str(&args, "action")?;
                match action {
                    "play" => {
                        self.engine.set_playing(true)?;
                        Ok(json!({ "status": "playing" }))
                    }
                    "stop" => {
                        self.engine.set_playing(false)?;
                        Ok(json!({ "status": "stopped" }))
                    }
                    "set_bpm" => {
                        let bpm = req_f32(&args, "bpm")?;
                        let applied = self.engine.set_bpm(bpm)?;
                        Ok(json!({ "bpm": applied }))
                    }
                    "set_swing" => {
                        let swing = req_f32(&args, "swing")?;
                        let applied = self.engine.set_swing(swing)?;
                        Ok(json!({ "swing": applied }))
                    }
                    other => bail!(
                        "unknown transport action '{other}' (expected play, stop, set_bpm, set_swing)"
                    ),
                }
            }
            "load_preset" => {
                let style = args
                    .get("style")
                    .and_then(Value::as_str)
                    .unwrap_or("berlin-techno");
                let play = args.get("play").and_then(Value::as_bool).unwrap_or(true);
                let pattern = MusicPattern::demo_preset(style);
                self.engine.load_pattern(&pattern, play)?;
                Ok(json!({
                    "loaded": pattern.title,
                    "style": pattern.style,
                    "bpm": pattern.bpm,
                    "key": pattern.key,
                    "tracks": pattern.tracks.len(),
                    "playing": play
                }))
            }
            "generate_genre_jam" => {
                let genre_str = args
                    .get("genre")
                    .and_then(Value::as_str)
                    .unwrap_or("berlin-techno");
                let key = args.get("key").and_then(Value::as_str).unwrap_or("F minor");
                let seed = args.get("seed").and_then(Value::as_u64).unwrap_or(1);
                let play = args.get("play").and_then(Value::as_bool).unwrap_or(true);
                let genre = LiveGenre::parse(genre_str);
                let pattern = generate_genre_session(genre, key, seed);
                self.engine.load_pattern(&pattern, play)?;
                Ok(json!({
                    "loaded": pattern.title,
                    "genre": genre.as_str(),
                    "bpm": pattern.bpm,
                    "key": pattern.key,
                    "tracks": pattern.tracks.len(),
                    "playing": play
                }))
            }
            "add_genre_track" => {
                let genre_str = args
                    .get("genre")
                    .and_then(Value::as_str)
                    .unwrap_or("berlin-techno");
                let role_str = args.get("role").and_then(Value::as_str).unwrap_or("arp");
                let key = args.get("key").and_then(Value::as_str);
                let seed = args.get("seed").and_then(Value::as_u64).unwrap_or(7);
                let quantize = match args
                    .get("quantize")
                    .and_then(Value::as_str)
                    .unwrap_or("bar")
                {
                    "immediate" => LaunchQuantize::Immediate,
                    _ => LaunchQuantize::Bar,
                };
                let genre = LiveGenre::parse(genre_str);
                let role = TrackRole::parse(role_str);
                let track_id = self
                    .engine
                    .add_genre_track(genre, role, key, seed, quantize)?;
                Ok(json!({
                    "added_track": track_id,
                    "genre": genre.as_str(),
                    "role": role,
                    "quantize": quantize
                }))
            }
            "load_pattern" => {
                let pattern_val = args
                    .get("pattern")
                    .cloned()
                    .ok_or_else(|| anyhow!("missing 'pattern' object"))?;
                let play = args.get("play").and_then(Value::as_bool).unwrap_or(true);
                let pattern: MusicPattern =
                    serde_json::from_value(pattern_val).context("invalid MusicPattern object")?;
                self.engine.load_pattern(&pattern, play)?;
                Ok(json!({
                    "loaded": pattern.title,
                    "bpm": pattern.bpm,
                    "tracks": pattern.tracks.len(),
                    "playing": play
                }))
            }
            "generate_live" => {
                let prompt = req_str(&args, "prompt")?;
                let backend = match args
                    .get("backend")
                    .and_then(Value::as_str)
                    .unwrap_or("offline")
                {
                    "gemini" => Backend::Gemini,
                    _ => Backend::Offline,
                };
                let research = args
                    .get("research")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let play = args.get("play").and_then(Value::as_bool).unwrap_or(true);

                let full_prompt = if research {
                    let brief = tavily::research_style(prompt).await?;
                    let context = tavily::format_context(&brief);
                    format!("{prompt}\n\nStyle theory context:\n{context}")
                } else {
                    prompt.to_string()
                };

                let pattern = match backend {
                    Backend::Offline => llm::generate_offline(&full_prompt).await?,
                    Backend::Gemini => llm::generate_gemini(&full_prompt).await?,
                };
                self.engine.load_pattern(&pattern, play)?;
                Ok(json!({
                    "generated": pattern.title,
                    "style": pattern.style,
                    "bpm": pattern.bpm,
                    "key": pattern.key,
                    "tracks": pattern.tracks.len(),
                    "researched_with_tavily": research,
                    "playing": play
                }))
            }
            "research_style" => {
                let style = req_str(&args, "style")?;
                let brief = tavily::research_style(style).await?;
                let formatted = tavily::format_context(&brief);
                Ok(json!({
                    "style": style,
                    "summary": brief.answer,
                    "brief": formatted
                }))
            }
            "generate_cover_art" => {
                let prompt = req_str(&args, "prompt")?;
                let out_str = args
                    .get("out")
                    .and_then(Value::as_str)
                    .unwrap_or("output/cover");
                let stem = sanitize_out_stem(out_str)?;
                let (bytes, raw_ext) = f13::generate_cover_art(prompt).await?;
                let ext = match raw_ext {
                    "svg" | "png" | "jpg" | "jpeg" | "webp" => raw_ext,
                    _ => "bin",
                };
                let final_path = write_output_file(&stem, ext, &bytes)?;
                Ok(json!({
                    "saved": final_path.display().to_string(),
                    "format": ext,
                    "bytes": bytes.len()
                }))
            }
            "create_track" => {
                let id = req_str(&args, "id")?.to_string();
                let name = args
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or(&id)
                    .to_string();
                let channel = args
                    .get("channel")
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
                    .min(15) as u8;
                let patch = parse_patch_from_args(&args)?;
                self.engine
                    .create_track(id.clone(), name.clone(), channel, patch.clone())?;
                Ok(json!({
                    "created_track": id,
                    "name": name,
                    "channel": channel,
                    "patch": patch
                }))
            }
            "update_track" => {
                let id = req_str(&args, "id")?;
                let volume = args.get("volume").and_then(Value::as_f64).map(|v| v as f32);
                let pan = args.get("pan").and_then(Value::as_f64).map(|v| v as f32);
                let mute = args.get("mute").and_then(Value::as_bool);
                let solo = args.get("solo").and_then(Value::as_bool);
                let filter_cutoff = args
                    .get("filter_cutoff")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let filter_resonance = args
                    .get("filter_resonance")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let delay_send = args
                    .get("delay_send")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let patch = if args.get("patch").is_some() {
                    Some(parse_patch_from_args(&args)?)
                } else {
                    None
                };
                let drum_kit_entry = if let Some(map_obj) = args.get("drum_sample_map") {
                    let pitch = map_obj
                        .get("pitch")
                        .and_then(Value::as_u64)
                        .ok_or_else(|| anyhow!("drum_sample_map requires 'pitch'"))?
                        .min(127) as u8;
                    let sample = map_obj
                        .get("sample_name")
                        .and_then(Value::as_str)
                        .ok_or_else(|| anyhow!("drum_sample_map requires 'sample_name'"))?
                        .to_string();
                    Some((pitch, sample))
                } else {
                    None
                };

                self.engine.update_track(
                    id,
                    volume,
                    pan,
                    mute,
                    solo,
                    filter_cutoff,
                    filter_resonance,
                    delay_send,
                    patch,
                    drum_kit_entry,
                )?;

                let filter_mode = args
                    .get("filter_mode")
                    .and_then(Value::as_str)
                    .map(FilterMode::parse);
                let lfo_rate_hz = args
                    .get("lfo_rate_hz")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let lfo_depth = args
                    .get("lfo_depth")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let drive = args.get("drive").and_then(Value::as_f64).map(|v| v as f32);
                let bitcrush = args
                    .get("bitcrush")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let chorus = args.get("chorus").and_then(Value::as_f64).map(|v| v as f32);
                let reverb_send = args
                    .get("reverb_send")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let sidechain_amount = args
                    .get("sidechain_amount")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);

                if filter_mode.is_some()
                    || lfo_rate_hz.is_some()
                    || lfo_depth.is_some()
                    || drive.is_some()
                    || bitcrush.is_some()
                    || chorus.is_some()
                    || reverb_send.is_some()
                    || sidechain_amount.is_some()
                {
                    self.engine.update_track_fx(
                        id,
                        filter_mode,
                        lfo_rate_hz,
                        lfo_depth,
                        drive,
                        bitcrush,
                        chorus,
                        reverb_send,
                        sidechain_amount,
                    )?;
                }
                Ok(json!({ "updated_track": id }))
            }
            "set_master_fx" => {
                let volume = args
                    .get("master_volume")
                    .or_else(|| args.get("volume"))
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let drive = args
                    .get("master_drive")
                    .or_else(|| args.get("drive"))
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let filter_mode = args
                    .get("filter_mode")
                    .and_then(Value::as_str)
                    .map(FilterMode::parse);
                let filter_cutoff = args
                    .get("filter_cutoff")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let filter_resonance = args
                    .get("filter_resonance")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let delay_mix = args
                    .get("delay_mix")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let delay_feedback = args
                    .get("delay_feedback")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let delay_division = args
                    .get("delay_division")
                    .and_then(Value::as_str)
                    .map(DelayDivision::parse);
                let reverb_mix = args
                    .get("reverb_mix")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let reverb_decay = args
                    .get("reverb_decay")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);

                let applied = self.engine.set_master_fx(
                    volume,
                    drive,
                    filter_mode,
                    filter_cutoff,
                    filter_resonance,
                    delay_mix,
                    delay_feedback,
                    delay_division,
                    reverb_mix,
                    reverb_decay,
                )?;
                Ok(json!({ "master_fx": applied }))
            }
            "delete_track" => {
                let id = req_str(&args, "id")?;
                self.engine.delete_track(id)?;
                Ok(json!({ "deleted_track": id }))
            }
            "create_clip" => {
                let track_id = req_str(&args, "track_id")?;
                let clip_id = req_str(&args, "clip_id")?.to_string();
                let clip_name = args
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or(&clip_id)
                    .to_string();
                let bars = args
                    .get("bars")
                    .and_then(Value::as_u64)
                    .unwrap_or(1)
                    .clamp(1, 16) as u8;
                let steps_per_bar = args
                    .get("steps_per_bar")
                    .and_then(Value::as_u64)
                    .unwrap_or(16)
                    .clamp(4, 32) as u8;
                let notes_val = args
                    .get("notes")
                    .cloned()
                    .ok_or_else(|| anyhow!("missing 'notes' array"))?;
                let notes: Vec<NoteEvent> =
                    serde_json::from_value(notes_val).context("invalid 'notes' array")?;

                let launch = match args.get("launch").and_then(Value::as_str) {
                    Some("immediate") => Some(LaunchQuantize::Immediate),
                    Some("bar") => Some(LaunchQuantize::Bar),
                    _ => None,
                };
                let note_count = notes.len();
                self.engine.upsert_clip(
                    track_id,
                    Clip {
                        id: clip_id.clone(),
                        name: clip_name,
                        bars,
                        steps_per_bar,
                        notes,
                    },
                    launch,
                )?;
                Ok(json!({
                    "track_id": track_id,
                    "clip_id": clip_id,
                    "note_count": note_count,
                    "launch": launch
                }))
            }
            "launch_clip" => {
                let track_id = req_str(&args, "track_id")?;
                let clip_id = args
                    .get("clip_id")
                    .and_then(Value::as_str)
                    .map(ToString::to_string);
                let quantize = match args
                    .get("quantize")
                    .and_then(Value::as_str)
                    .unwrap_or("bar")
                {
                    "immediate" => LaunchQuantize::Immediate,
                    _ => LaunchQuantize::Bar,
                };
                self.engine
                    .launch_clip(track_id, clip_id.clone(), quantize)?;
                Ok(json!({
                    "track_id": track_id,
                    "clip_id": clip_id,
                    "quantize": quantize
                }))
            }
            "trigger_note" => {
                let track_id = req_str(&args, "track_id")?;
                let pitch = args
                    .get("pitch")
                    .and_then(Value::as_u64)
                    .ok_or_else(|| anyhow!("missing 'pitch' (0..=127)"))?
                    .min(127) as u8;
                let velocity = args
                    .get("velocity")
                    .and_then(Value::as_u64)
                    .unwrap_or(108)
                    .clamp(1, 127) as u8;
                let duration_ms = args
                    .get("duration_ms")
                    .and_then(Value::as_u64)
                    .unwrap_or(250)
                    .clamp(20, 10_000) as u32;
                self.engine
                    .trigger_note(track_id, pitch, velocity, duration_ms)?;
                Ok(json!({
                    "triggered": true,
                    "track_id": track_id,
                    "pitch": pitch,
                    "velocity": velocity,
                    "duration_ms": duration_ms
                }))
            }
            "load_sample" => {
                let name = req_str(&args, "name")?;
                let raw_path = req_str(&args, "path")?;
                let path = sanitize_sample_path(Path::new(raw_path))?;
                let root_pitch = args
                    .get("root_pitch")
                    .and_then(Value::as_u64)
                    .unwrap_or(60)
                    .min(127) as u8;
                let info = self.engine.load_sample(name, &path, root_pitch)?;
                Ok(serde_json::to_value(info)?)
            }
            "list_samples" => {
                let snap = self.engine.snapshot()?;
                Ok(json!({ "samples": snap.samples }))
            }
            "midi_control" => {
                let action = req_str(&args, "action")?;
                match action {
                    "list_ports" => Ok(serde_json::to_value(self.midi.status())?),
                    "connect_port" => {
                        let port = req_str(&args, "port")?;
                        let connected = self
                            .midi
                            .connect_port(port, Arc::clone(&self.engine.state))?;
                        Ok(json!({ "connected_port": connected }))
                    }
                    "create_virtual_port" => {
                        let port_name = args
                            .get("port")
                            .and_then(Value::as_str)
                            .unwrap_or("Techno-Oligarchs Live");
                        let created = self
                            .midi
                            .create_virtual_port(port_name, Arc::clone(&self.engine.state))?;
                        Ok(json!({ "connected_port": created }))
                    }
                    "disconnect" => {
                        self.midi.disconnect();
                        Ok(json!({ "connected_port": Value::Null }))
                    }
                    other => bail!(
                        "unknown midi_control action '{other}' (expected list_ports, connect_port, create_virtual_port, disconnect)"
                    ),
                }
            }
            "export_session" => {
                let out_str = args
                    .get("out")
                    .and_then(Value::as_str)
                    .unwrap_or("output/live_session");
                let stem = sanitize_out_stem(out_str)?;
                let pattern = self.engine.export_pattern()?;

                let json_bytes = serde_json::to_string_pretty(&pattern)?.into_bytes();
                let json_path = write_output_file(&stem, "json", &json_bytes)?;
                let mid_path = write_output_file(&stem, "mid", &midi::encode_smf(&pattern))?;
                let pcm = synth::render_pcm(&pattern);
                let wav_path =
                    write_output_file(&stem, "wav", &synth::encode_wav(&pcm, synth::SAMPLE_RATE))?;

                Ok(json!({
                    "json": json_path.display().to_string(),
                    "midi": mid_path.display().to_string(),
                    "wav": wav_path.display().to_string()
                }))
            }
            "tune_radio" => {
                let mhz = if let Some(f) = args.get("frequency_mhz").and_then(Value::as_f64) {
                    f as f32
                } else if let Some(g) = args.get("genre").and_then(Value::as_str) {
                    frequency_for_genre(LiveGenre::parse(g))
                } else {
                    90.9
                };
                let radio = self.engine.tune_frequency(mhz)?;
                if let Some(play) = args.get("play").and_then(Value::as_bool) {
                    self.engine.set_playing(play)?;
                }
                Ok(serde_json::to_value(radio)?)
            }
            "set_radio_macros" => {
                let mut radio = self.engine.snapshot()?.radio;
                if let Some(mood) = args.get("mood").and_then(Value::as_f64) {
                    radio = self.engine.set_mood_macro(mood as f32)?;
                }
                if let Some(space) = args.get("space").and_then(Value::as_f64) {
                    radio = self.engine.set_space_macro(space as f32)?;
                }
                if let Some(layers) = args.get("layers").and_then(Value::as_f64) {
                    radio = self.engine.set_overlay_density(layers as f32)?;
                }
                let rain = args.get("rain").and_then(Value::as_f64).map(|v| v as f32);
                let vinyl = args.get("vinyl").and_then(Value::as_f64).map(|v| v as f32);
                let night = args.get("night").and_then(Value::as_f64).map(|v| v as f32);
                if rain.is_some() || vinyl.is_some() || night.is_some() {
                    radio = self.engine.set_overlays(rain, vinyl, night)?;
                }
                let endless_mode = args.get("endless_mode").and_then(Value::as_bool);
                let energy = args.get("energy").and_then(Value::as_f64).map(|v| v as f32);
                let mutation_rate = args
                    .get("mutation_rate")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let radio_static = args
                    .get("radio_static")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                let tape_wear = args
                    .get("tape_wear")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32);
                if endless_mode.is_some()
                    || energy.is_some()
                    || mutation_rate.is_some()
                    || radio_static.is_some()
                    || tape_wear.is_some()
                {
                    radio = self.engine.set_endless_params(
                        endless_mode,
                        energy,
                        mutation_rate,
                        radio_static,
                        tape_wear,
                    )?;
                }
                Ok(serde_json::to_value(radio)?)
            }
            "get_radio_state" => {
                let radio = self.engine.radio_snapshot()?;
                Ok(serde_json::to_value(radio)?)
            }
            "apply_dj_directive" => {
                let dir_val = args
                    .get("directive")
                    .cloned()
                    .ok_or_else(|| anyhow!("missing required 'directive' DjDirective object"))?;
                let parsed: DjDirective = serde_json::from_value(dir_val)
                    .context("invalid 'directive' DjDirective object")?;
                let clamped = parsed.clamped();
                let radio = self.engine.apply_dj_directive(&clamped)?;
                Ok(json!({
                    "applied": clamped,
                    "radio": radio
                }))
            }
            "set_musical_context" => {
                let applied_bpm = if let Some(bpm) = args.get("bpm").and_then(Value::as_f64) {
                    Some(self.engine.set_bpm((bpm as f32).clamp(40.0, 240.0))?)
                } else {
                    None
                };
                let applied_swing = if let Some(swing) = args.get("swing").and_then(Value::as_f64) {
                    Some(self.engine.set_swing((swing as f32).clamp(0.0, 0.45))?)
                } else {
                    None
                };
                let mode = args.get("mode").and_then(Value::as_str);
                let radio = if let Some(mode_str) = mode {
                    self.engine.set_key_mode(mode_str)?
                } else {
                    self.engine.radio_snapshot()?
                };
                Ok(json!({
                    "bpm": applied_bpm,
                    "swing": applied_swing,
                    "mode": mode,
                    "radio": radio
                }))
            }
            "set_stem_mix" => {
                let role = req_str(&args, "role")?.trim().to_lowercase();
                if !VALID_TRACK_ROLES.contains(&role.as_str()) {
                    bail!(
                        "invalid role '{role}' (expected one of: {})",
                        VALID_TRACK_ROLES.join(", ")
                    );
                }
                let mute = args.get("mute").and_then(Value::as_bool);
                let solo = args.get("solo").and_then(Value::as_bool);
                let volume = args
                    .get("volume")
                    .and_then(Value::as_f64)
                    .map(|v| (v as f32).clamp(0.0, 1.5));
                let filter_cutoff = args
                    .get("filter_cutoff")
                    .and_then(Value::as_f64)
                    .map(|v| (v as f32).clamp(80.0, 18_000.0));

                let snap = self.engine.snapshot()?;
                let mut matched_tracks = Vec::new();
                for track in &snap.tracks {
                    if track_matches_role(&track.id, &track.name, &role) {
                        self.engine.update_track(
                            &track.id,
                            volume,
                            None,
                            mute,
                            solo,
                            filter_cutoff,
                            None,
                            None,
                            None,
                            None,
                        )?;
                        matched_tracks.push(track.id.clone());
                    }
                }
                let radio = self.engine.radio_snapshot()?;
                Ok(json!({
                    "role": role,
                    "matched_tracks": matched_tracks,
                    "radio": radio
                }))
            }
            "trigger_transition" => {
                let style = req_str(&args, "style")?;
                match style {
                    "breakdown_drop_drums" => {
                        let snap = self.engine.snapshot()?;
                        for track in &snap.tracks {
                            if track_matches_role(&track.id, &track.name, "drums") {
                                self.engine.update_track(
                                    &track.id,
                                    None,
                                    None,
                                    Some(true),
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                )?;
                            }
                        }
                        self.engine.set_master_fx(
                            None,
                            None,
                            Some(FilterMode::LowPass),
                            Some(900.0),
                            Some(0.42),
                            Some(0.55),
                            None,
                            None,
                            Some(0.62),
                            None,
                        )?;
                    }
                    "filter_sweep_down" => {
                        self.engine.set_master_fx(
                            None,
                            None,
                            Some(FilterMode::LowPass),
                            Some(650.0),
                            Some(0.55),
                            Some(0.50),
                            None,
                            None,
                            Some(0.58),
                            None,
                        )?;
                    }
                    "filter_sweep_up" => {
                        let snap = self.engine.snapshot()?;
                        for track in &snap.tracks {
                            if track_matches_role(&track.id, &track.name, "drums") {
                                self.engine.update_track(
                                    &track.id,
                                    None,
                                    None,
                                    Some(false),
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                    None,
                                )?;
                            }
                        }
                        self.engine.set_master_fx(
                            None,
                            None,
                            Some(FilterMode::LowPass),
                            Some(14_500.0),
                            Some(0.15),
                            None,
                            None,
                            None,
                            None,
                            None,
                        )?;
                    }
                    "static_dial_sweep" => {
                        self.engine
                            .set_endless_params(None, None, None, Some(0.45), None)?;
                        if let Some(target_mhz) =
                            args.get("target_frequency_mhz").and_then(Value::as_f64)
                        {
                            let clamped_mhz = (target_mhz as f32).clamp(87.5, 108.0);
                            self.engine.tune_frequency(clamped_mhz)?;
                        }
                    }
                    "evolve_now" => {
                        self.engine.mutate_now()?;
                    }
                    other => bail!(
                        "unknown transition style '{other}' (expected breakdown_drop_drums, filter_sweep_down, filter_sweep_up, static_dial_sweep, evolve_now)"
                    ),
                }
                let radio = self.engine.radio_snapshot()?;
                Ok(json!({
                    "style": style,
                    "radio": radio
                }))
            }
            "direct_radio_dj" => {
                let snap = self.engine.snapshot()?;
                let current_mhz = snap.radio.frequency_mhz;
                let state_summary = format!(
                    "{} | {:.0} BPM | {} | energy={:.2} | weather=clear",
                    snap.radio.current_genre.as_str(),
                    snap.transport.bpm,
                    snap.radio.current_key,
                    snap.radio.energy
                );
                let mut swapped: Option<(String, SynthPatch)> = None;
                let directive = if let Some(dir_val) = args.get("directive") {
                    let parsed: DjDirective = serde_json::from_value(dir_val.clone())
                        .context("invalid 'directive' DjDirective object")?;
                    parsed.clamped()
                } else {
                    let prompt = req_str(&args, "prompt")?;
                    let backend = args
                        .get("backend")
                        .and_then(Value::as_str)
                        .unwrap_or("heuristic");
                    let dir = match backend {
                        "offline" => llm::dj_direct_offline(prompt, &state_summary)
                            .await
                            .unwrap_or_else(|_| {
                                llm::directive_from_prompt(
                                    prompt,
                                    snap.radio.bar_counter.wrapping_add(17),
                                    current_mhz,
                                )
                            }),
                        "gemini" => llm::dj_direct_gemini(prompt, &state_summary).await?,
                        _ => llm::directive_from_prompt(
                            prompt,
                            snap.radio.bar_counter.wrapping_add(17),
                            current_mhz,
                        ),
                    };
                    if let Some((role, inst)) = llm::extract_instrument_hint(prompt) {
                        swapped = self.engine.swap_track_instrument(role, inst).ok();
                    }
                    dir
                };
                let radio = self.engine.apply_dj_directive(&directive)?;
                Ok(json!({
                    "directive": directive,
                    "radio": radio,
                    "swapped_instrument": swapped
                }))
            }
            "swap_instrument" => {
                let target = args
                    .get("track_id")
                    .or_else(|| args.get("role"))
                    .and_then(Value::as_str)
                    .unwrap_or("chords");
                let instrument = req_str(&args, "instrument")?;
                let (track_id, patch) = self.engine.swap_track_instrument(target, instrument)?;
                Ok(json!({
                    "track_id": track_id,
                    "patch": patch
                }))
            }
            "mutate_radio" => {
                let radio = self.engine.mutate_now()?;
                Ok(serde_json::to_value(radio)?)
            }
            _ => bail!("unknown tool '{name}'"),
        }
    }
}

fn parse_patch_from_args(args: &Value) -> Result<SynthPatch> {
    let patch_name = args
        .get("patch")
        .and_then(Value::as_str)
        .unwrap_or("supersaw");
    match patch_name {
        "drums" => Ok(SynthPatch::Drums),
        "acid_bass" | "bass" => Ok(SynthPatch::AcidBass),
        "supersaw" | "lead" | "arp" => Ok(SynthPatch::SuperSaw),
        "warm_pad" | "pad" => Ok(SynthPatch::WarmPad),
        "tape_pad" => Ok(SynthPatch::TapePad),
        "electric_piano" | "chords" => Ok(SynthPatch::ElectricPiano),
        "lofi_keys" | "felt_piano" => Ok(SynthPatch::LoFiKeys),
        "fm_bell" | "bell" => Ok(SynthPatch::FmBell),
        "glass_pluck" => Ok(SynthPatch::GlassPluck),
        "sub_drone" | "drone" => Ok(SynthPatch::SubDrone),
        "acoustic_pluck" | "karplus" => Ok(SynthPatch::AcousticPluck),
        "sampler" => {
            let sample_name = args
                .get("sample_name")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("patch 'sampler' requires 'sample_name'"))?
                .to_string();
            let pitched = args.get("pitched").and_then(Value::as_bool).unwrap_or(true);
            let root_pitch = args
                .get("root_pitch")
                .and_then(Value::as_u64)
                .unwrap_or(60)
                .min(127) as u8;
            Ok(SynthPatch::Sampler {
                sample_name,
                pitched,
                root_pitch,
            })
        }
        other => bail!(
            "unknown patch '{other}' (expected drums, acid_bass, supersaw, warm_pad, electric_piano, fm_bell, sampler)"
        ),
    }
}

fn track_matches_role(track_id: &str, track_name: &str, role: &str) -> bool {
    let id_l = track_id.to_lowercase();
    let name_l = track_name.to_lowercase();
    let matches_any = |needles: &[&str]| {
        needles
            .iter()
            .any(|n| id_l.contains(n) || name_l.contains(n))
    };
    match role {
        "drums" => matches_any(&["drum", "perc", "kick", "kit"]),
        "bass" => matches_any(&["bass", "sub", "acid", "808"]),
        "chords" => matches_any(&["chord", "keys", "piano", "rhodes", "epiano", "harp"]),
        "pad" => matches_any(&["pad", "atmos", "string", "drone", "organ", "glass"]),
        "arp" => matches_any(&["arp", "pluck", "marimba", "kalimba", "chime", "glock"]),
        "lead" => matches_any(&["lead", "melody", "flute", "sax", "solo"]),
        "dub-stab" => matches_any(&["dub-stab", "dub_stab", "stab"]),
        _ => id_l == role || name_l == role,
    }
}

fn req_str<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("missing required string argument '{key}'"))
}

fn req_f32(args: &Value, key: &str) -> Result<f32> {
    args.get(key)
        .and_then(Value::as_f64)
        .map(|v| v as f32)
        .ok_or_else(|| anyhow!("missing required numeric argument '{key}'"))
}

/// Validates an output path argument into a strict, flat filename stem (`[A-Za-z0-9_-]{1,64}`)
/// so all writes remain strictly confined to the top-level `./output/` directory with zero
/// possibility of directory traversal or symlink escape.
fn sanitize_out_stem(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains('\0') || trimmed.contains("..") {
        bail!("refusing unsafe output path '{raw}'");
    }
    let stripped = trimmed
        .strip_prefix("./output/")
        .or_else(|| trimmed.strip_prefix("output/"))
        .unwrap_or(trimmed);
    if stripped.contains('/') || stripped.contains('\\') {
        bail!(
            "refusing nested or absolute output path '{raw}' (only flat names inside 'output/' are allowed)"
        );
    }
    let stem_raw = Path::new(stripped)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let stem: String = stem_raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(64)
        .collect();
    if stem.is_empty() || stem != stem_raw {
        bail!(
            "refusing output filename '{raw}' (only ASCII letters, digits, '_' and '-' are allowed)"
        );
    }
    Ok(stem)
}

fn write_output_file(stem: &str, ext: &str, bytes: &[u8]) -> Result<PathBuf> {
    let base = PathBuf::from("output");
    fs::create_dir_all(&base)?;
    let canon_base = base.canonicalize()?;
    let filename = format!("{stem}.{ext}");
    let target = canon_base.join(filename);
    if target.parent() != Some(canon_base.as_path()) {
        bail!("refusing output path escaping 'output/' directory");
    }
    fs::write(&target, bytes)?;
    Ok(target)
}

fn sanitize_sample_path(path: &Path) -> Result<PathBuf> {
    let mut clean = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::Normal(seg) => clean.push(seg),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                bail!(
                    "refusing unsafe sample path '{}' (only relative paths within workspace are allowed)",
                    path.display()
                );
            }
        }
    }
    if clean.as_os_str().is_empty() {
        bail!("sample path must not be empty");
    }
    let cwd = std::env::current_dir()?.canonicalize()?;
    let canon = clean
        .canonicalize()
        .with_context(|| format!("sample file '{}' does not exist", clean.display()))?;
    if !canon.starts_with(&cwd) {
        bail!("refusing sample path escaping workspace directory");
    }
    Ok(canon)
}

async fn write_json_line(stdout: &mut tokio::io::Stdout, value: &Value) -> Result<()> {
    let mut line = serde_json::to_string(value)?;
    line.push('\n');
    stdout.write_all(line.as_bytes()).await?;
    stdout.flush().await?;
    Ok(())
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "get_session_state",
            "description": "Inspect the live Ableton-style audio session: transport (playing, BPM, current bar/step), tracks, clips, mixer/filter params, loaded samples, and MIDI input status.",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "transport",
            "description": "Control live playback transport: play, stop, set_bpm (40..240), or set_swing (0.0..0.45).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["play", "stop", "set_bpm", "set_swing"] },
                    "bpm": { "type": "number", "minimum": 40, "maximum": 240 },
                    "swing": { "type": "number", "minimum": 0.0, "maximum": 0.45 }
                },
                "required": ["action"]
            }
        },
        {
            "name": "load_preset",
            "description": "Load a built-in multi-track preset (berlin-techno, lofi-hiphop, synthwave) into the live session and optionally start playing immediately.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "style": { "type": "string", "enum": ["berlin-techno", "lofi-hiphop", "synthwave"] },
                    "play": { "type": "boolean", "default": true }
                }
            }
        },
        {
            "name": "generate_genre_jam",
            "description": "Instantly generate and launch a fresh 4-track offline jam in a chosen genre and musical key (28 canonical genres across ambient, chamber, organic grooves, dub, club electronics, retro, guitars, and bass/breaks).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "genre": {
                        "type": "string",
                        "enum": [
                            "ambient", "dark-ambient", "drone", "classical", "neo-classical",
                            "lofi-hiphop", "jazz", "bossa-nova", "soul-funk", "reggae-dub",
                            "downtempo", "afrobeat", "berlin-techno", "minimal-techno", "dub-techno",
                            "acid-house", "house", "deep-house", "melodic-techno", "synthwave",
                            "vaporwave", "shoegaze", "post-rock", "rock", "trap",
                            "dubstep", "drum-and-bass", "liquid-dnb"
                        ]
                    },
                    "key": { "type": "string", "default": "F minor" },
                    "seed": { "type": "integer", "default": 1 },
                    "play": { "type": "boolean", "default": true }
                }
            }
        },
        {
            "name": "add_genre_track",
            "description": "Generate a brand-new single track (drums, bass, chords, pad, arp, lead, dub-stab) on the fly matching one of the 28 canonical genres and key, queued cleanly to launch on the next bar.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "genre": {
                        "type": "string",
                        "enum": [
                            "ambient", "dark-ambient", "drone", "classical", "neo-classical",
                            "lofi-hiphop", "jazz", "bossa-nova", "soul-funk", "reggae-dub",
                            "downtempo", "afrobeat", "berlin-techno", "minimal-techno", "dub-techno",
                            "acid-house", "house", "deep-house", "melodic-techno", "synthwave",
                            "vaporwave", "shoegaze", "post-rock", "rock", "trap",
                            "dubstep", "drum-and-bass", "liquid-dnb"
                        ]
                    },
                    "role": { "type": "string", "enum": ["drums", "bass", "chords", "pad", "arp", "lead", "dub-stab"] },
                    "key": { "type": "string" },
                    "seed": { "type": "integer", "default": 7 },
                    "quantize": { "type": "string", "enum": ["bar", "immediate"], "default": "bar" }
                },
                "required": ["role"]
            }
        },
        {
            "name": "load_pattern",
            "description": "Load a full validated MusicPattern JSON object into the live session.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "pattern": { "type": "object" },
                    "play": { "type": "boolean", "default": true }
                },
                "required": ["pattern"]
            }
        },
        {
            "name": "generate_live",
            "description": "Generate a new multi-track MusicPattern using the offline Distil Labs SLM (llama-server) or Gemini backend (optionally enriched with Tavily music theory research) and hot-swap it into the live audio session.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "prompt": { "type": "string" },
                    "backend": { "type": "string", "enum": ["offline", "gemini"], "default": "offline" },
                    "research": { "type": "boolean", "default": false, "description": "Enrich prompt with live Tavily music theory research" },
                    "play": { "type": "boolean", "default": true }
                },
                "required": ["prompt"]
            }
        },
        {
            "name": "research_style",
            "description": "Research authentic genre music theory (BPM, scales, chord progressions, drum grooves) via Tavily.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "style": { "type": "string" }
                },
                "required": ["style"]
            }
        },
        {
            "name": "generate_cover_art",
            "description": "Generate precision SVG cover art or visual branding via F13 and save it to disk.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "prompt": { "type": "string" },
                    "out": { "type": "string", "default": "output/cover" }
                },
                "required": ["prompt"]
            }
        },
        {
            "name": "create_track",
            "description": "Create a new synth or sampler track in the live session.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "string" },
                    "name": { "type": "string" },
                    "channel": { "type": "integer", "minimum": 0, "maximum": 15, "default": 0 },
                    "patch": {
                        "type": "string",
                        "enum": ["drums", "acid_bass", "supersaw", "warm_pad", "electric_piano", "fm_bell", "sampler"]
                    },
                    "sample_name": { "type": "string", "description": "Required when patch='sampler'" },
                    "pitched": { "type": "boolean", "default": true },
                    "root_pitch": { "type": "integer", "minimum": 0, "maximum": 127, "default": 60 }
                },
                "required": ["id", "patch"]
            }
        },
        {
            "name": "update_track",
            "description": "Automate a track's mixer, multi-mode filter (LP/HP/BP/Notch), auto-filter LFO wobble, drive, bitcrusher, stereo chorus, delay/reverb sends, sidechain ducking, synth patch, or drum kit mapping in real time.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "string" },
                    "volume": { "type": "number", "minimum": 0.0, "maximum": 1.5 },
                    "pan": { "type": "number", "minimum": -1.0, "maximum": 1.0 },
                    "mute": { "type": "boolean" },
                    "solo": { "type": "boolean" },
                    "filter_mode": { "type": "string", "enum": ["lowpass", "highpass", "bandpass", "notch"] },
                    "filter_cutoff": { "type": "number", "minimum": 60.0, "maximum": 18000.0 },
                    "filter_resonance": { "type": "number", "minimum": 0.0, "maximum": 0.90 },
                    "lfo_rate_hz": { "type": "number", "minimum": 0.0, "maximum": 16.0, "description": "Filter wobble LFO rate in Hz" },
                    "lfo_depth": { "type": "number", "minimum": 0.0, "maximum": 1.0, "description": "Filter wobble LFO depth" },
                    "drive": { "type": "number", "minimum": 0.0, "maximum": 1.0, "description": "Analog overdrive / saturation" },
                    "bitcrush": { "type": "number", "minimum": 0.0, "maximum": 1.0, "description": "Lo-Fi bitcrusher / sample-rate reduction" },
                    "chorus": { "type": "number", "minimum": 0.0, "maximum": 1.0, "description": "Stereo chorus width" },
                    "delay_send": { "type": "number", "minimum": 0.0, "maximum": 0.85 },
                    "reverb_send": { "type": "number", "minimum": 0.0, "maximum": 0.90 },
                    "sidechain_amount": { "type": "number", "minimum": 0.0, "maximum": 0.85 },
                    "patch": { "type": "string" },
                    "sample_name": { "type": "string" },
                    "drum_sample_map": {
                        "type": "object",
                        "properties": {
                            "pitch": { "type": "integer", "minimum": 0, "maximum": 127 },
                            "sample_name": { "type": "string" }
                        }
                    }
                },
                "required": ["id"]
            }
        },
        {
            "name": "set_master_fx",
            "description": "Control Master Bus DJ Filter (LP/HP/BP/Notch), tempo-synced stereo delay (mix, feedback, 1/4|3/16|1/8|1/16), stereo reverb (mix, decay), master drive, and master volume in real time.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "master_volume": { "type": "number", "minimum": 0.0, "maximum": 1.5 },
                    "master_drive": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "filter_mode": { "type": "string", "enum": ["lowpass", "highpass", "bandpass", "notch"] },
                    "filter_cutoff": { "type": "number", "minimum": 50.0, "maximum": 18000.0 },
                    "filter_resonance": { "type": "number", "minimum": 0.0, "maximum": 0.88 },
                    "delay_mix": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "delay_feedback": { "type": "number", "minimum": 0.0, "maximum": 0.85 },
                    "delay_division": { "type": "string", "enum": ["1/4", "3/16", "1/8", "1/16"] },
                    "reverb_mix": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "reverb_decay": { "type": "number", "minimum": 0.25, "maximum": 0.92 }
                }
            }
        },
        {
            "name": "delete_track",
            "description": "Remove a track from the live session.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "string" }
                },
                "required": ["id"]
            }
        },
        {
            "name": "create_clip",
            "description": "Create or replace an Ableton-style MIDI clip on a track and optionally launch it immediately or at the next bar boundary.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "track_id": { "type": "string" },
                    "clip_id": { "type": "string" },
                    "name": { "type": "string" },
                    "bars": { "type": "integer", "minimum": 1, "maximum": 16, "default": 1 },
                    "steps_per_bar": { "type": "integer", "minimum": 4, "maximum": 32, "default": 16 },
                    "notes": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "step": { "type": "integer", "minimum": 0 },
                                "pitch": { "type": "integer", "minimum": 0, "maximum": 127 },
                                "velocity": { "type": "integer", "minimum": 1, "maximum": 127 },
                                "duration_steps": { "type": "integer", "minimum": 1, "maximum": 32 }
                            },
                            "required": ["step", "pitch", "velocity", "duration_steps"]
                        }
                    },
                    "launch": { "type": "string", "enum": ["bar", "immediate"] }
                },
                "required": ["track_id", "clip_id", "notes"]
            }
        },
        {
            "name": "launch_clip",
            "description": "Launch a clip on a track (or omit clip_id to stop the track's clip), quantized to the next bar or immediately.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "track_id": { "type": "string" },
                    "clip_id": { "type": "string" },
                    "quantize": { "type": "string", "enum": ["bar", "immediate"], "default": "bar" }
                },
                "required": ["track_id"]
            }
        },
        {
            "name": "trigger_note",
            "description": "Trigger a live one-shot synth or sampler note immediately on a track.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "track_id": { "type": "string" },
                    "pitch": { "type": "integer", "minimum": 0, "maximum": 127 },
                    "velocity": { "type": "integer", "minimum": 1, "maximum": 127, "default": 108 },
                    "duration_ms": { "type": "integer", "minimum": 20, "maximum": 10000, "default": 250 }
                },
                "required": ["track_id", "pitch"]
            }
        },
        {
            "name": "load_sample",
            "description": "Load a WAV audio sample from disk into the live sampler bank.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "path": { "type": "string" },
                    "root_pitch": { "type": "integer", "minimum": 0, "maximum": 127, "default": 60 }
                },
                "required": ["name", "path"]
            }
        },
        {
            "name": "list_samples",
            "description": "List all built-in and user-loaded samples currently in the sample bank.",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "midi_control",
            "description": "Manage real-time MIDI input: list_ports, connect_port, create_virtual_port, or disconnect.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["list_ports", "connect_port", "create_virtual_port", "disconnect"] },
                    "port": { "type": "string" }
                },
                "required": ["action"]
            }
        },
        {
            "name": "export_session",
            "description": "Export the current live session's active clips to <out>.json, <out>.mid, and <out>.wav.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "out": { "type": "string", "default": "output/live_session" }
                }
            }
        },
        {
            "name": "tune_radio",
            "description": "Tune the NULLFUNK NF-01 FM radio dial to a frequency (87.5..108.0 MHz) or station genre (e.g. lofi-hiphop, ambient, jazz, dub-techno, classical, melodic-techno).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "frequency_mhz": { "type": "number", "minimum": 87.5, "maximum": 108.0 },
                    "genre": { "type": "string" },
                    "play": { "type": "boolean" }
                }
            }
        },
        {
            "name": "set_radio_macros",
            "description": "Steer high-level musical & atmospheric radio macros in real time: MOOD (0=dark bunker..1=bright sunlit), SPACE (0=dry punchy..1=vast shimmer cathedral), LAYERS (0..1 overlay density), rain/vinyl/night soundscapes, energy, mutation_rate, tape_wear, radio_static, and endless_mode.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "mood": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "space": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "layers": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "rain": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "vinyl": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "night": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "energy": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "mutation_rate": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "tape_wear": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "radio_static": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "endless_mode": { "type": "boolean" }
                }
            }
        },
        {
            "name": "get_radio_state",
            "description": "Return the compact RadioSnapshot JSON (frequency, station, genre, key, energy, mutation_rate, DSP overlays, macros, and meters) without clip note arrays or sample lists — ideal for small SLM context windows.",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "apply_dj_directive",
            "description": "Pure deterministic radio control: validate and clamp a canonical v2 16-field DjDirective JSON object (28 genres, no frequency_mhz required) and apply it directly to the live audio engine.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "directive": {
                        "type": "object",
                        "description": "Canonical v2 16-field DjDirective JSON object (frequency_mhz is optional/deprecated)",
                        "properties": {
                            "station_name": { "type": "string", "maxLength": 64 },
                            "dj_log": { "type": "string", "maxLength": 200 },
                            "genre": {
                                "type": "string",
                                "enum": [
                                    "ambient", "dark-ambient", "drone", "classical", "neo-classical",
                                    "lofi-hiphop", "jazz", "bossa-nova", "soul-funk", "reggae-dub",
                                    "downtempo", "afrobeat", "berlin-techno", "minimal-techno", "dub-techno",
                                    "acid-house", "house", "deep-house", "melodic-techno", "synthwave",
                                    "vaporwave", "shoegaze", "post-rock", "rock", "trap",
                                    "dubstep", "drum-and-bass", "liquid-dnb"
                                ]
                            },
                            "bpm": { "type": "integer", "minimum": 55, "maximum": 180 },
                            "key": { "type": "string" },
                            "energy": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                            "mutation_rate": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                            "filter_mode": { "type": "string", "enum": ["low_pass", "high_pass", "band_pass", "notch"] },
                            "filter_cutoff": { "type": "number", "minimum": 80.0, "maximum": 18000.0 },
                            "filter_resonance": { "type": "number", "minimum": 0.0, "maximum": 0.85 },
                            "radio_static": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                            "tape_wear": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                            "delay_mix": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                            "reverb_mix": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                            "transition_bars": { "type": "integer", "minimum": 1, "maximum": 8 },
                            "muted_roles": {
                                "type": "array",
                                "items": { "type": "string", "enum": ["drums", "bass", "chords", "pad", "arp", "lead", "dub-stab"] }
                            }
                        },
                        "required": [
                            "station_name", "dj_log", "genre", "bpm", "key",
                            "energy", "mutation_rate", "filter_mode", "filter_cutoff", "filter_resonance",
                            "radio_static", "tape_wear", "delay_mix", "reverb_mix", "transition_bars",
                            "muted_roles"
                        ]
                    }
                },
                "required": ["directive"]
            }
        },
        {
            "name": "set_musical_context",
            "description": "Update tempo (bpm), groove swing, and/or modal scale (minor, major, dorian, phrygian, lydian, mixolydian, pentatonic) smoothly on the active radio station.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "bpm": { "type": "number", "minimum": 40, "maximum": 240 },
                    "swing": { "type": "number", "minimum": 0.0, "maximum": 0.45 },
                    "mode": { "type": "string", "description": "Modal scale name e.g. 'dorian', 'phrygian', 'lydian', 'mixolydian', 'minor pentatonic', 'minor', 'major'" }
                }
            }
        },
        {
            "name": "set_stem_mix",
            "description": "Role-based stem mixing for the live radio session: mute, solo, adjust volume (0.0..1.5), or sweep filter_cutoff (80..18000 Hz) for all tracks matching a musical role.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "role": {
                        "type": "string",
                        "enum": ["drums", "bass", "chords", "pad", "arp", "lead", "dub-stab"]
                    },
                    "mute": { "type": "boolean" },
                    "solo": { "type": "boolean" },
                    "volume": { "type": "number", "minimum": 0.0, "maximum": 1.5 },
                    "filter_cutoff": { "type": "number", "minimum": 80.0, "maximum": 18000.0 }
                },
                "required": ["role"]
            }
        },
        {
            "name": "trigger_transition",
            "description": "Execute a deterministic DJ transition macro: breakdown_drop_drums, filter_sweep_down, filter_sweep_up, static_dial_sweep (with optional target_frequency_mhz), or evolve_now.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "style": {
                        "type": "string",
                        "enum": [
                            "breakdown_drop_drums",
                            "filter_sweep_down",
                            "filter_sweep_up",
                            "static_dial_sweep",
                            "evolve_now"
                        ]
                    },
                    "target_frequency_mhz": { "type": "number", "minimum": 87.5, "maximum": 108.0 }
                },
                "required": ["style"]
            }
        },
        {
            "name": "direct_radio_dj",
            "description": "Steer the autonomous radio DJ with a natural-language prompt (28 canonical genres, synesthetic vibes, modal scales like 'D dorian', 'F lydian', mood/space words, 'no drums', and instrument swaps like 'baroque flute' or 'marimba') OR a raw v2 16-field DjDirective JSON object (no frequency_mhz required). Note: apply_dj_directive is preferred for pure deterministic control from labs/radio-director.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "prompt": { "type": "string" },
                    "backend": { "type": "string", "enum": ["heuristic", "offline", "gemini"], "default": "heuristic" },
                    "directive": {
                        "type": "object",
                        "description": "Optional canonical v2 16-field DjDirective JSON object (28 genres, no frequency_mhz required)",
                        "properties": {
                            "genre": {
                                "type": "string",
                                "enum": [
                                    "ambient", "dark-ambient", "drone", "classical", "neo-classical",
                                    "lofi-hiphop", "jazz", "bossa-nova", "soul-funk", "reggae-dub",
                                    "downtempo", "afrobeat", "berlin-techno", "minimal-techno", "dub-techno",
                                    "acid-house", "house", "deep-house", "melodic-techno", "synthwave",
                                    "vaporwave", "shoegaze", "post-rock", "rock", "trap",
                                    "dubstep", "drum-and-bass", "liquid-dnb"
                                ]
                            }
                        }
                    }
                }
            }
        },
        {
            "name": "swap_instrument",
            "description": "Hot-swap a live track's instrument by track_id or role (chords, arp, lead, pad, bass) to any loaded acoustic WAV sample (upright-piano, fm-rhodes, concert-harp, kenya-kalimba, tenor-sax, pipe-organ-pad, wine-glasses, baroque-flute, marimba, hand-chimes, glockenspiel) or organic synth (acoustic_pluck, lofi_keys, tape_pad, glass_pluck, sub_drone).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "track_id": { "type": "string" },
                    "role": { "type": "string", "enum": ["chords", "arp", "lead", "pad", "bass"] },
                    "instrument": { "type": "string" }
                },
                "required": ["instrument"]
            }
        },
        {
            "name": "mutate_radio",
            "description": "Immediately advance the generative seed and evolve all active radio tracks (Euclidean polyrhythms, Markov harmony, voice leading) for fresh non-repeating variation.",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        }
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn mcp_initialize_list_and_live_session_flow() {
        let mut server = McpServer::new(false, false, None, None);

        let init = server
            .handle_request(json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": { "protocolVersion": "2024-11-05" }
            }))
            .await
            .expect("init response");
        assert_eq!(
            init["result"]["serverInfo"]["name"],
            "nullfunk-audio-engine"
        );

        let list = server
            .handle_request(json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/list"
            }))
            .await
            .expect("tools/list response");
        let tools = list["result"]["tools"].as_array().expect("tools array");
        assert!(tools.len() >= 14);

        let preset_resp = server
            .handle_request(json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {
                    "name": "load_preset",
                    "arguments": { "style": "berlin-techno", "play": true }
                }
            }))
            .await
            .expect("load_preset response");
        assert_eq!(preset_resp["result"]["isError"], false);

        let state_resp = server
            .handle_request(json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "tools/call",
                "params": {
                    "name": "get_session_state",
                    "arguments": {}
                }
            }))
            .await
            .expect("state response");
        assert_eq!(state_resp["result"]["isError"], false);
        let text = state_resp["result"]["content"][0]["text"]
            .as_str()
            .expect("text");
        assert!(text.contains("Tresor Basement 3AM"));

        // Verify track FX & master FX control via MCP
        let fx_resp = server
            .handle_request(json!({
                "jsonrpc": "2.0",
                "id": 5,
                "method": "tools/call",
                "params": {
                    "name": "update_track",
                    "arguments": {
                        "id": "acid-bass",
                        "filter_mode": "bandpass",
                        "filter_cutoff": 900.0,
                        "lfo_rate_hz": 4.0,
                        "lfo_depth": 0.7,
                        "drive": 0.5,
                        "bitcrush": 0.25,
                        "chorus": 0.3,
                        "reverb_send": 0.4
                    }
                }
            }))
            .await
            .expect("track fx response");
        assert_eq!(fx_resp["result"]["isError"], false);

        let master_resp = server
            .handle_request(json!({
                "jsonrpc": "2.0",
                "id": 6,
                "method": "tools/call",
                "params": {
                    "name": "set_master_fx",
                    "arguments": {
                        "filter_mode": "highpass",
                        "filter_cutoff": 320.0,
                        "delay_division": "1/8",
                        "delay_feedback": 0.6,
                        "reverb_mix": 0.55
                    }
                }
            }))
            .await
            .expect("master fx response");
        assert_eq!(master_resp["result"]["isError"], false);

        // Verify high-level Radio & Mood MCP tools for LLM steering
        let tune_resp = server
            .handle_request(json!({
                "jsonrpc": "2.0",
                "id": 7,
                "method": "tools/call",
                "params": {
                    "name": "tune_radio",
                    "arguments": { "genre": "lofi-hiphop", "play": true }
                }
            }))
            .await
            .expect("tune_radio response");
        assert_eq!(tune_resp["result"]["isError"], false);

        let macro_resp = server
            .handle_request(json!({
                "jsonrpc": "2.0",
                "id": 8,
                "method": "tools/call",
                "params": {
                    "name": "set_radio_macros",
                    "arguments": {
                        "mood": 0.35,
                        "space": 0.78,
                        "layers": 0.65,
                        "rain": 0.50,
                        "vinyl": 0.30,
                        "night": 0.20
                    }
                }
            }))
            .await
            .expect("set_radio_macros response");
        assert_eq!(macro_resp["result"]["isError"], false);

        let dj_resp = server
            .handle_request(json!({
                "jsonrpc": "2.0",
                "id": 9,
                "method": "tools/call",
                "params": {
                    "name": "direct_radio_dj",
                    "arguments": {
                        "prompt": "rainy D dorian lo-fi with marimba and no drums",
                        "backend": "heuristic"
                    }
                }
            }))
            .await
            .expect("direct_radio_dj response");
        assert_eq!(dj_resp["result"]["isError"], false);

        let swap_resp = server
            .handle_request(json!({
                "jsonrpc": "2.0",
                "id": 10,
                "method": "tools/call",
                "params": {
                    "name": "swap_instrument",
                    "arguments": {
                        "role": "chords",
                        "instrument": "baroque-flute"
                    }
                }
            }))
            .await
            .expect("swap_instrument response");
        assert_eq!(swap_resp["result"]["isError"], false);

        let mutate_resp = server
            .handle_request(json!({
                "jsonrpc": "2.0",
                "id": 11,
                "method": "tools/call",
                "params": {
                    "name": "mutate_radio",
                    "arguments": {}
                }
            }))
            .await
            .expect("mutate_radio response");
        assert_eq!(mutate_resp["result"]["isError"], false);

        // Verify the 5 deterministic radio-director MCP tools
        let radio_state = server
            .handle_request(json!({
                "jsonrpc": "2.0",
                "id": 12,
                "method": "tools/call",
                "params": {
                    "name": "get_radio_state",
                    "arguments": {}
                }
            }))
            .await
            .expect("get_radio_state response");
        assert_eq!(radio_state["result"]["isError"], false);

        let apply_resp = server
            .handle_request(json!({
                "jsonrpc": "2.0",
                "id": 13,
                "method": "tools/call",
                "params": {
                    "name": "apply_dj_directive",
                    "arguments": {
                        "directive": {
                            "station_name": "BUNKER 04 // BERLIN DUST",
                            "dj_log": "Rain tapping the solar array. Keeping the drums off until the fog clears.",
                            "genre": "berlin-techno",
                            "bpm": 132,
                            "key": "F minor",
                            "energy": 0.72,
                            "mutation_rate": 0.45,
                            "filter_mode": "low_pass",
                            "filter_cutoff": 4200.0,
                            "filter_resonance": 0.35,
                            "radio_static": 0.12,
                            "tape_wear": 0.25,
                            "delay_mix": 0.38,
                            "reverb_mix": 0.30,
                            "transition_bars": 4,
                            "muted_roles": []
                        }
                    }
                }
            }))
            .await
            .expect("apply_dj_directive response");
        assert_eq!(apply_resp["result"]["isError"], false);

        let ctx_resp = server
            .handle_request(json!({
                "jsonrpc": "2.0",
                "id": 14,
                "method": "tools/call",
                "params": {
                    "name": "set_musical_context",
                    "arguments": {
                        "bpm": 128.0,
                        "swing": 0.12,
                        "mode": "dorian"
                    }
                }
            }))
            .await
            .expect("set_musical_context response");
        assert_eq!(ctx_resp["result"]["isError"], false);

        let mix_resp = server
            .handle_request(json!({
                "jsonrpc": "2.0",
                "id": 15,
                "method": "tools/call",
                "params": {
                    "name": "set_stem_mix",
                    "arguments": {
                        "role": "drums",
                        "mute": true,
                        "volume": 0.8,
                        "filter_cutoff": 2200.0
                    }
                }
            }))
            .await
            .expect("set_stem_mix response");
        assert_eq!(mix_resp["result"]["isError"], false);

        for (req_id, style, freq) in [
            (16, "breakdown_drop_drums", None),
            (17, "filter_sweep_down", None),
            (18, "filter_sweep_up", None),
            (19, "static_dial_sweep", Some(95.6)),
            (20, "evolve_now", None),
        ] {
            let mut arguments = json!({ "style": style });
            if let Some(f) = freq {
                arguments["target_frequency_mhz"] = json!(f);
            }
            let trans_resp = server
                .handle_request(json!({
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "method": "tools/call",
                    "params": {
                        "name": "trigger_transition",
                        "arguments": arguments
                    }
                }))
                .await
                .expect("trigger_transition response");
            assert_eq!(
                trans_resp["result"]["isError"], false,
                "trigger_transition style '{style}' failed"
            );
        }
    }
}
