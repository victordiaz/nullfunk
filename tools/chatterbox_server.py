# /// script
# requires-python = ">=3.11,<3.12"
# dependencies = [
#   "chatterbox-tts @ git+https://github.com/resemble-ai/chatterbox@5de7a54aa4e5e2baadb0182dde554908b48b85c2",
#   "soundfile",
#   "setuptools<81",
# ]
# ///
"""Chatterbox on this computer: local voice cloning for the NF-01 presenters.

    uv run tools/chatterbox_server.py
    open http://localhost:8004          # the voice lab (labs/voice-lab)

Runs fully offline once the models are downloaded. It clones the voice of a
reference clip in labs/voice-lab/voices/ (wav or mp3, about 10-15 seconds of one
person talking), or of an http(s) URL. Each model downloads on its first use
(a few GB), with HF_TOKEN from the environment or .env when it's there.

    GET  /                the voice lab page
    GET  /voices          the clips in the voices folder
    GET  /clips/<name>    one clip, to listen to the reference
    POST /tts             {text, language, reference, model, exaggeration, cfg_weight,
                           temperature} → wav, with the seconds it took in X-Seconds

    reference: "clip:<path in the voices folder>" or an http(s) URL, downloaded once

Env: CHATTERBOX_VOICES (voices folder), CHATTERBOX_PORT (8004), CHATTERBOX_DEVICE.

Models: turbo (English, faster) and multilingual (23 languages). A line that isn't
English goes to multilingual.
"""

import hashlib
import inspect
import io
import json
import os
import re
import threading
import time
import traceback
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import unquote, urlparse

import soundfile as sf
import torch

ROOT = Path(__file__).resolve().parent.parent

# Hugging Face's token, for faster model downloads, before anything reads it
_env = ROOT / ".env"
if "HF_TOKEN" not in os.environ and _env.exists():
    _token = re.search(r"^HF_TOKEN=(.+)$", _env.read_text(), re.M)
    if _token:
        os.environ["HF_TOKEN"] = _token[1].strip().strip("\"'")
LAB = ROOT / "labs" / "voice-lab"
VOICES = Path(os.environ.get("CHATTERBOX_VOICES") or LAB / "voices").resolve()
DOWNLOADS = VOICES / ".downloads"
PORT = int(os.environ.get("CHATTERBOX_PORT") or 8004)
# Clips the lab may play back, by extension
MIME = {".wav": "audio/wav", ".mp3": "audio/mpeg", ".m4a": "audio/mp4",
        ".flac": "audio/flac", ".ogg": "audio/ogg"}
# Untrusted request bodies: cap what one request may ask for
MAX_BODY = 64 * 1024
MAX_TEXT = 1000
AUDIO = {".wav", ".mp3", ".m4a", ".flac", ".ogg"}

# A Mac's processor beats its GPU here (on an M2, 18 s against 41 s for a
# 3 second line), so the GPU only when it's CUDA, unless CHATTERBOX_DEVICE says
DEVICE = os.environ.get("CHATTERBOX_DEVICE") or (
    "cuda" if torch.cuda.is_available() else "cpu"
)

# The models were saved on CUDA, so load them onto whatever this computer has
_torch_load = torch.load
torch.load = lambda *args, **kwargs: _torch_load(
    *args, **{"map_location": torch.device(DEVICE), **kwargs}
)

models: dict = {}
# One generation at a time: the model isn't safe to share between threads
lock = threading.Lock()


def model(name: str):
    if name not in models:
        print(f"Loading Chatterbox {name} on {DEVICE}…")
        if name == "turbo":
            from chatterbox.tts_turbo import ChatterboxTurboTTS

            models[name] = ChatterboxTurboTTS.from_pretrained(device=DEVICE)
        else:
            from chatterbox.mtl_tts import ChatterboxMultilingualTTS

            models[name] = ChatterboxMultilingualTTS.from_pretrained(
                device=DEVICE, t3_model="v3"
            )
    return models[name]


def clips() -> list[str]:
    if not VOICES.exists():
        return []
    return sorted(
        str(p.relative_to(VOICES))
        for p in VOICES.rglob("*")
        if p.suffix.lower() in AUDIO and DOWNLOADS not in p.parents
    )


def clip(name: str) -> Path:
    path = (VOICES / name).resolve()
    if VOICES.resolve() not in path.parents or not path.is_file():
        raise ValueError(f"No clip {name} in {VOICES}")
    return path


def reference(ref: str | None) -> str | None:
    """A local path for a reference: a clip in .voices/, or a downloaded URL"""
    if not ref:
        return None
    if ref.startswith("clip:"):
        return str(clip(ref[5:]))
    if urlparse(ref).scheme not in ("http", "https"):
        raise ValueError(f"Not a clip or a URL: {ref}")
    if not ref.startswith("https://"):
        raise ValueError(f"Only HTTPS reference URLs are allowed: {ref}")
    import ipaddress
    import socket
    parsed_ref = urlparse(ref)
    host = parsed_ref.hostname or ""
    if not host:
        raise ValueError(f"Invalid reference URL host: {ref}")
    for _, _, _, _, sockaddr in socket.getaddrinfo(host, parsed_ref.port or 443, type=socket.SOCK_STREAM):
        ip = ipaddress.ip_address(sockaddr[0])
        if ip.is_private or ip.is_loopback or ip.is_link_local or ip.is_multicast or ip.is_reserved:
            raise ValueError(f"Refusing SSRF to non-public IP address: {ip}")
    suffix = Path(parsed_ref.path).suffix or ".mp3"
    path = DOWNLOADS / f"{hashlib.sha1(ref.encode()).hexdigest()}{suffix}"
    if not path.exists():
        DOWNLOADS.mkdir(parents=True, exist_ok=True)
        with urllib.request.urlopen(ref, timeout=30) as response:
            path.write_bytes(response.read())
    return str(path)


def number(body: dict, key: str, low: float, high: float) -> float | None:
    """A tuning value from the request, clamped, or None when it wasn't given"""
    value = body.get(key)
    if value is None or value == "":
        return None
    return min(high, max(low, float(value)))


def say(body: dict) -> bytes:
    text = str(body.get("text") or "").strip()
    if not text:
        raise ValueError("No text to say")
    if len(text) > MAX_TEXT:
        raise ValueError(f"Text is over {MAX_TEXT} characters")
    language = str(body.get("language") or "en").split("-")[0].lower()
    # Turbo speaks English only: other languages go to multilingual
    name = body.get("model")
    if (name, language) != ("turbo", "en"):
        name = "multilingual"
    tts = model(name)
    options = {
        "audio_prompt_path": reference(body.get("reference")),
        "language_id": language,
        "exaggeration": number(body, "exaggeration", 0.0, 2.0),
        "cfg_weight": number(body, "cfg_weight", 0.0, 1.0),
        "temperature": number(body, "temperature", 0.05, 2.0),
    }
    # Only what this model's generate() takes, leaving out what wasn't given
    accepted = inspect.signature(tts.generate).parameters
    options = {k: v for k, v in options.items() if k in accepted and v is not None}
    with lock:
        wav = tts.generate(text, **options)
    buffer = io.BytesIO()
    sf.write(buffer, wav.squeeze(0).cpu().numpy(), tts.sr, format="WAV")
    return buffer.getvalue()


class Handler(BaseHTTPRequestHandler):
    def send(self, status: int, body: bytes, kind: str, headers: dict | None = None):
        self.send_response(status)
        self.send_header("Content-Type", kind)
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Expose-Headers", "X-Seconds")
        self.send_header("Content-Length", str(len(body)))
        for key, value in (headers or {}).items():
            self.send_header(key, value)
        self.end_headers()
        self.wfile.write(body)

    def fail(self, error: Exception):
        traceback.print_exc()
        self.send(500, str(error).encode(), "text/plain; charset=utf-8")

    def do_OPTIONS(self):
        self.send_response(204)
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
        self.send_header("Access-Control-Allow-Headers", "Content-Type")
        self.end_headers()

    def do_GET(self):
        path = unquote(urlparse(self.path).path)
        try:
            if path in ("/", "/index.html"):
                page = (LAB / "index.html").read_bytes()
                return self.send(200, page, "text/html; charset=utf-8")
            if path == "/voices":
                return self.send(200, json.dumps(clips()).encode(), "application/json")
            if path.startswith("/clips/"):
                try:
                    found = clip(path[len("/clips/"):])
                except ValueError:
                    return self.send(404, b"Not found", "text/plain")
                kind = MIME.get(found.suffix.lower(), "application/octet-stream")
                return self.send(200, found.read_bytes(), kind)
            self.send(404, b"Not found", "text/plain")
        except Exception as error:
            self.fail(error)

    def do_POST(self):
        if urlparse(self.path).path != "/tts":
            return self.send(404, b"Not found", "text/plain")
        try:
            length = int(self.headers.get("Content-Length") or 0)
            if not 0 < length <= MAX_BODY:
                return self.send(413, b"Request body too large or empty", "text/plain")
            body = json.loads(self.rfile.read(length))
            if not isinstance(body, dict):
                raise ValueError("Expected a JSON object")
            start = time.time()
            audio = say(body)
            seconds = time.time() - start
            print(f"{seconds:5.1f}s  {str(body.get('text'))[:80]}")
            self.send(200, audio, "audio/wav", {"X-Seconds": f"{seconds:.2f}"})
        except Exception as error:
            self.fail(error)

    def log_message(self, *args):
        pass


if __name__ == "__main__":
    VOICES.mkdir(exist_ok=True)
    print(f"Chatterbox on http://localhost:{PORT} ({DEVICE}), clips in {VOICES}")
    print(f"Voice lab: http://localhost:{PORT}/")
    ThreadingHTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
