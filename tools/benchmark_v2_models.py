#!/usr/bin/env python3
"""
NULLFUNK NF-01 v2 Model Benchmark Suite.

Evaluates fine-tuned Distil Labs v2 GGUF models against the strict 16-field
frequency-free 28-genre DjDirective contract on both Vulkan GPU and CPU via
local llama-server.

Usage:
    python3 tools/benchmark_v2_models.py --models-dir ~/Desktop/Hackathon --out distil/benchmark_v2_results.json
"""

from __future__ import annotations

import argparse
import glob
import json
import os
import re
import signal
import statistics
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any

DJ_SYSTEM_PROMPT = """You are NULLFUNK NF-01, an autonomous post-apocalyptic mood and atmosphere radio DJ and live synthesizer director. Given a listener request (emotional, synesthetic, tactical, or autonomous shift trigger) and the current broadcast state, output a single raw JSON DjDirective object that steers the endless generative audio engine.

Strict schema (16 fields):
{
  "station_name": string (non-empty, <= 64 chars, evocative salvage/post-apocalyptic channel callsign),
  "dj_log": string (non-empty, <= 200 chars, short atmospheric in-world DJ broadcast transmission, no DSP jargon),
  "genre": "ambient" | "dark-ambient" | "drone" | "classical" | "neo-classical" | "lofi-hiphop" | "jazz" | "bossa-nova" | "soul-funk" | "reggae-dub" | "downtempo" | "afrobeat" | "berlin-techno" | "minimal-techno" | "dub-techno" | "acid-house" | "house" | "deep-house" | "melodic-techno" | "synthwave" | "vaporwave" | "shoegaze" | "post-rock" | "rock" | "trap" | "dubstep" | "drum-and-bass" | "liquid-dnb",
  "bpm": integer (55..=180 matching the chosen genre),
  "key": string (non-empty musical key e.g. "F minor", "C major"),
  "energy": number (0.0..=1.0),
  "mutation_rate": number (0.0..=1.0),
  "filter_mode": "low_pass" | "high_pass" | "band_pass" | "notch",
  "filter_cutoff": number (80.0..=18000.0),
  "filter_resonance": number (0.0..=0.85),
  "radio_static": number (0.0..=1.0),
  "tape_wear": number (0.0..=1.0),
  "delay_mix": number (0.0..=1.0),
  "reverb_mix": number (0.0..=1.0),
  "transition_bars": integer (1..=8),
  "muted_roles": array of subset of ["drums","bass","chords","pad","arp","lead","dub-stab"]
}

Rules:
- Map mood, emotion, synesthetic imagery, weather, and tactical requests cleanly across the 28 genres.
- Match bpm, key, filter, and texture to the requested atmosphere and genre.
- Keep dj_log evocative, concise, and in-character as a solar-powered bunker pirate radio AI with zero technical DSP jargon.
- Output ONLY the raw JSON object. No markdown fences, no commentary."""

REQUIRED_FIELDS = {
    "station_name",
    "dj_log",
    "genre",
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

VALID_GENRES = {
    "ambient": (55, 95),
    "dark-ambient": (55, 95),
    "drone": (55, 85),
    "classical": (55, 130),
    "neo-classical": (55, 125),
    "lofi-hiphop": (68, 96),
    "jazz": (70, 155),
    "bossa-nova": (95, 145),
    "soul-funk": (88, 126),
    "reggae-dub": (64, 96),
    "downtempo": (70, 108),
    "afrobeat": (98, 130),
    "berlin-techno": (122, 148),
    "minimal-techno": (118, 136),
    "dub-techno": (110, 130),
    "acid-house": (116, 136),
    "house": (115, 132),
    "deep-house": (112, 128),
    "melodic-techno": (116, 134),
    "synthwave": (85, 132),
    "vaporwave": (60, 105),
    "shoegaze": (85, 140),
    "post-rock": (68, 135),
    "rock": (95, 160),
    "trap": (62, 165),
    "dubstep": (128, 150),
    "drum-and-bass": (158, 180),
    "liquid-dnb": (158, 180),
}

VALID_FILTER_MODES = {"low_pass", "high_pass", "band_pass", "notch"}
VALID_TRACK_ROLES = {"drums", "bass", "chords", "pad", "arp", "lead", "dub-stab"}

JARGON_RE = re.compile(
    r"\b(bpm|hz|khz|cutoff|resonance|low[_ -]?pass|high[_ -]?pass|band[_ -]?pass|notch|"
    r"reverb|delay_mix|tape_wear|radio_static|filter|lfo|oscillator|synth|dsp|sidechain|db)\b",
    re.IGNORECASE,
)

TEST_CASES: list[dict[str, Any]] = [
    # --- 6 Synesthetic 2-3 word vibes ---
    {
        "id": "syn_salty_green",
        "category": "synesthetic",
        "state": "lofi-hiphop | 82 BPM | C major | energy=0.42 | weather=AshRain",
        "request": "salty green",
    },
    {
        "id": "syn_spicy_berlin",
        "category": "synesthetic",
        "state": "ambient | 68 BPM | A minor | energy=0.28 | weather=Clear",
        "request": "spicy berlin",
    },
    {
        "id": "syn_fresh_nice",
        "category": "synesthetic",
        "state": "dark-ambient | 62 BPM | D minor | energy=0.25 | weather=Dawn",
        "request": "fresh and nice",
    },
    {
        "id": "syn_velvet_rust",
        "category": "synesthetic",
        "state": "berlin-techno | 132 BPM | F minor | energy=0.78 | weather=DustWind",
        "request": "velvet rust",
    },
    {
        "id": "syn_foggy_pine",
        "category": "synesthetic",
        "state": "house | 122 BPM | G minor | energy=0.66 | weather=AshRain",
        "request": "foggy pine",
    },
    {
        "id": "syn_burnt_honey",
        "category": "synesthetic",
        "state": "minimal-techno | 126 BPM | C minor | energy=0.60 | weather=Dusk",
        "request": "burnt honey",
    },
    # --- 6 Emotional / Wasteland scenes ---
    {
        "id": "emo_3am_insomnia",
        "category": "emotional",
        "state": "berlin-techno | 132 BPM | F minor | energy=0.76 | weather=AshRain",
        "request": "It's 3 AM, ash rain on the roof, I can't sleep",
    },
    {
        "id": "emo_solar_sprint",
        "category": "emotional",
        "state": "lofi-hiphop | 80 BPM | C major | energy=0.35 | weather=IonosphereStorm",
        "request": "Solar flare just lit up the sky, sprinting back to the hatch!",
    },
    {
        "id": "emo_sunlit_courtyard",
        "category": "emotional",
        "state": "drone | 60 BPM | E minor | energy=0.20 | weather=Clear",
        "request": "Remind me of a warm sunlit afternoon before the airwaves died, nylon strings and coffee",
    },
    {
        "id": "emo_frozen_tower",
        "category": "emotional",
        "state": "house | 124 BPM | A minor | energy=0.70 | weather=DustWind",
        "request": "Cold dawn over frozen concrete, alone in the watchtower",
    },
    {
        "id": "emo_greenhouse_cassette",
        "category": "emotional",
        "state": "rock | 118 BPM | E minor | energy=0.72 | weather=AshRain",
        "request": "Rain hammering the greenhouse glass, nostalgic old cassette memories",
    },
    {
        "id": "emo_basement_ritual",
        "category": "emotional",
        "state": "jazz | 104 BPM | D minor | energy=0.45 | weather=Clear",
        "request": "Power grid flickering in the bunker basement, heavy underground ritual",
    },
    # --- 4 Tactical single-channel edits (explicit constraints) ---
    {
        "id": "tac_drop_drums",
        "category": "tactical",
        "state": "dub-techno | 120 BPM | F minor | energy=0.62 | weather=AshRain",
        "request": "Stay on this station, drop the drums and leave just the haze",
        "expect": {
            "genre_in": ["dub-techno"],
            "muted_contains": ["drums"],
        },
    },
    {
        "id": "tac_darken_wear",
        "category": "tactical",
        "state": "lofi-hiphop | 82 BPM | C major | energy=0.40 | weather=Clear",
        "request": "Keep this vibe, darken the tone and add heavy cassette wear",
        "expect": {
            "genre_in": ["lofi-hiphop"],
            "tape_wear_min": 0.45,
            "filter_cutoff_max": 5000.0,
        },
    },
    {
        "id": "tac_strip_breakdown",
        "category": "tactical",
        "state": "berlin-techno | 134 BPM | F minor | energy=0.80 | weather=DustWind",
        "request": "Stay on this channel, strip the bass and drums for a tense breakdown",
        "expect": {
            "genre_in": ["berlin-techno"],
            "muted_contains": ["drums", "bass"],
        },
    },
    {
        "id": "tac_jazz_static",
        "category": "tactical",
        "state": "jazz | 108 BPM | D dorian | energy=0.48 | weather=AshRain",
        "request": "Keep playing jazz here, just add more storm static and room echo",
        "expect": {
            "genre_in": ["jazz"],
            "radio_static_min": 0.25,
            "reverb_mix_min": 0.35,
        },
    },
    # --- 4 Explicit Genre / Modal requests ---
    {
        "id": "exp_phrygian_acid",
        "category": "explicit",
        "state": "ambient | 68 BPM | C major | energy=0.30 | weather=Clear",
        "request": "Give me dark E phrygian 303 acid from the reactor basement",
        "expect": {
            "genre_in": ["acid-house"],
            "key_contains": "phrygian",
        },
    },
    {
        "id": "exp_dorian_jazz",
        "category": "explicit",
        "state": "berlin-techno | 132 BPM | F minor | energy=0.78 | weather=AshRain",
        "request": "Smoky late-night D dorian jazz in the shelter",
        "expect": {
            "genre_in": ["jazz"],
            "key_contains": "dorian",
        },
    },
    {
        "id": "exp_classical_lydian",
        "category": "explicit",
        "state": "dubstep | 140 BPM | F minor | energy=0.82 | weather=Clear",
        "request": "Play a peaceful classical chamber piece in F lydian while the snow settles",
        "expect": {
            "genre_in": ["classical", "neo-classical"],
            "key_contains": "lydian",
        },
    },
    {
        "id": "exp_liquid_dnb",
        "category": "explicit",
        "state": "downtempo | 90 BPM | A minor | energy=0.40 | weather=DustWind",
        "request": "Give me rolling 172 BPM liquid drum and bass to outrun the dust wall",
        "expect": {
            "genre_in": ["liquid-dnb", "drum-and-bass"],
            "bpm_min": 160,
        },
    },
    # --- 4 AUTO-DJ SHIFT transitions ---
    {
        "id": "shift_dusk_warm",
        "category": "autodj",
        "state": "lofi-hiphop | 82 BPM | C major | energy=0.38 | weather=Clear",
        "request": "AUTO-DJ SHIFT: dusk settling in, drift smoothly into a warmer late-evening groove",
    },
    {
        "id": "shift_peak_cool",
        "category": "autodj",
        "state": "berlin-techno | 134 BPM | F minor | energy=0.84 | weather=IonosphereStorm",
        "request": "AUTO-DJ SHIFT: peak hour cooling down, ease smoothly into deeper hypnotic territory",
    },
    {
        "id": "shift_dawn_wake",
        "category": "autodj",
        "state": "ambient | 66 BPM | Ab major | energy=0.22 | weather=Clear",
        "request": "AUTO-DJ SHIFT: first light over the ruins, gently wake the dial up with organic motion",
    },
    {
        "id": "shift_midnight_haze",
        "category": "autodj",
        "state": "synthwave | 110 BPM | A minor | energy=0.68 | weather=AshRain",
        "request": "AUTO-DJ SHIFT: midnight highway fading out, glide into dreamy nostalgic haze",
    },
]


def strip_fences(raw: str) -> str:
    s = raw.strip()
    if s.startswith("```json"):
        s = s[len("```json") :]
    elif s.startswith("```"):
        s = s[3:]
    if s.endswith("```"):
        s = s[:-3]
    return s.strip()


def validate_directive(raw: str, expect: dict[str, Any] | None = None) -> dict[str, Any]:
    res: dict[str, Any] = {
        "raw_json_valid": False,
        "fence_stripped_valid": False,
        "schema_v2_strict": False,
        "no_frequency_mhz": True,
        "no_dsp_jargon": False,
        "bpm_authentic": False,
        "constraint_pass": None if expect is None else False,
        "errors": [],
        "parsed": None,
    }

    parsed: Any = None
    try:
        parsed = json.loads(raw.strip())
        res["raw_json_valid"] = isinstance(parsed, dict)
        res["fence_stripped_valid"] = isinstance(parsed, dict)
    except Exception:
        try:
            parsed = json.loads(strip_fences(raw))
            res["fence_stripped_valid"] = isinstance(parsed, dict)
            res["errors"].append("had_markdown_fences")
        except Exception as exc:
            res["errors"].append(f"json_parse_error: {exc}")
            return res

    if not isinstance(parsed, dict):
        res["errors"].append("not_json_object")
        return res

    res["parsed"] = parsed

    if "frequency_mhz" in parsed:
        res["no_frequency_mhz"] = False
        res["errors"].append("contains_legacy_frequency_mhz")

    keys = set(parsed.keys())
    missing = REQUIRED_FIELDS - keys
    extra = keys - REQUIRED_FIELDS
    if missing:
        res["errors"].append(f"missing_keys:{sorted(missing)}")
    if extra:
        res["errors"].append(f"extra_keys:{sorted(extra)}")

    # Field checks
    st = parsed.get("station_name")
    if not isinstance(st, str) or not st.strip() or len(st.strip()) > 64:
        res["errors"].append("invalid_station_name")

    log = parsed.get("dj_log")
    if not isinstance(log, str) or not log.strip() or len(log.strip()) > 200:
        res["errors"].append("invalid_dj_log")
    else:
        res["no_dsp_jargon"] = JARGON_RE.search(log) is None
        if not res["no_dsp_jargon"]:
            res["errors"].append("dj_log_dsp_jargon")

    genre = parsed.get("genre")
    if not isinstance(genre, str) or genre not in VALID_GENRES:
        res["errors"].append(f"invalid_genre:{genre}")

    bpm = parsed.get("bpm")
    if not isinstance(bpm, int) or isinstance(bpm, bool) or not (55 <= bpm <= 180):
        res["errors"].append(f"invalid_bpm:{bpm}")
    elif isinstance(genre, str) and genre in VALID_GENRES:
        lo, hi = VALID_GENRES[genre]
        res["bpm_authentic"] = lo <= bpm <= hi

    key = parsed.get("key")
    if not isinstance(key, str) or not key.strip():
        res["errors"].append("invalid_key")

    for fname in ("energy", "mutation_rate", "radio_static", "tape_wear", "delay_mix", "reverb_mix"):
        val = parsed.get(fname)
        if not isinstance(val, (int, float)) or isinstance(val, bool) or not (0.0 <= float(val) <= 1.0):
            res["errors"].append(f"invalid_{fname}:{val}")

    fmode = parsed.get("filter_mode")
    if not isinstance(fmode, str) or fmode not in VALID_FILTER_MODES:
        res["errors"].append(f"invalid_filter_mode:{fmode}")

    cutoff = parsed.get("filter_cutoff")
    if not isinstance(cutoff, (int, float)) or isinstance(cutoff, bool) or not (80.0 <= float(cutoff) <= 18000.0):
        res["errors"].append(f"invalid_filter_cutoff:{cutoff}")

    reso = parsed.get("filter_resonance")
    if not isinstance(reso, (int, float)) or isinstance(reso, bool) or not (0.0 <= float(reso) <= 0.85):
        res["errors"].append(f"invalid_filter_resonance:{reso}")

    tbars = parsed.get("transition_bars")
    if not isinstance(tbars, int) or isinstance(tbars, bool) or not (1 <= tbars <= 8):
        res["errors"].append(f"invalid_transition_bars:{tbars}")

    muted = parsed.get("muted_roles")
    if not isinstance(muted, list) or any(not isinstance(r, str) or r not in VALID_TRACK_ROLES for r in muted):
        res["errors"].append(f"invalid_muted_roles:{muted}")

    # Strict schema passes if zero structural/bound errors (ignoring jargon/fence note)
    structural_errors = [
        e for e in res["errors"] if e not in ("dj_log_dsp_jargon", "had_markdown_fences")
    ]
    res["schema_v2_strict"] = res["raw_json_valid"] and len(structural_errors) == 0

    if expect is not None and res["fence_stripped_valid"]:
        ok = True
        if "genre_in" in expect and parsed.get("genre") not in expect["genre_in"]:
            ok = False
        if "muted_contains" in expect:
            mr = set(parsed.get("muted_roles") or [])
            if not all(r in mr for r in expect["muted_contains"]):
                ok = False
        if "tape_wear_min" in expect:
            if float(parsed.get("tape_wear", 0.0)) < expect["tape_wear_min"]:
                ok = False
        if "filter_cutoff_max" in expect:
            if float(parsed.get("filter_cutoff", 99999.0)) > expect["filter_cutoff_max"]:
                ok = False
        if "radio_static_min" in expect:
            if float(parsed.get("radio_static", 0.0)) < expect["radio_static_min"]:
                ok = False
        if "reverb_mix_min" in expect:
            if float(parsed.get("reverb_mix", 0.0)) < expect["reverb_mix_min"]:
                ok = False
        if "key_contains" in expect:
            if expect["key_contains"].lower() not in str(parsed.get("key", "")).lower():
                ok = False
        if "bpm_min" in expect:
            if int(parsed.get("bpm", 0)) < expect["bpm_min"]:
                ok = False
        res["constraint_pass"] = ok

    return res


def _validated_loopback_url(port: int, path: str) -> str:
    if not isinstance(port, int) or not (1 <= port <= 65535):
        raise ValueError(f"invalid local llama-server port: {port!r}")
    if not path.startswith("/"):
        raise ValueError(f"invalid loopback endpoint path: {path!r}")
    url = f"http://127.0.0.1:{port}{path}"
    parsed = urllib.parse.urlparse(url)
    if parsed.scheme != "http" or parsed.hostname != "127.0.0.1":
        raise ValueError(f"refusing non-loopback benchmark URL: {url!r}")
    return url


def wait_for_health(port: int, proc: subprocess.Popen[bytes], timeout_s: float = 30.0) -> bool:
    import http.client

    if not isinstance(port, int) or not (1024 <= port <= 65535):
        raise ValueError(f"invalid loopback port: {port!r}")
    deadline = time.monotonic() + timeout_s
    while time.monotonic() < deadline:
        if proc.poll() is not None:
            return False
        conn = http.client.HTTPConnection("127.0.0.1", port, timeout=1.0)
        try:
            conn.request("GET", "/health")
            resp = conn.getresponse()
            resp.read()
            if resp.status == 200:
                return True
        except Exception:
            pass
        finally:
            conn.close()
        time.sleep(0.2)
    return False


def query_llama(port: int, user_prompt: str, temperature: float = 0.35, max_tokens: int = 320) -> dict[str, Any]:
    import http.client

    if not isinstance(port, int) or not (1024 <= port <= 65535):
        raise ValueError(f"invalid loopback port: {port!r}")
    payload = {
        "model": "nullfunk-dj-v2",
        "messages": [
            {"role": "system", "content": DJ_SYSTEM_PROMPT},
            {"role": "user", "content": user_prompt},
        ],
        "temperature": temperature,
        "max_tokens": max_tokens,
        "seed": 42,
        "chat_template_kwargs": {"enable_thinking": False},
    }
    data = json.dumps(payload).encode("utf-8")
    t0 = time.perf_counter()
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=60.0)
    try:
        conn.request(
            "POST",
            "/v1/chat/completions",
            body=data,
            headers={"Content-Type": "application/json", "Accept": "application/json"},
        )
        resp = conn.getresponse()
        raw_body = resp.read().decode("utf-8")
        if resp.status >= 400:
            raise RuntimeError(f"llama-server returned HTTP {resp.status}: {raw_body[:300]}")
        body = json.loads(raw_body)
    finally:
        conn.close()
    elapsed_s = time.perf_counter() - t0
    msg = (body.get("choices") or [{}])[0].get("message") or {}
    content = msg.get("content") or msg.get("reasoning_content") or ""
    timings = body.get("timings") or {}
    usage = body.get("usage") or {}
    return {
        "content": content,
        "wall_s": elapsed_s,
        "timings": timings,
        "usage": usage,
    }


def benchmark_model(
    model_path: Path,
    backend: str,
    llama_bin: Path,
    port: int,
    threads: int,
    cases: list[dict[str, Any]],
) -> dict[str, Any]:
    cmd = [
        str(llama_bin),
        "-m",
        str(model_path),
        "--jinja",
        "--host",
        "127.0.0.1",
        "--port",
        str(port),
        "--reasoning",
        "off",
        "-t",
        str(threads),
        "-c",
        "2048",
    ]
    if backend == "vulkan":
        cmd.extend(["--device", "Vulkan1", "-ngl", "99"])

    log_path = Path(f"/tmp/bench_{model_path.stem}_{backend}.log")
    with log_path.open("wb") as log_file:
        proc = subprocess.Popen(cmd, stdout=log_file, stderr=subprocess.STDOUT)

    try:
        t_boot = time.perf_counter()
        if not wait_for_health(port, proc, timeout_s=35.0):
            return {
                "model": model_path.name,
                "backend": backend,
                "error": f"llama-server failed to start (see {log_path})",
            }
        boot_s = time.perf_counter() - t_boot

        # Warmup 1 request (not counted)
        try:
            query_llama(
                port,
                "State: lofi-hiphop | 82 BPM | C major | energy=0.40 | weather=Clear\nRequest: warm tape",
            )
        except Exception:
            pass

        runs = []
        for tc in cases:
            user_prompt = f"State: {tc['state']}\nRequest: {tc['request']}"
            try:
                out = query_llama(port, user_prompt)
                val = validate_directive(out["content"], tc.get("expect"))
                timings = out["timings"]
                runs.append(
                    {
                        "id": tc["id"],
                        "category": tc["category"],
                        "request": tc["request"],
                        "wall_s": round(out["wall_s"], 3),
                        "prompt_tok_s": round(float(timings.get("prompt_per_second", 0.0)), 1),
                        "gen_tok_s": round(float(timings.get("predicted_per_second", 0.0)), 1),
                        "prompt_ms": round(float(timings.get("prompt_ms", 0.0)), 1),
                        "predicted_ms": round(float(timings.get("predicted_ms", 0.0)), 1),
                        "predicted_n": int(timings.get("predicted_n", 0)),
                        "raw_json_valid": val["raw_json_valid"],
                        "fence_stripped_valid": val["fence_stripped_valid"],
                        "schema_v2_strict": val["schema_v2_strict"],
                        "no_frequency_mhz": val["no_frequency_mhz"],
                        "no_dsp_jargon": val["no_dsp_jargon"],
                        "bpm_authentic": val["bpm_authentic"],
                        "constraint_pass": val["constraint_pass"],
                        "errors": val["errors"],
                        "parsed": val["parsed"],
                    }
                )
            except Exception as exc:
                runs.append(
                    {
                        "id": tc["id"],
                        "category": tc["category"],
                        "request": tc["request"],
                        "error": str(exc),
                        "raw_json_valid": False,
                        "fence_stripped_valid": False,
                        "schema_v2_strict": False,
                        "no_frequency_mhz": False,
                        "no_dsp_jargon": False,
                        "bpm_authentic": False,
                        "constraint_pass": None if tc.get("expect") is None else False,
                    }
                )

        walls = [r["wall_s"] for r in runs if "wall_s" in r]
        gen_speeds = [r["gen_tok_s"] for r in runs if r.get("gen_tok_s", 0) > 0]
        prompt_speeds = [r["prompt_tok_s"] for r in runs if r.get("prompt_tok_s", 0) > 0]
        pred_ns = [r["predicted_n"] for r in runs if r.get("predicted_n", 0) > 0]
        constraint_runs = [r for r in runs if r["constraint_pass"] is not None]
        genres = sorted(
            {
                r["parsed"]["genre"]
                for r in runs
                if isinstance(r.get("parsed"), dict) and isinstance(r["parsed"].get("genre"), str)
            }
        )

        walls_sorted = sorted(walls)
        p50 = statistics.median(walls_sorted) if walls_sorted else 0.0
        p95_idx = min(len(walls_sorted) - 1, max(0, int(0.95 * len(walls_sorted))))
        p95 = walls_sorted[p95_idx] if walls_sorted else 0.0

        summary = {
            "model": model_path.name,
            "size_mb": round(model_path.stat().st_size / (1024 * 1024), 1),
            "backend": backend,
            "boot_s": round(boot_s, 2),
            "total_cases": len(runs),
            "raw_json_valid": sum(1 for r in runs if r["raw_json_valid"]),
            "schema_v2_strict": sum(1 for r in runs if r["schema_v2_strict"]),
            "no_frequency_mhz": sum(1 for r in runs if r["no_frequency_mhz"]),
            "no_dsp_jargon": sum(1 for r in runs if r["no_dsp_jargon"]),
            "bpm_authentic": sum(1 for r in runs if r["bpm_authentic"]),
            "constraint_pass": sum(1 for r in constraint_runs if r["constraint_pass"]),
            "constraint_total": len(constraint_runs),
            "unique_genres": len(genres),
            "genres_hit": genres,
            "mean_gen_tok_s": round(statistics.mean(gen_speeds), 1) if gen_speeds else 0.0,
            "mean_prompt_tok_s": round(statistics.mean(prompt_speeds), 1) if prompt_speeds else 0.0,
            "mean_tokens": round(statistics.mean(pred_ns), 1) if pred_ns else 0.0,
            "p50_s": round(p50, 2),
            "p95_s": round(p95, 2),
            "runs": runs,
        }
        return summary
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=5.0)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait(timeout=5.0)


def main() -> int:
    parser = argparse.ArgumentParser(description="Benchmark NULLFUNK NF-01 v2 GGUF models")
    parser.add_argument(
        "--models-dir",
        default=os.path.expanduser("~/Desktop/Hackathon"),
        help="Directory containing nullfunk-dj-v2-*.gguf files",
    )
    parser.add_argument(
        "--out",
        default="distil/benchmark_v2_results.json",
        help="Output JSON path for full benchmark results",
    )
    parser.add_argument("--port", type=int, default=18081)
    parser.add_argument("--threads", type=int, default=4)
    parser.add_argument(
        "--cpu-cases",
        type=int,
        default=10,
        help="Number of test cases to run on CPU backend (GPU always runs all 24)",
    )
    args = parser.parse_args()

    models = sorted(Path(p) for p in glob.glob(os.path.join(args.models_dir, "nullfunk-dj-v2-*.gguf")))
    if not models:
        print(f"No nullfunk-dj-v2-*.gguf models found in {args.models_dir}", file=sys.stderr)
        return 1

    vulkan_bin = Path(os.path.expanduser("~/.local/opt/llama-cpp-vulkan/llama-server"))
    cpu_bin = Path(os.path.expanduser("~/.local/opt/llama-cpp/llama-server"))

    all_results: list[dict[str, Any]] = []
    for model_path in models:
        if vulkan_bin.exists():
            print(f"\n>>> Benchmarking {model_path.name} on Vulkan GPU (24 cases)...", flush=True)
            res_gpu = benchmark_model(model_path, "vulkan", vulkan_bin, args.port, args.threads, TEST_CASES)
            all_results.append(res_gpu)
            if "error" in res_gpu:
                print(f"    ERROR: {res_gpu['error']}", flush=True)
            else:
                print(
                    f"    GPU: {res_gpu['mean_gen_tok_s']} tok/s | p50={res_gpu['p50_s']}s p95={res_gpu['p95_s']}s | "
                    f"strict16={res_gpu['schema_v2_strict']}/{res_gpu['total_cases']} | "
                    f"noJargon={res_gpu['no_dsp_jargon']}/{res_gpu['total_cases']} | "
                    f"bpmOK={res_gpu['bpm_authentic']}/{res_gpu['total_cases']} | "
                    f"constraints={res_gpu['constraint_pass']}/{res_gpu['constraint_total']} | "
                    f"genres={res_gpu['unique_genres']}",
                    flush=True,
                )

        if cpu_bin.exists():
            cpu_subset = TEST_CASES[: args.cpu_cases]
            print(f">>> Benchmarking {model_path.name} on CPU ({len(cpu_subset)} cases)...", flush=True)
            res_cpu = benchmark_model(model_path, "cpu", cpu_bin, args.port, args.threads, cpu_subset)
            all_results.append(res_cpu)
            if "error" in res_cpu:
                print(f"    ERROR: {res_cpu['error']}", flush=True)
            else:
                print(
                    f"    CPU: {res_cpu['mean_gen_tok_s']} tok/s | p50={res_cpu['p50_s']}s p95={res_cpu['p95_s']}s | "
                    f"strict16={res_cpu['schema_v2_strict']}/{res_cpu['total_cases']}",
                    flush=True,
                )

    out_path = Path(args.out)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(all_results, indent=2), encoding="utf-8")
    print(f"\nSaved full results to {out_path}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
