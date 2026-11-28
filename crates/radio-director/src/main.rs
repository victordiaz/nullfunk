#![forbid(unsafe_code)]

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};

use nullfunk_radio_director::fallback::{CurrentStationState, generate_directive};
use nullfunk_radio_director::llm::{SlmClient, format_slm_user_prompt};
use nullfunk_radio_director::mcp_client::McpAudioClient;
use nullfunk_radio_director::memory::DialMemory;
use nullfunk_radio_director::schedule::{BROADCAST_CHANNELS, ShowScheduler, find_channel_by_genre};
use nullfunk_radio_director::schema::DjDirective;
use nullfunk_radio_director::translator::translate_directive;
use nullfunk_radio_director::world::{Weather, WorldState};

#[derive(Parser)]
#[command(
    name = "nullfunk-director",
    version,
    about = "NULLFUNK NF-01 v2 — Autonomous 28-genre mood/atmosphere station-brain & MCP Radio Director (Team techno-oligarchs)"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Launch audio-engine over MCP stdio and run the autonomous wasteland broadcast loop
    Run {
        /// Path to the audio-engine binary (defaults to `nullfunk` on PATH)
        #[arg(long, default_value = "nullfunk")]
        engine_bin: PathBuf,
        /// Pass --no-audio to audio-engine MCP server (headless mode)
        #[arg(long, default_value_t = false)]
        no_audio: bool,
        /// Skip local llama-server HTTP calls and use the deterministic offline heuristic director
        #[arg(long, default_value_t = false)]
        offline_only: bool,
        /// Initial broadcast genre slug (one of the 28 canonical genres)
        #[arg(long, default_value = "lofi-hiphop")]
        genre: String,
        /// Seconds between autonomous world-clock & show-arc ticks
        #[arg(long, default_value_t = 12)]
        tick_secs: u64,
        /// Bars advanced per autonomous tick
        #[arg(long, default_value_t = 4)]
        bars_per_tick: u32,
    },
    /// Run a single directive cycle (prints SLM prompt, validated DjDirective, and MCP tool calls)
    Direct {
        /// Survivor field log, mood/synesthetic request, or tactical DJ prompt
        #[arg(long)]
        prompt: String,
        /// Skip local llama-server HTTP calls and use the deterministic offline heuristic director
        #[arg(long, default_value_t = false)]
        offline_only: bool,
        /// Dry-run: print prompt, DjDirective JSON, and MCP tool calls without spawning audio-engine
        #[arg(long, default_value_t = false)]
        dry_run: bool,
        /// Path to the audio-engine binary when not using --dry-run
        #[arg(long, default_value = "nullfunk")]
        engine_bin: PathBuf,
        /// Pass --no-audio to audio-engine when not using --dry-run
        #[arg(long, default_value_t = false)]
        no_audio: bool,
        /// Current broadcast genre context (one of the 28 canonical genres)
        #[arg(long, default_value = "lofi-hiphop")]
        genre: String,
        /// Optional weather override: clear, ashrain, dustwind, ionospherestorm
        #[arg(long)]
        weather: Option<String>,
    },
    /// Print the current wasteland WorldState and all 28 Mood/Atmosphere Broadcast Channels
    Status {
        /// Optional number of ticks to advance the wasteland simulation before printing
        #[arg(long, default_value_t = 0)]
        advance_ticks: u32,
    },
}

async fn resolve_directive(
    request: &str,
    current: &CurrentStationState,
    world: &WorldState,
    memory: &DialMemory,
    slm: Option<&SlmClient>,
) -> (String, DjDirective, &'static str) {
    let slm_prompt = format_slm_user_prompt(
        &current.genre,
        current.bpm,
        &current.key,
        current.energy,
        world.weather.as_str(),
        request,
    );

    if let Some(client) = slm {
        match client.request_directive(&slm_prompt).await {
            Ok(dir) => return (slm_prompt, dir, "distil-slm"),
            Err(err) => {
                eprintln!(
                    "[director] SLM unavailable ({err}); engaging offline heuristic director."
                );
            }
        }
    }

    let dir = generate_directive(request, current, world, memory);
    (slm_prompt, dir, "offline-heuristic")
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Status { advance_ticks } => {
            let mut world = WorldState::default();
            for _ in 0..advance_ticks {
                world.advance_tick();
            }
            print_status(&world);
        }
        Commands::Direct {
            prompt,
            offline_only,
            dry_run,
            engine_bin,
            no_audio,
            genre,
            weather,
        } => {
            let mut world = WorldState::default();
            if let Some(w_str) = weather
                && let Some(w) = Weather::parse(&w_str)
            {
                world.weather = w;
            }
            let channel = find_channel_by_genre(&genre);
            let current = CurrentStationState::from_channel(channel);
            let memory = DialMemory::default();
            let slm = if offline_only {
                None
            } else {
                SlmClient::from_env().ok()
            };

            let (slm_prompt, directive, source) =
                resolve_directive(&prompt, &current, &world, &memory, slm.as_ref()).await;
            let mcp_calls = translate_directive(&directive, &world, Some(&prompt));

            println!("=== NULLFUNK NF-01 DIRECTOR v2 ({source}) ===");
            println!(
                "World: Day {} | {} | Battery {}%",
                world.day_count,
                world.summary_tag(),
                world.battery_pct
            );
            println!("\n--- SLM User Prompt ---\n{slm_prompt}");
            println!(
                "\n--- Validated DjDirective JSON ---\n{}",
                serde_json::to_string_pretty(&directive)?
            );
            println!(
                "\n--- Emitted MCP Tool Calls ({}) ---\n{}",
                mcp_calls.len(),
                serde_json::to_string_pretty(&mcp_calls)?
            );

            if !dry_run {
                let mut mcp = McpAudioClient::spawn(&engine_bin, no_audio).await?;
                for call in &mcp_calls {
                    let reply = mcp.execute_tool_call(call).await?;
                    println!("\n[mcp <- {}] {}", call.tool, reply);
                }
                mcp.shutdown().await?;
            }
        }
        Commands::Run {
            engine_bin,
            no_audio,
            offline_only,
            genre,
            tick_secs,
            bars_per_tick,
        } => {
            run_broadcast_loop(
                engine_bin,
                no_audio,
                offline_only,
                genre,
                tick_secs.max(1),
                bars_per_tick.max(1),
            )
            .await?;
        }
    }

    Ok(())
}

async fn run_broadcast_loop(
    engine_bin: PathBuf,
    no_audio: bool,
    offline_only: bool,
    initial_genre: String,
    tick_secs: u64,
    bars_per_tick: u32,
) -> Result<()> {
    let mut world = WorldState::default();
    let mut scheduler = ShowScheduler::default();
    let mut memory = DialMemory::default();
    let slm = if offline_only {
        None
    } else {
        SlmClient::from_env().ok()
    };

    let init_channel = find_channel_by_genre(&initial_genre);
    let mut current = CurrentStationState::from_channel(init_channel);

    let mut mcp = McpAudioClient::spawn(&engine_bin, no_audio).await?;
    let init_directive = generate_directive(init_channel.genre, &current, &world, &memory);
    apply_and_log(
        &mut mcp,
        &init_directive,
        &world,
        None,
        &mut current,
        &mut memory,
        "boot",
    )
    .await;
    let _ = mcp.get_radio_state().await;

    println!(
        "NULLFUNK NF-01 DIRECTOR v2 ONLINE | Day {} | {} | Channel: {} ({})",
        world.day_count,
        world.summary_tag(),
        current.genre,
        init_channel.callsign
    );
    println!("Type a mood, synesthetic vibe, or survivor field log and press Enter (or Ctrl+C):");

    let stdin = tokio::io::stdin();
    let mut stdin_lines = BufReader::new(stdin).lines();
    let mut interval = tokio::time::interval(Duration::from_secs(tick_secs));
    interval.tick().await; // consume immediate first tick

    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                println!("\n[director] Shutting down NULLFUNK NF-01 relay...");
                break;
            }
            _ = interval.tick() => {
                world.advance_tick();
                if let Some(cue) = scheduler.advance_bars(bars_per_tick) {
                    let shift_prompt = scheduler.build_shift_prompt(
                        &cue,
                        &world,
                        &current.genre,
                        current.bpm,
                        &current.key,
                        &memory,
                    );
                    let (_, directive, source) =
                        resolve_directive(&shift_prompt, &current, &world, &memory, slm.as_ref()).await;
                    apply_and_log(&mut mcp, &directive, &world, None, &mut current, &mut memory, source).await;
                } else {
                    let (rain, night, static_floor, tape_creep) = world.dsp_modulation();
                    let _ = mcp.set_radio_macros(serde_json::json!({
                        "rain": rain,
                        "night": night,
                        "radio_static": static_floor,
                        "tape_wear": tape_creep
                    })).await;
                    let _ = mcp.trigger_transition().await;
                }
            }
            line = stdin_lines.next_line() => {
                match line? {
                    Some(input) => {
                        let trimmed = input.trim();
                        if trimmed.is_empty() {
                            continue;
                        }
                        if trimmed.eq_ignore_ascii_case("quit") || trimmed.eq_ignore_ascii_case("exit") {
                            break;
                        }
                        if trimmed.eq_ignore_ascii_case("status") {
                            print_status(&world);
                            continue;
                        }
                        let (_, directive, source) =
                            resolve_directive(trimmed, &current, &world, &memory, slm.as_ref()).await;
                        apply_and_log(&mut mcp, &directive, &world, Some(trimmed), &mut current, &mut memory, source).await;
                    }
                    None => break,
                }
            }
        }
    }

    mcp.shutdown().await?;
    Ok(())
}

async fn apply_and_log(
    mcp: &mut McpAudioClient,
    directive: &DjDirective,
    world: &WorldState,
    user_prompt: Option<&str>,
    current: &mut CurrentStationState,
    memory: &mut DialMemory,
    source: &str,
) {
    let calls = translate_directive(directive, world, user_prompt);
    for call in &calls {
        if let Err(err) = mcp.execute_tool_call(call).await {
            eprintln!("[director] MCP call '{}' failed: {err}", call.tool);
        }
    }
    *current = CurrentStationState::from_directive(directive);
    memory.record(directive, &world.summary_tag());
    println!(
        "[{source} | {}] {} ({}, {} BPM, {}) -> \"{}\"",
        world.summary_tag(),
        directive.station_name,
        directive.genre,
        directive.bpm,
        directive.key,
        directive.dj_log
    );
}

fn print_status(world: &WorldState) {
    let (rain, night, static_floor, tape_creep) = world.dsp_modulation();
    println!("=== NULLFUNK NF-01 v2 — WASTELAND WORLD STATE ===");
    println!("Day {} | {}", world.day_count, world.summary_tag());
    println!(
        "Solar Battery: {}% | DSP Floor: rain={:.2}, night={:.2}, static={:.2}, tape_creep={:.2}",
        world.battery_pct, rain, night, static_floor, tape_creep
    );

    println!(
        "\n--- {} Mood/Atmosphere Broadcast Channels (Neighborhood Ring) ---",
        BROADCAST_CHANNELS.len()
    );
    for (idx, ch) in BROADCAST_CHANNELS.iter().enumerate() {
        let tags = ch.mood_tags.join(", ");
        println!(
            "  {:>2}. {:<15} | {:>3} BPM | {:<8} | E={:.2} | {:<32} | [{}]",
            idx + 1,
            ch.genre,
            ch.default_bpm,
            ch.default_key,
            ch.base_energy,
            ch.callsign,
            tags
        );
    }
}
