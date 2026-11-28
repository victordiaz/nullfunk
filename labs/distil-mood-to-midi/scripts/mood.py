"""Ask the local model for a piece and save it as MIDI.

Usage: .venv/bin/python mood.py "rainy, energized, walking in the street" [--port 8080] [--open]
Needs llama-server running (see README.md). Writes songs/<title>.mid and .json.
"""
import argparse, json, re, subprocess
from pathlib import Path
from openai import OpenAI
from to_midi import to_midi

here = Path(__file__).parent
ap = argparse.ArgumentParser()
ap.add_argument("mood")
ap.add_argument("--port", default="8080")
ap.add_argument("--open", action="store_true", help="open the .mid in the default app (GarageBand, Logic...)")
a = ap.parse_args()

system = json.load(open(here / "job_description.json"))["task_description"]
client = OpenAI(base_url=f"http://127.0.0.1:{a.port}/v1", api_key="EMPTY")
out = client.chat.completions.create(model="local", temperature=0.7, max_tokens=4096, messages=[
    {"role": "system", "content": system}, {"role": "user", "content": a.mood}]).choices[0].message.content
piece = json.loads(out[out.index("{"):out.rindex("}") + 1])
songs = here / "songs"
songs.mkdir(exist_ok=True)
name = re.sub(r"[^\w-]+", "_", piece.get("title", "piece")).strip("_") or "piece"
(songs / f"{name}.json").write_text(json.dumps(piece))
to_midi(piece, songs / f"{name}.mid")
print(f"{piece.get('title')} | {piece['tempo_bpm']} bpm | {piece['key']} | "
      + ", ".join(t["role"] for t in piece["tracks"]) + f"\n-> {songs / (name + '.mid')}")
if a.open:
    subprocess.run(["open", songs / f"{name}.mid"])
