#!/usr/bin/env python3
"""
NULLFUNK NF-01 — Distil Labs Teacher Sample Generator & Strict Validator.

Generates Distil Labs fine-tuning JSONL pairs (`{"input": "...", "output": "<raw JSON>"}`)
aligned verbatim with `distil/job_description.json` and `labs/audio-engine/src/schema.rs`.

Supports 3 providers (zero external Python dependencies — stdlib only):
  1. --provider local-synth   : 100% offline persona-crafted generator (instant, deterministic)
  2. --provider gemini        : Google Gemini API (reads GEMINI_API_KEY from env or .env)
  3. --provider openai-compat : OpenAI-compatible teacher endpoint (OpenRouter, GLM, llama-server)
                                via TEACHER_API_URL, TEACHER_API_KEY, TEACHER_MODEL

Examples:
  python3 distil/generate_teacher_samples.py --provider local-synth --count 120 --out distil/teacher_samples.jsonl
  python3 distil/generate_teacher_samples.py --provider gemini --count 200 --out distil/teacher_samples.jsonl
  python3 distil/generate_teacher_samples.py --validate-only distil/dj_train.jsonl
"""

from __future__ import annotations

import argparse
import concurrent.futures
import json
import os
import random
import re
import sys
import threading
import time
import urllib.error
import urllib.request
from collections import Counter
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent
JOB_DESC_PATH = REPO_ROOT / "distil" / "job_description.json"
SEED_PATH = REPO_ROOT / "distil" / "dj_train.jsonl"

# Canonical 14-station NULLFUNK NF-01 band map (matches generator.rs & job_description.json 1:1)
STATIONS: list[dict[str, Any]] = [
    {
        "freq": 88.1,
        "name": "DRIFTWOOD 88 // ASH AMBIENT",
        "genre": "ambient",
        "bpm_range": (62, 82),
        "keys": ["F lydian", "C major", "D dorian", "A minor", "Eb major"],
        "energy_range": (0.12, 0.36),
        "cutoff_range": (900.0, 3400.0),
        "delay_range": (0.35, 0.68),
        "reverb_range": (0.62, 0.92),
        "default_mutes": ["drums"],
        "logs": [
            "Fog sitting low over the dry canal. Leaving the rhythm off until the wind shifts.",
            "Solar bank steady at fifty-eight percent. Just letting the antenna hum through the rain.",
            "Quiet watch on the east roof. Nothing moving on the horizon tonight.",
            "Ash drifting past the glass like snow. Keeping the signal soft till first light.",
            "Long night on the relay tower. Stay where it is warm; the dial is still awake.",
        ],
    },
    {
        "freq": 89.7,
        "name": "CONSERVATORY RUIN // CHAMBER FM",
        "genre": "classical",
        "bpm_range": (68, 106),
        "keys": ["D minor", "C major", "A minor", "Eb major", "F lydian"],
        "energy_range": (0.20, 0.48),
        "cutoff_range": (1600.0, 5200.0),
        "delay_range": (0.15, 0.38),
        "reverb_range": (0.52, 0.84),
        "default_mutes": ["drums"],
        "logs": [
            "Found another dry tape reel in the conservatory cellar. Still holds a tune.",
            "Cold dawn over the broken skylight. Dust motes hanging in the morning beam.",
            "Rain tapping the auditorium roof. Playing the last undamaged side of the archive.",
            "Quiet morning across the plaza. Remembering how the hall sounded when it was full.",
            "Wound the backup spring by hand. A little flutter left in the keys, still standing.",
        ],
    },
    {
        "freq": 91.3,
        "name": "RUSTY TAPE // LO-FI SHELTER",
        "genre": "lofi-hiphop",
        "bpm_range": (72, 88),
        "keys": ["D dorian", "C major", "A minor pentatonic", "Eb major", "G minor"],
        "energy_range": (0.24, 0.48),
        "cutoff_range": (1400.0, 3600.0),
        "delay_range": (0.24, 0.48),
        "reverb_range": (0.38, 0.68),
        "default_mutes": ["lead"],
        "logs": [
            "Ash rain on the corrugated roof. Kettle is warm and the shelter lamp is holding.",
            "Still awake at three in the morning. Keeping the porch light on across the static.",
            "Cleaned the cassette heads with ration alcohol. Warm enough to wait out the drizzle.",
            "Night watch is quiet in Sector Two. Let the rain do the talking for a while.",
            "Battery trickle-charge holding steady. Pulling a worn tape out of the tin box.",
        ],
    },
    {
        "freq": 92.8,
        "name": "VELVET BUNKER // SMOKE JAZZ",
        "genre": "jazz",
        "bpm_range": (88, 122),
        "keys": ["D dorian", "C mixolydian", "Eb major", "G minor", "A minor"],
        "energy_range": (0.36, 0.62),
        "cutoff_range": (2400.0, 6200.0),
        "delay_range": (0.18, 0.38),
        "reverb_range": (0.35, 0.62),
        "default_mutes": [],
        "logs": [
            "Late shift at the old hotel repeater. Neon sign is dead, vacuum tubes still glow.",
            "Dusk settling over the avenue. Pouring the last cup of chicory coffee on air.",
            "Warm tube hum in the stairwell. Someone left this reel spinning back in thirty-four.",
            "Rain streaks on the lobby window. Keeping the midnight lounge open for one listener.",
            "Easy night down in the velvet bunker. No rush anywhere left in the city.",
        ],
    },
    {
        "freq": 94.2,
        "name": "BUNKER 04 // BERLIN DUST",
        "genre": "berlin-techno",
        "bpm_range": (128, 140),
        "keys": ["F minor", "E phrygian", "A minor", "G minor", "C minor"],
        "energy_range": (0.68, 0.90),
        "cutoff_range": (2600.0, 8800.0),
        "delay_range": (0.25, 0.48),
        "reverb_range": (0.22, 0.45),
        "default_mutes": [],
        "logs": [
            "Generator kicked back in down in Bunker Four. Concrete walls shaking dust off the pipes.",
            "Dust storm clearing over the east viaduct. Headlamps on, moving fast before curfew.",
            "Sub-basement power bank hit ninety percent. Berlin never really stopped knocking.",
            "Cold iron corridor beneath the S-Bahn. Steady pulse to keep your boots moving.",
            "Wind howling through the ventilation shaft. Locking the bulkhead and riding out the night.",
        ],
    },
    {
        "freq": 95.6,
        "name": "SUB-BASEMENT // DUB ECHO",
        "genre": "dub-techno",
        "bpm_range": (114, 124),
        "keys": ["F minor", "G minor", "D dorian", "C minor", "A minor"],
        "energy_range": (0.46, 0.68),
        "cutoff_range": (1200.0, 3800.0),
        "delay_range": (0.58, 0.86),
        "reverb_range": (0.48, 0.78),
        "default_mutes": ["lead"],
        "logs": [
            "Water dripping somewhere deep in the flood tunnel. Echoes travel three blocks down here.",
            "Fog rolling off the river into the sub-basement. Letting the shadows stretch out.",
            "Generator humming low behind the blast door. Good frequency for night scavenging.",
            "Heavy mist over the concrete docks. Signal bouncing off empty grain silos.",
            "Stepping down from the main floor to the cellar relay. Deep, dry, and sheltered.",
        ],
    },
    {
        "freq": 97.1,
        "name": "ACID REACTOR // 303 SECTOR",
        "genre": "acid-house",
        "bpm_range": (122, 132),
        "keys": ["E phrygian", "A minor", "F minor", "G minor", "D minor"],
        "energy_range": (0.68, 0.88),
        "cutoff_range": (1800.0, 7200.0),
        "delay_range": (0.28, 0.50),
        "reverb_range": (0.20, 0.42),
        "default_mutes": [],
        "logs": [
            "Coolant pump rattling in Sector Three. Silver box on the workbench still bites back.",
            "Static sparks off the copper busbar. Turning the warehouse floor lamps back on.",
            "Found a dry crate of batteries behind the substation. Time to wake the basement up.",
            "Ozone smell after the lightning pass. The old silver sequencer refuses to die.",
            "Pressure gauges in the green. Pushing the relay hot while the cells have charge.",
        ],
    },
    {
        "freq": 98.5,
        "name": "SOLAR ROOFTOP // WAREHOUSE FM",
        "genre": "house",
        "bpm_range": (118, 128),
        "keys": ["C major", "C mixolydian", "D dorian", "F lydian", "A minor"],
        "energy_range": (0.60, 0.82),
        "cutoff_range": (4200.0, 11500.0),
        "delay_range": (0.22, 0.42),
        "reverb_range": (0.26, 0.48),
        "default_mutes": [],
        "logs": [
            "Sun broke through the haze over the rooftop panels. Batteries charging fast today.",
            "Clear sky for the first time all week. Airing out the blankets on the fire escape.",
            "Warm breeze coming off the empty stadium. Good afternoon to fix the water filter.",
            "Gold light across the rusted cranes. Still plenty of daylight left to get things done.",
            "Panels humming at full tilt. Sending a bright signal across the quiet rooftops.",
        ],
    },
    {
        "freq": 100.1,
        "name": "HORIZON RELAY // MELODIC PULSE",
        "genre": "melodic-techno",
        "bpm_range": (120, 128),
        "keys": ["A minor", "F minor", "D minor", "G minor", "C minor"],
        "energy_range": (0.58, 0.80),
        "cutoff_range": (3200.0, 9200.0),
        "delay_range": (0.36, 0.58),
        "reverb_range": (0.42, 0.68),
        "default_mutes": [],
        "logs": [
            "Watching the orange dusk fade past the ridge relay. Long road ahead tomorrow.",
            "Stars showing through the northern break in the clouds. Signal carrying far tonight.",
            "Climbing the watchtower stairs at sundown. Everything looks peaceful from up here.",
            "Beacon blinking steady on the high mast. Keeping a line open toward the coast.",
            "Twilight wind across the empty ring road. Moving forward, one mile at a time.",
        ],
    },
    {
        "freq": 101.7,
        "name": "NEON WASTELAND // OUTRUN 84",
        "genre": "synthwave",
        "bpm_range": (100, 118),
        "keys": ["A minor", "D minor", "C minor", "E minor", "F lydian"],
        "energy_range": (0.56, 0.78),
        "cutoff_range": (4500.0, 12500.0),
        "delay_range": (0.32, 0.54),
        "reverb_range": (0.38, 0.64),
        "default_mutes": [],
        "logs": [
            "Found a dusty arcade cabinet still humming off a car battery. Pink sky at dusk.",
            "Empty highway stretching out past the tollbooth. Dashboard lights glowing amber.",
            "Magenta sunset reflecting off cracked solar glass. Feels like nineteen-eighty-four.",
            "Cruising the perimeter fence on the old e-bike. Warm static on the handlebars.",
            "Neon tubes flickering in the shuttered mall. Nostalgia travels well on shortwave.",
        ],
    },
    {
        "freq": 103.2,
        "name": "IRON BRIDGE // GRIT ROCK",
        "genre": "rock",
        "bpm_range": (108, 136),
        "keys": ["E minor", "A minor pentatonic", "D minor", "C mixolydian", "G minor"],
        "energy_range": (0.72, 0.92),
        "cutoff_range": (4800.0, 12800.0),
        "delay_range": (0.14, 0.30),
        "reverb_range": (0.20, 0.40),
        "default_mutes": [],
        "logs": [
            "Wind rattling the cables on the iron bridge. Turning the amp up to drown out the gale.",
            "Hauling scrap steel back before dark. Need something loud to keep the shoulders warm.",
            "Rust and grit in the speakers, still kicks like a mule. Standing ground on the overpass.",
            "Storm clouds stacking behind the rail yard. Cranking the garage transmitter wide open.",
            "Sparks from the angle grinder in the workshop. Loud enough to wake the empty street.",
        ],
    },
    {
        "freq": 104.8,
        "name": "CONCRETE SUB // 808 TRAP",
        "genre": "trap",
        "bpm_range": (132, 148),
        "keys": ["F minor", "C minor", "G minor", "E phrygian", "D minor"],
        "energy_range": (0.64, 0.86),
        "cutoff_range": (3200.0, 9600.0),
        "delay_range": (0.24, 0.44),
        "reverb_range": (0.28, 0.52),
        "default_mutes": [],
        "logs": [
            "Low rumble echoing through the parking deck. Checking the perimeter locks at midnight.",
            "Flooded underpass reflecting the flare light. Heavy steps through the dark concrete.",
            "Cold air rolling through the subway concourse. Keeping eyes sharp on the shadow line.",
            "Tunnels stay dry when the ash rain hits. Sub-floor speakers rattling the rebar.",
            "Night patrol around the depot fence. Steady nerves and a full lantern battery.",
        ],
    },
    {
        "freq": 106.3,
        "name": "FAULTLINE // WOBBLE DUB",
        "genre": "dubstep",
        "bpm_range": (138, 144),
        "keys": ["F minor", "E phrygian", "G minor", "D minor", "C minor"],
        "energy_range": (0.72, 0.92),
        "cutoff_range": (1400.0, 6800.0),
        "delay_range": (0.34, 0.56),
        "reverb_range": (0.36, 0.62),
        "default_mutes": [],
        "logs": [
            "Seismic tremor rattled the shelves in Block Six. Heavy air before the storm breaks.",
            "Ionosphere crackling across the upper dial. Holding onto the railing till it passes.",
            "Thunderheads stacked over the quarry. Deep pressure drop in the bunker barometer.",
            "Transformers groaning down by the faultline. Brace the antenna guy-wires.",
            "Dark sky at noon over the industrial ring. Something heavy rolling in from the west.",
        ],
    },
    {
        "freq": 107.7,
        "name": "SOLAR FLARE // BREAKCORE DNB",
        "genre": "drum-and-bass",
        "bpm_range": (168, 178),
        "keys": ["F minor", "E phrygian", "A minor", "G minor", "D minor"],
        "energy_range": (0.82, 0.98),
        "cutoff_range": (5500.0, 14500.0),
        "delay_range": (0.22, 0.42),
        "reverb_range": (0.22, 0.46),
        "default_mutes": [],
        "logs": [
            "Solar flare spiking the rooftop dish! Sprinting back to the hatch before the static peaks.",
            "Geomagnetic aurora lighting up the whole sky. Every needle on the console is pinned.",
            "Flash storm hit the northern ridge. Running flat out with the pack strapped tight.",
            "Antenna arcing blue in the dry wind. Riding the surge before the breaker trips.",
            "Red sky over the relay mast. Heart racing, boots flying down the stairwell.",
        ],
    },
]

VALID_GENRES = {s["genre"] for s in STATIONS}
VALID_FILTER_MODES = {"low_pass", "high_pass", "band_pass", "notch"}
VALID_ROLES = {"drums", "bass", "chords", "pad", "arp", "lead", "dub-stab"}
REQUIRED_FIELDS = {
    "station_name",
    "dj_log",
    "genre",
    "frequency_mhz",
    "bpm",
    "key",
    "energy",
    "mutation_rate",
    "filter_mode",
    "filter_cutoff",
    "filter_resonance",
    "radio_static",
    "tape_wear",
    "delay_mix",
    "reverb_mix",
    "transition_bars",
    "muted_roles",
}

# Forbidden DSP/technical jargon in dj_log (enforces understated in-world voice)
DSP_JARGON_RE = re.compile(
    r"\b(bpm|hz|khz|cutoff|resonance|low_pass|high_pass|band_pass|notch|dsp|lfo|filter sweep|self-oscillation|waveform|oscillator)\b",
    re.IGNORECASE,
)

WEATHERS = ["Clear", "AshRain", "DustWind", "IonosphereStorm"]


def load_dotenv(path: Path) -> None:
    if not path.exists():
        return
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, val = line.split("=", 1)
        key = key.strip()
        val = val.strip().strip('"').strip("'")
        if key and key not in os.environ:
            os.environ[key] = val


def strip_markdown_fences(text: str) -> str:
    s = text.strip()
    if s.startswith("```"):
        lines = s.splitlines()
        if len(lines) >= 2:
            lines = lines[1:]
            if lines and lines[-1].strip().startswith("```"):
                lines = lines[:-1]
            s = "\n".join(lines).strip()
    return s


def validate_directive(obj: Any, *, strict_no_jargon: bool = True) -> list[str]:
    errors: list[str] = []
    if not isinstance(obj, dict):
        return ["output is not a JSON object"]

    missing = REQUIRED_FIELDS - set(obj.keys())
    if missing:
        errors.append(f"missing fields: {sorted(missing)}")
    extra = set(obj.keys()) - REQUIRED_FIELDS
    if extra:
        errors.append(f"extra fields: {sorted(extra)}")
    if errors:
        return errors

    sn = obj["station_name"]
    if not isinstance(sn, str) or not sn.strip() or len(sn) > 64:
        errors.append("station_name must be non-empty string <= 64 chars")

    dl = obj["dj_log"]
    if not isinstance(dl, str) or not dl.strip() or len(dl) > 200:
        errors.append("dj_log must be non-empty string <= 200 chars")
    elif strict_no_jargon and DSP_JARGON_RE.search(dl):
        errors.append(f"dj_log contains forbidden DSP jargon: {dl!r}")

    if obj["genre"] not in VALID_GENRES:
        errors.append(f"invalid genre: {obj['genre']!r}")

    def check_float(field: str, lo: float, hi: float) -> None:
        v = obj[field]
        if not isinstance(v, (int, float)) or isinstance(v, bool) or not (lo <= float(v) <= hi):
            errors.append(f"{field}={v!r} out of bounds [{lo}, {hi}]")

    def check_int(field: str, lo: int, hi: int) -> None:
        v = obj[field]
        if not isinstance(v, int) or isinstance(v, bool) or not (lo <= v <= hi):
            errors.append(f"{field}={v!r} must be int in [{lo}, {hi}]")

    check_float("frequency_mhz", 87.5, 108.0)
    check_int("bpm", 55, 180)
    if not isinstance(obj["key"], str) or not obj["key"].strip():
        errors.append("key must be non-empty string")
    for f in ("energy", "mutation_rate", "radio_static", "tape_wear", "delay_mix", "reverb_mix"):
        check_float(f, 0.0, 1.0)
    if obj["filter_mode"] not in VALID_FILTER_MODES:
        errors.append(f"invalid filter_mode: {obj['filter_mode']!r}")
    check_float("filter_cutoff", 80.0, 18000.0)
    check_float("filter_resonance", 0.0, 0.85)
    check_int("transition_bars", 1, 8)

    mr = obj["muted_roles"]
    if not isinstance(mr, list) or any(r not in VALID_ROLES for r in mr):
        errors.append(f"invalid muted_roles: {mr!r}")

    return errors


def validate_input_format(inp: str) -> list[str]:
    errs: list[str] = []
    if not isinstance(inp, str) or not inp.startswith("State: ") or "\nRequest: " not in inp:
        errs.append("input must match 'State: ...\\nRequest: ...'")
    return errs


def format_state(station: dict[str, Any], rng: random.Random, weather: str) -> str:
    bpm = rng.randint(*station["bpm_range"])
    key = rng.choice(station["keys"])
    energy = round(rng.uniform(*station["energy_range"]), 2)
    return f"State: {station['freq']:.1f} MHz | {station['genre']} | {bpm} BPM | {key} | energy={energy:.2f} | weather={weather}"


def build_prompt_scenarios(count: int, seed: int) -> list[tuple[str, dict[str, Any], str]]:
    """Build diverse (input_prompt, target_station, scenario_kind) tuples."""
    rng = random.Random(seed)

    emotional_requests = [
        ("It's 3 AM and I can't sleep — keep me company while the ash rain falls", "lofi-hiphop"),
        ("Just stay quiet with me while this storm passes over the shelter", "ambient"),
        ("Remind me of a warm afternoon before the airwaves died", "house"),
        ("I'm alone in the observatory watching the rain — something fragile and human", "classical"),
        ("Late night, pouring the last cup of coffee by lantern light", "jazz"),
        ("Need steady focus to repair the water purifier down in the bunker", "dub-techno"),
        ("Headlamps on, moving fast through the ruins before curfew", "berlin-techno"),
        ("Solar flare just lit up the sky, sprinting back to the hatch!", "drum-and-bass"),
        ("Pink sunset over the cracked highway, feeling nostalgic for the eighties", "synthwave"),
        ("Hauling scrap metal across the iron bridge in the wind, give me grit", "rock"),
        ("Flooded parking deck patrol at midnight, heavy low end", "trap"),
        ("Barometer just dropped, something heavy rolling in over the quarry", "dubstep"),
        ("Found fresh batteries in the substation, wake up the acid basement", "acid-house"),
        ("Watching the stars clear above the ridge relay, hopeful and wide", "melodic-techno"),
        ("Feeling worn out after a long scavenge, warm tape and gentle keys", "lofi-hiphop"),
        ("The silence outside is too loud tonight, fill the room softly", "ambient"),
        ("Something hopeful and sunlit — the panels are finally charging", "house"),
        ("Smoky late-night corner booth energy, let the tape warble a bit", "jazz"),
        ("Need driving momentum to keep moving through the dust storm", "berlin-techno"),
        ("Deep foggy tunnel acoustics, lots of echo and sub warmth", "dub-techno"),
    ]

    tactical_requests = [
        "Drop the drums and leave just the haze for a tense breakdown",
        "Stay on this station, mute bass and drums, let the space bloom",
        "Bring all instruments back in and lift the energy steadily",
        "Keep this frequency, darken the tone and add heavy cassette wear",
        "Storm interference is spiking on the antenna — ride out the static without changing stations",
        "Strip out the lead and arp so I can think while repairing the radio",
        "Keep the groove here, make it more restless and evolving",
        "Pull the energy way down on this station for late-night watch",
    ]

    # Synesthetic / sensory 2–4 word quality prompts (colors, flavors, textures, places, vibes)
    synesthetic_curated = [
        ("salty green", "dub-techno"),
        ("spicy berlin", "berlin-techno"),
        ("fresh and nice", "house"),
        ("velvet rust", "jazz"),
        ("burnt honey", "lofi-hiphop"),
        ("cold copper", "ambient"),
        ("acid lemon", "acid-house"),
        ("neon peach", "synthwave"),
        ("wet asphalt", "berlin-techno"),
        ("bitter espresso", "jazz"),
        ("crisp mint", "house"),
        ("electric indigo", "melodic-techno"),
        ("warm wool", "lofi-hiphop"),
        ("frozen glass", "classical"),
        ("smoky amber", "dub-techno"),
        ("metallic static", "drum-and-bass"),
        ("heavy obsidian", "dubstep"),
        ("gritty iron", "rock"),
        ("midnight velvet", "trap"),
        ("sunburnt terracotta", "synthwave"),
        ("sour chrome", "acid-house"),
        ("foggy pine", "ambient"),
        ("dusty rose", "classical"),
        ("sharp ginger", "drum-and-bass"),
        ("sweet rainwater", "lofi-hiphop"),
        ("dark cardamom", "dub-techno"),
        ("bright citrus", "house"),
        ("raw concrete", "berlin-techno"),
    ]

    synesthetic_adjs = [
        "salty", "spicy", "fresh", "crispy", "velvet", "rusty", "smoky", "icy",
        "bitter", "sweet", "sour", "warm", "hollow", "electric", "dusty", "wet",
        "metallic", "soft", "sharp", "burnt", "silky", "heavy", "bright", "foggy",
    ]
    synesthetic_nouns = [
        ("green", "dub-techno"),
        ("berlin", "berlin-techno"),
        ("amber", "lofi-hiphop"),
        ("copper", "ambient"),
        ("citrus", "house"),
        ("neon", "synthwave"),
        ("espresso", "jazz"),
        ("glass", "classical"),
        ("chrome", "acid-house"),
        ("concrete", "berlin-techno"),
        ("indigo", "melodic-techno"),
        ("iron", "rock"),
        ("obsidian", "dubstep"),
        ("static", "drum-and-bass"),
        ("honey", "lofi-hiphop"),
        ("rain", "ambient"),
        ("sub", "trap"),
        ("mint", "house"),
    ]

    station_by_genre = {s["genre"]: s for s in STATIONS}
    scenarios: list[tuple[str, dict[str, Any], str]] = []

    for i in range(count):
        cur = rng.choice(STATIONS)
        weather = rng.choice(WEATHERS)
        state_line = format_state(cur, rng, weather)
        roll = i % 8

        if roll in (0, 1):
            # Synesthetic / sensory qualities (25% of dataset)
            if rng.random() < 0.45:
                req, target_genre = rng.choice(synesthetic_curated)
            else:
                adj = rng.choice(synesthetic_adjs)
                noun, target_genre = rng.choice(synesthetic_nouns)
                if rng.random() < 0.25:
                    adj2 = rng.choice(synesthetic_adjs)
                    req = f"{adj} and {adj2} {noun}" if adj2 != adj else f"{adj} {noun}"
                else:
                    req = f"{adj} {noun}"
            target = station_by_genre[target_genre]
            scenarios.append((f"{state_line}\nRequest: {req}", target, "synesthetic"))
        elif roll in (2, 3):
            # Emotional / scene survivor request (25%)
            req_text, target_genre = rng.choice(emotional_requests)
            target = station_by_genre[target_genre]
            suffixes = [
                "",
                " please.",
                " — keep it smooth.",
                " on the bunker speaker.",
                " while the battery holds.",
            ]
            req = req_text + rng.choice(suffixes)
            scenarios.append((f"{state_line}\nRequest: {req}", target, "emotional"))
        elif roll == 4:
            # Tactical single-station edit (preserves current freq & genre)
            req = rng.choice(tactical_requests)
            scenarios.append((f"{state_line}\nRequest: {req}", cur, "tactical"))
        elif roll in (5, 6):
            # Smooth AUTO-DJ SHIFT to a neighboring/compatible station (25%)
            cur_idx = STATIONS.index(cur)
            step = rng.choice([-2, -1, 1, 2])
            nxt_idx = max(0, min(len(STATIONS) - 1, cur_idx + step))
            if nxt_idx == cur_idx:
                nxt_idx = (cur_idx + 1) % len(STATIONS)
            target = STATIONS[nxt_idx]
            phase_hint = rng.choice(
                [
                    "late-night cooldown toward shelter warmth",
                    "gradual dawn energy lift as solar cells charge",
                    "smooth groove evolution into neighboring frequency",
                    "storm-front drift into deeper, echoing airwaves",
                ]
            )
            req = (
                f"AUTO-DJ SHIFT from {cur['freq']:.1f} MHz ({cur['genre']}) "
                f"-> smooth transition for {phase_hint}"
            )
            scenarios.append((f"{state_line}\nRequest: {req}", target, "auto_dj"))
        else:
            # Direct modal / atmospheric / station scan across all 14 stations
            target = STATIONS[i % len(STATIONS)]
            modal_key = rng.choice(target["keys"])
            req = rng.choice(
                [
                    f"Tune to {target['freq']:.1f} MHz in {modal_key}, match the {weather} outside",
                    f"Give me {target['genre']} colored in {modal_key} with worn tape character",
                    f"Scan toward {target['freq']:.1f} MHz — {weather} is hitting the rooftop dish",
                ]
            )
            scenarios.append((f"{state_line}\nRequest: {req}", target, "modal_station"))

    return scenarios


def synthesize_local_directive(
    inp: str, target: dict[str, Any], kind: str, rng: random.Random
) -> dict[str, Any]:
    lower = inp.lower()
    weather_storm = "ionospherestorm" in lower or "flare" in lower or "storm" in lower
    weather_rain = "ashrain" in lower or "rain" in lower
    weather_dust = "dustwind" in lower or "dust" in lower

    bpm = rng.randint(*target["bpm_range"])
    key = rng.choice(target["keys"])
    for k in target["keys"]:
        if k.lower() in lower:
            key = k
            break

    energy = round(rng.uniform(*target["energy_range"]), 2)
    mutation_rate = round(rng.uniform(0.22, 0.72), 2)
    filter_mode = "low_pass"
    filter_cutoff = round(rng.uniform(*target["cutoff_range"]), 1)
    filter_resonance = round(rng.uniform(0.10, 0.45), 2)
    radio_static = round(rng.uniform(0.08, 0.24), 2)
    tape_wear = round(rng.uniform(0.18, 0.48), 2)
    delay_mix = round(rng.uniform(*target["delay_range"]), 2)
    reverb_mix = round(rng.uniform(*target["reverb_range"]), 2)
    transition_bars = rng.choice([2, 4, 4, 6, 8])
    muted_roles = list(target["default_mutes"])
    dj_log = rng.choice(target["logs"])

    # Weather & tactical adjustments
    if weather_storm:
        radio_static = round(min(0.88, radio_static + rng.uniform(0.28, 0.48)), 2)
        filter_mode = rng.choice(["band_pass", "notch", "low_pass"])
    elif weather_rain:
        reverb_mix = round(min(0.92, reverb_mix + 0.12), 2)
        tape_wear = round(min(0.85, tape_wear + 0.14), 2)
    elif weather_dust:
        radio_static = round(min(0.65, radio_static + 0.15), 2)

    if target["genre"] == "acid-house":
        filter_resonance = round(rng.uniform(0.58, 0.80), 2)
    elif target["genre"] == "dubstep":
        filter_mode = rng.choice(["notch", "band_pass", "low_pass"])
        filter_resonance = round(rng.uniform(0.45, 0.72), 2)

    if kind == "tactical":
        transition_bars = rng.choice([1, 2, 4])
        if "drop the drums" in lower:
            muted_roles = ["drums"]
            filter_mode = "high_pass"
            filter_cutoff = round(rng.uniform(420.0, 950.0), 1)
            energy = round(max(0.18, energy * 0.55), 2)
            dj_log = "Pulling the floorboards out for a moment. Listening to the room breathe."
        elif "mute bass and drums" in lower:
            muted_roles = ["drums", "bass"]
            reverb_mix = round(min(0.92, reverb_mix + 0.22), 2)
            energy = round(max(0.15, energy * 0.45), 2)
            dj_log = "Holding the shelter steady. Leaving only the drifting haze on air."
        elif "bring all instruments back" in lower:
            muted_roles = []
            energy = round(min(0.95, energy + 0.20), 2)
            filter_mode = "low_pass"
            filter_cutoff = round(min(15500.0, filter_cutoff + 3200.0), 1)
            dj_log = "Power cells back in the green. Bringing every voice back into the room."
        elif "darken the tone" in lower or "cassette wear" in lower:
            filter_mode = "low_pass"
            filter_cutoff = round(rng.uniform(650.0, 1450.0), 1)
            tape_wear = round(rng.uniform(0.68, 0.90), 2)
            dj_log = "Tape capstan running warm and slow. Settling into the dusty corner of the dial."
        elif "interference is spiking" in lower:
            radio_static = round(rng.uniform(0.55, 0.82), 2)
            filter_mode = "band_pass"
            dj_log = "Geomagnetic squall over the mast. Holding this frequency through the crackle."
        elif "strip out the lead and arp" in lower:
            muted_roles = ["lead", "arp"]
            energy = round(max(0.25, energy * 0.72), 2)
            dj_log = "Clearing the bench so you can hear yourself think. Keeping the pulse warm."
        elif "more restless" in lower:
            mutation_rate = round(rng.uniform(0.76, 0.94), 2)
            dj_log = "The old relay is wandering tonight, finding new corners of the same memory."
        elif "way down" in lower:
            energy = round(rng.uniform(0.14, 0.28), 2)
            muted_roles = ["lead", "arp"]
            filter_cutoff = round(rng.uniform(1100.0, 2200.0), 1)
            dj_log = "Turning the lantern wick down low. Night watch still awake beside you."

    return {
        "station_name": target["name"],
        "dj_log": dj_log,
        "genre": target["genre"],
        "frequency_mhz": target["freq"],
        "bpm": bpm,
        "key": key,
        "energy": energy,
        "mutation_rate": mutation_rate,
        "filter_mode": filter_mode,
        "filter_cutoff": filter_cutoff,
        "filter_resonance": filter_resonance,
        "radio_static": radio_static,
        "tape_wear": tape_wear,
        "delay_mix": delay_mix,
        "reverb_mix": reverb_mix,
        "transition_bars": transition_bars,
        "muted_roles": muted_roles,
    }


def call_gemini(system_prompt: str, user_prompt: str, api_key: str, model: str) -> str:
    url = (
        f"https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent"
        f"?key={api_key}"
    )
    payload = {
        "system_instruction": {"parts": [{"text": system_prompt}]},
        "contents": [{"role": "user", "parts": [{"text": user_prompt}]}],
        "generationConfig": {
            "temperature": 0.65,
            "responseMimeType": "application/json",
        },
    }
    data = json.dumps(payload).encode("utf-8")
    last_err: Exception | None = None
    for attempt in range(4):
        req = urllib.request.Request(
            url,
            data=data,
            headers={"Content-Type": "application/json"},
            method="POST",
        )
        try:
            with urllib.request.urlopen(req, timeout=45) as resp:
                body = json.loads(resp.read().decode("utf-8"))
            return body["candidates"][0]["content"]["parts"][0]["text"]
        except urllib.error.HTTPError as exc:
            last_err = exc
            if exc.code in (429, 500, 502, 503, 504) and attempt < 3:
                time.sleep(1.5 * (2**attempt))
                continue
            raise
        except (urllib.error.URLError, TimeoutError) as exc:
            last_err = exc
            if attempt < 3:
                time.sleep(1.5 * (2**attempt))
                continue
            raise
    raise RuntimeError(f"Gemini call failed after retries: {last_err}")


def call_openai_compat(
    system_prompt: str, user_prompt: str, api_url: str, api_key: str, model: str
) -> str:
    payload = {
        "model": model,
        "temperature": 0.65,
        "messages": [
            {"role": "system", "content": system_prompt},
            {"role": "user", "content": user_prompt},
        ],
    }
    headers = {"Content-Type": "application/json"}
    if api_key:
        headers["Authorization"] = f"Bearer {api_key}"
    data = json.dumps(payload).encode("utf-8")
    last_err: Exception | None = None
    for attempt in range(4):
        req = urllib.request.Request(api_url, data=data, headers=headers, method="POST")
        try:
            with urllib.request.urlopen(req, timeout=45) as resp:
                body = json.loads(resp.read().decode("utf-8"))
            return body["choices"][0]["message"]["content"]
        except urllib.error.HTTPError as exc:
            last_err = exc
            if exc.code in (429, 500, 502, 503, 504) and attempt < 3:
                time.sleep(1.5 * (2**attempt))
                continue
            raise
        except (urllib.error.URLError, TimeoutError) as exc:
            last_err = exc
            if attempt < 3:
                time.sleep(1.5 * (2**attempt))
                continue
            raise
    raise RuntimeError(f"OpenAI-compat call failed after retries: {last_err}")


def validate_jsonl_file(path: Path) -> int:
    if not path.exists():
        print(f"ERROR: file not found: {path}", file=sys.stderr)
        return 1
    total = 0
    bad = 0
    genres: Counter[str] = Counter()
    filters: Counter[str] = Counter()
    for idx, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        if not line.strip():
            continue
        total += 1
        try:
            row = json.loads(line)
            inp_errs = validate_input_format(row.get("input", ""))
            out_raw = row.get("output", "")
            out_obj = json.loads(out_raw) if isinstance(out_raw, str) else out_raw
            out_errs = validate_directive(out_obj)
            if inp_errs or out_errs:
                bad += 1
                print(f"Line {idx}: INVALID -> {inp_errs + out_errs}", file=sys.stderr)
            else:
                genres[out_obj["genre"]] += 1
                filters[out_obj["filter_mode"]] += 1
        except Exception as exc:
            bad += 1
            print(f"Line {idx}: PARSE ERROR -> {exc}", file=sys.stderr)

    print(f"Validated {path}: {total - bad}/{total} valid ({bad} errors)")
    print(f"  Genres covered ({len(genres)}/14): {dict(sorted(genres.items()))}")
    print(f"  Filter modes ({len(filters)}/4): {dict(sorted(filters.items()))}")
    return 0 if bad == 0 else 1


def main() -> int:
    load_dotenv(REPO_ROOT / ".env")

    parser = argparse.ArgumentParser(
        description="Generate and validate NULLFUNK NF-01 Distil Labs teacher samples."
    )
    parser.add_argument(
        "--provider",
        choices=["local-synth", "gemini", "openai-compat"],
        default="local-synth",
        help="Teacher generation backend (default: local-synth).",
    )
    parser.add_argument("--count", type=int, default=120, help="Number of samples to generate.")
    parser.add_argument("--seed", type=int, default=20261128, help="Deterministic RNG seed.")
    parser.add_argument(
        "--include-seeds",
        action="store_true",
        default=True,
        help="Prepend validated hand-crafted rows from distil/dj_train.jsonl (default: true).",
    )
    parser.add_argument(
        "--out",
        type=Path,
        default=REPO_ROOT / "distil" / "teacher_samples.jsonl",
        help="Output JSONL path.",
    )
    parser.add_argument(
        "--validate-only",
        type=Path,
        default=None,
        help="Validate an existing JSONL file and exit.",
    )
    parser.add_argument(
        "--gemini-model",
        default=os.environ.get("GEMINI_MODEL", "gemini-2.5-flash"),
        help="Gemini model ID when --provider gemini.",
    )
    parser.add_argument(
        "--sleep-ms",
        type=int,
        default=50,
        help="Per-worker delay between API calls in ms for remote providers.",
    )
    parser.add_argument(
        "--workers",
        type=int,
        default=8,
        help="Concurrent worker threads for remote providers (default: 8).",
    )
    parser.add_argument(
        "--resume",
        action="store_true",
        help="Resume/append to an existing --out file without regenerating existing inputs.",
    )
    args = parser.parse_args()

    if args.validate_only is not None:
        return validate_jsonl_file(args.validate_only)

    job_desc = json.loads(JOB_DESC_PATH.read_text(encoding="utf-8"))
    system_prompt = job_desc["task_description"]

    rows: list[dict[str, str]] = []
    seen_inputs: set[str] = set()

    if args.resume and args.out.exists():
        for line in args.out.read_text(encoding="utf-8").splitlines():
            if not line.strip():
                continue
            row = json.loads(line)
            if row["input"] not in seen_inputs:
                seen_inputs.add(row["input"])
                rows.append({"input": row["input"], "output": row["output"]})
        print(f"Resuming from {args.out}: loaded {len(rows)} existing rows.")

    if args.include_seeds and SEED_PATH.exists():
        for line in SEED_PATH.read_text(encoding="utf-8").splitlines():
            if not line.strip():
                continue
            row = json.loads(line)
            if row["input"] not in seen_inputs:
                seen_inputs.add(row["input"])
                rows.append({"input": row["input"], "output": row["output"]})

    needed = max(0, args.count - len(rows))
    scenarios = build_prompt_scenarios(max(needed * 2, 100), args.seed)
    pending: list[tuple[str, dict[str, Any], str]] = []
    queued_inputs = set(seen_inputs)
    for item in scenarios:
        if item[0] not in queued_inputs:
            queued_inputs.add(item[0])
            pending.append(item)

    gemini_key = os.environ.get("GEMINI_API_KEY", "").strip()
    teacher_url = os.environ.get("TEACHER_API_URL", "http://127.0.0.1:8080/v1/chat/completions")
    teacher_key = os.environ.get("TEACHER_API_KEY", "").strip()
    teacher_model = os.environ.get("TEACHER_MODEL", "qwen3.5-2b")

    if args.provider == "gemini" and not gemini_key:
        print("ERROR: GEMINI_API_KEY is not set in environment or .env", file=sys.stderr)
        return 1

    args.out.parent.mkdir(parents=True, exist_ok=True)
    # Write initial seed/resumed rows first so incremental appends are crash-safe
    with args.out.open("w", encoding="utf-8") as fh:
        for row in rows:
            fh.write(json.dumps(row, ensure_ascii=False) + "\n")

    rejected = 0
    if args.provider == "local-synth":
        rng = random.Random(args.seed + 7)
        with args.out.open("a", encoding="utf-8") as fh:
            for inp, target, kind in pending:
                if len(rows) >= args.count:
                    break
                directive = synthesize_local_directive(inp, target, kind, rng)
                if validate_directive(directive):
                    rejected += 1
                    continue
                row = {
                    "input": inp,
                    "output": json.dumps(directive, separators=(",", ":"), ensure_ascii=False),
                }
                rows.append(row)
                fh.write(json.dumps(row, ensure_ascii=False) + "\n")
    else:
        lock = threading.Lock()
        workers = max(1, args.workers)

        def process_one(item: tuple[str, dict[str, Any], str]) -> dict[str, str] | None:
            inp, _target, _kind = item
            try:
                if args.provider == "gemini":
                    raw = call_gemini(system_prompt, inp, gemini_key, args.gemini_model)
                else:
                    raw = call_openai_compat(
                        system_prompt, inp, teacher_url, teacher_key, teacher_model
                    )
                if args.sleep_ms > 0:
                    time.sleep(args.sleep_ms / 1000.0)
                directive = json.loads(strip_markdown_fences(raw))
                errs = validate_directive(directive)
                if errs:
                    return None
                return {
                    "input": inp,
                    "output": json.dumps(directive, separators=(",", ":"), ensure_ascii=False),
                }
            except Exception as exc:
                print(f"[warn] skipped sample ({exc})", file=sys.stderr)
                return None

        batch_limit = min(len(pending), int(needed * 1.35) + workers)
        with args.out.open("a", encoding="utf-8") as fh:
            with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
                for res in pool.map(process_one, pending[:batch_limit]):
                    with lock:
                        if len(rows) >= args.count:
                            break
                        if res is None:
                            rejected += 1
                            continue
                        rows.append(res)
                        fh.write(json.dumps(res, ensure_ascii=False) + "\n")
                        fh.flush()
                        if len(rows) % 50 == 0 or len(rows) == args.count:
                            print(
                                f"[progress] {len(rows)}/{args.count} valid (rejected={rejected})",
                                flush=True,
                            )

    print(
        f"Wrote {len(rows)} teacher samples to {args.out} "
        f"(provider={args.provider}, rejected={rejected})."
    )
    return validate_jsonl_file(args.out)


if __name__ == "__main__":
    raise SystemExit(main())
