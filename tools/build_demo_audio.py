#!/usr/bin/env python3
"""
Synthesizes the 9 cloned presenter narration clips via local Chatterbox TTS
(http://127.0.0.1:8004/tts) and mixes the sample-accurate 120.0s master stereo
soundtrack (narration + SFX + ambient bed + live Rust WASM demo WAVs).
"""
import base64
import json
import os
import re
import subprocess
import sys
import time
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NARR_DIR = ROOT / "apps" / "web" / "public" / "audio" / "narration"
SFX_DIR = ROOT / "apps" / "web" / "public" / "audio" / "sfx"
DEMO_TRACK = ROOT / "apps" / "web" / "public" / "audio" / "demo-track.mp3"
TMP = ROOT / "output" / "video_tmp"
TMP.mkdir(parents=True, exist_ok=True)
NARR_DIR.mkdir(parents=True, exist_ok=True)

LINES = [
    ("01", "A", "clip:victor.wav", 4.2,
     "Hi, I'm Victor. Imagine all the satellites and broadcast towers are gone, and this weathered box is the last radio left. This is NULLFUNK NF-01."),
    ("02", "B", "clip:imanol.wav", 15.2,
     "I'm Imanol. Cloud music models stop working the second you lose signal, and asking a local model to write raw MIDI is slow. So we split the job."),
    ("03", "A", "clip:victor.wav", 25.8,
     "A pure Rust audio engine generates endless music across twenty-eight genres right on the device. Turn the dial, and every station is synthesized live."),
    ("04", "B", "clip:imanol.wav", 42.8,
     "You can also type a scene or a feeling. Watch how two short phrases turn into live JSON directives—completely offline."),
    ("05", "A", "clip:victor.wav", 67.3,
     "Under the hood, one safe Rust codebase with zero unsafe code compiles to WebAssembly for this 3D studio, to a desktop app, and to a native Android library."),
    ("06", "B", "clip:imanol.wav", 78.3,
     "We built the whole project using Google DeepMind models and the Antigravity agent. Gemini also generated our training set, which we distilled with Distil Labs into a 378 megabyte offline DJ."),
    ("07", "A", "clip:victor.wav", 91.3,
     "Tavily grounded our twenty-eight genres and microtonal scales with live music theory research, and Aikido audited our code and dependencies for security."),
    ("08", "B", "clip:imanol.wav", 102.3,
     "Put it in airplane mode on a laptop, a browser, or an Android phone in your pocket, and it keeps playing."),
    ("09", "A", "clip:victor.wav", 110.3,
     "The airwaves are dead. The radio plays on. Thanks for listening."),
]


def wait_for_chatterbox(timeout_s: int = 300):
    import http.client

    deadline = time.time() + timeout_s
    while time.time() < deadline:
        conn = http.client.HTTPConnection("127.0.0.1", 8004, timeout=3)
        try:
            conn.request("GET", "/voices")
            r = conn.getresponse()
            r.read()
            if r.status == 200:
                return True
        except Exception:
            pass
        finally:
            conn.close()
        time.sleep(2.0)
    raise RuntimeError("Timed out waiting for Chatterbox server on :8004")


def probe_duration(path: Path) -> float:
    out = subprocess.check_output(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", str(path)],
        text=True,
    ).strip()
    return float(out)


def generate_voices():
    import http.client

    print("[audio] Waiting for Chatterbox TTS server on http://127.0.0.1:8004 ...")
    wait_for_chatterbox()
    manifest = []
    for idx, speaker, ref, _start, text in LINES:
        payload = json.dumps({
            "text": text,
            "reference": ref,
            "model": "turbo",
            "exaggeration": 0.45,
            "cfg_weight": 0.5,
        }).encode()
        wav_path = TMP / f"line-{idx}.wav"
        mp3_path = NARR_DIR / f"line-{idx}.mp3"
        print(f"[audio] Synthesizing line-{idx} ({ref}) ...")
        conn = http.client.HTTPConnection("127.0.0.1", 8004, timeout=900)
        try:
            conn.request("POST", "/tts", body=payload, headers={"Content-Type": "application/json"})
            resp = conn.getresponse()
            if resp.status >= 400:
                raise RuntimeError(f"Chatterbox TTS returned HTTP {resp.status}")
            wav_path.write_bytes(resp.read())
        finally:
            conn.close()
        subprocess.run(
            ["ffmpeg", "-y", "-i", str(wav_path), "-ar", "48000", "-ac", "2", "-codec:a", "libmp3lame", "-q:a", "2", str(mp3_path)],
            check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        dur = probe_duration(mp3_path)
        print(f"[audio]   -> {mp3_path.name} ({dur:.2f}s)")
        manifest.append({
            "id": idx,
            "speaker": speaker,
            "file": f"audio/narration/line-{idx}.mp3",
            "duration": round(dur, 2),
            "text": text,
        })
    (NARR_DIR / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print("[audio] Updated apps/web/public/audio/narration/manifest.json")


def mix_master():
    out_wav = TMP / "master_audio.wav"
    inputs = []
    filters = []
    labels = []

    def add_track(path: Path, start_s: float, gain_db: float = 0.0, fade_in: float = 0.0, fade_out_at: float | None = None, fade_out_d: float = 0.2):
        idx = len(inputs) // 2
        inputs.extend(["-i", str(path)])
        delay_ms = int(round(start_s * 1000))
        chain = [f"aresample=48000", "aformat=sample_fmts=fltp:channel_layouts=stereo", f"volume={gain_db}dB"]
        if fade_in > 0:
            chain.append(f"afade=t=in:st=0:d={fade_in}")
        if fade_out_at is not None:
            chain.append(f"afade=t=out:st={fade_out_at}:d={fade_out_d}")
        if delay_ms > 0:
            chain.append(f"adelay={delay_ms}|{delay_ms}")
        lbl = f"a{idx}"
        filters.append(f"[{idx}:a]{','.join(chain)}[{lbl}]")
        labels.append(f"[{lbl}]")

    # SFX cues
    add_track(SFX_DIR / "intro-poweron.mp3", 0.0, gain_db=-4.0)
    add_track(SFX_DIR / "dial-tune.mp3", 25.5, gain_db=-8.0)
    add_track(SFX_DIR / "holo-chime.mp3", 42.5, gain_db=-9.0)
    add_track(SFX_DIR / "holo-chime.mp3", 91.0, gain_db=-9.0)
    add_track(SFX_DIR / "outro-resolve.mp3", 115.5, gain_db=-4.0)

    # 9 Narration lines (clear, front-and-center)
    for idx, _spk, _ref, start_s, _text in LINES:
        add_track(NARR_DIR / f"line-{idx}.mp3", start_s, gain_db=1.5)

    # Live Rust WASM Demo 1 (0:36.5 - 0:42.5), Preset 01 Classical (0:51.0 - 1:00.7), Preset 02 Acid 303 (1:00.7 - 1:07.0)
    add_track(TMP / "demo1_dial.wav", 36.5, gain_db=-2.0, fade_in=0.15, fade_out_at=5.75, fade_out_d=0.25)
    if (TMP / "demo2a_classical.wav").exists():
        add_track(TMP / "demo2a_classical.wav", 51.0, gain_db=-2.0, fade_in=0.20, fade_out_at=9.45, fade_out_d=0.25)
    if (TMP / "demo2b_acid303.wav").exists():
        add_track(TMP / "demo2b_acid303.wav", 60.7, gain_db=-2.0, fade_in=0.15, fade_out_at=5.95, fade_out_d=0.35)

    # Subtle ambient bed during talking sections (muted during intro, demo1, demo2a, demo2b; swells at outro)
    bed_idx = len(inputs) // 2
    inputs.extend(["-stream_loop", "-1", "-i", str(DEMO_TRACK)])
    bed_vol = (
        "if(between(t,15,36.3),0.09,"
        "if(between(t,42.7,50.8),0.09,"
        "if(between(t,67.2,109.8),0.09,"
        "if(between(t,109.8,115.5),0.26,"
        "if(between(t,115.5,120.0),0.26*(1-(t-115.5)/4.5),0)))))"
    )
    filters.append(
        f"[{bed_idx}:a]atrim=0:120,aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo,"
        f"volume='{bed_vol}':eval=frame[bed]"
    )
    labels.append("[bed]")

    mix_in = "".join(labels)
    filters.append(
        f"{mix_in}amix=inputs={len(labels)}:duration=longest:dropout_transition=0:normalize=0,"
        f"atrim=0:120,alimiter=limit=0.95[out]"
    )

    cmd = [
        "ffmpeg", "-y",
        *inputs,
        "-filter_complex", ";".join(filters),
        "-map", "[out]",
        "-ar", "48000", "-ac", "2", "-c:a", "pcm_s16le",
        str(out_wav),
    ]
    print(f"[audio] Mixing 120.0s master stereo track -> {out_wav} ...")
    subprocess.run(cmd, check=True)
    print(f"[audio] Master audio ready ({probe_duration(out_wav):.2f}s)")


def load_env_key(name: str) -> str:
    if os.environ.get(name):
        return os.environ[name]
    env_file = ROOT / ".env"
    if env_file.exists():
        m = re.search(rf"^{name}=(.+)$", env_file.read_text(), re.M)
        if m:
            return m.group(1).strip().strip("\"'")
    raise RuntimeError(f"Missing {name} in environment or .env")


def generate_voices_gemini():
    import http.client

    api_key = load_env_key("GEMINI_API_KEY")
    voices = {"A": "Puck", "B": "Charon"}
    manifest = []
    for idx, speaker, _ref, _start, text in LINES:
        voice_name = voices[speaker]
        payload = json.dumps({
            "contents": [{"parts": [{"text": f"Speak naturally, warmly, and conversationally at a steady pace: {text}"}]}],
            "generationConfig": {
                "responseModalities": ["AUDIO"],
                "speechConfig": {
                    "voiceConfig": {"prebuiltVoiceConfig": {"voiceName": voice_name}}
                },
            },
        }).encode()
        pcm_path = TMP / f"line-{idx}.pcm"
        mp3_path = NARR_DIR / f"line-{idx}.mp3"
        print(f"[audio] Gemini TTS line-{idx} ({voice_name}) ...")
        conn = http.client.HTTPSConnection("generativelanguage.googleapis.com", timeout=60)
        try:
            conn.request(
                "POST",
                "/v1beta/models/gemini-2.5-flash-preview-tts:generateContent",
                body=payload,
                headers={"Content-Type": "application/json", "x-goog-api-key": api_key},
            )
            resp = conn.getresponse()
            raw = resp.read().decode()
            if resp.status >= 400:
                raise RuntimeError(f"Gemini TTS HTTP {resp.status}: {raw[:300]}")
            data = json.loads(raw)
        finally:
            conn.close()
        part = data["candidates"][0]["content"]["parts"][0]["inlineData"]
        pcm_path.write_bytes(base64.b64decode(part["data"]))
        # Gemini TTS returns 24 kHz 16-bit signed little-endian mono PCM
        subprocess.run(
            [
                "ffmpeg", "-y", "-f", "s16le", "-ar", "24000", "-ac", "1", "-i", str(pcm_path),
                "-ar", "48000", "-ac", "2", "-codec:a", "libmp3lame", "-q:a", "2", str(mp3_path),
            ],
            check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        dur = probe_duration(mp3_path)
        print(f"[audio]   -> {mp3_path.name} ({dur:.2f}s)")
        manifest.append({
            "id": idx,
            "speaker": speaker,
            "file": f"audio/narration/line-{idx}.mp3",
            "duration": round(dur, 2),
            "text": text,
        })
    (NARR_DIR / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print("[audio] Updated apps/web/public/audio/narration/manifest.json")


if __name__ == "__main__":
    provider = sys.argv[1] if len(sys.argv) > 1 else "chatterbox"
    if provider == "gemini":
        generate_voices_gemini()
    elif provider == "mix-only":
        pass
    else:
        generate_voices()
    mix_master()
