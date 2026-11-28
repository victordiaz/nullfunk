"""Render a test.jsonl to mp3s and one self-contained HTML page: python build_page.py test.jsonl out/page.html [max]"""
import base64, html, json, os, subprocess, sys, tempfile
from to_midi import to_midi
SF = "/usr/share/sounds/sf2/FluidR3_GM.sf2"
src, dst = sys.argv[1], sys.argv[2]
limit = int(sys.argv[3]) if len(sys.argv) > 3 else 999
rows = [json.loads(l) for l in open(src)][:limit]
cards = []
tmp = tempfile.mkdtemp()
for i, r in enumerate(rows):
    msgs = r["messages"]
    mood = next(m["content"] for m in msgs if m["role"] == "user")
    ans = next(m["content"] for m in msgs if m["role"] == "assistant")
    try:
        p = json.loads(ans)
        mid, wav, mp3 = (f"{tmp}/{i}.{e}" for e in ("mid", "wav", "mp3"))
        to_midi(p, mid)
        subprocess.run(["fluidsynth", "-ni", "-g", "0.8", "-F", wav, SF, mid], capture_output=True, check=True)
        subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", wav, "-b:a", "64k", mp3], check=True)
        audio = base64.b64encode(open(mp3, "rb").read()).decode()
        midb = base64.b64encode(open(mid, "rb").read()).decode()
        tracks = ", ".join(f"{t['role']}" + (f" (GM {t['program']})" if "program" in t else "") + f" {len(t['notes'])} notes" for t in p["tracks"])
        info = f"<b>{html.escape(p.get('title',''))}</b> · {p['tempo_bpm']} bpm · {html.escape(p['key'])} · {p['time_signature']} · {p['bars']} bars<br><small>{html.escape(tracks)}</small>"
        player = f'<audio controls preload="none" src="data:audio/mpeg;base64,{audio}"></audio> <a download="row{i+1}.mid" href="data:audio/midi;base64,{midb}">.mid</a>'
    except Exception as e:
        info, player = f"<b style='color:#f66'>could not render: {html.escape(str(e))}</b>", ""
    cards.append(f'<div class="c"><div class="n">#{i+1}</div><div class="m">“{html.escape(mood)}”</div><div>{info}</div>{player}'
                 f'<details><summary>JSON</summary><pre>{html.escape(ans)}</pre></details></div>')
page = f"""<!doctype html><meta charset=utf-8><title>Mood → MIDI dataset</title>
<style>body{{background:#111;color:#ddd;font:15px system-ui;max-width:900px;margin:auto;padding:20px}}
.c{{background:#1c1c1c;border-radius:10px;padding:14px;margin:12px 0}}.n{{color:#888;font-size:12px}}
.m{{font-size:17px;color:#fff;margin:4px 0 8px}}audio{{width:70%;margin-top:8px;vertical-align:middle}}a{{color:#8cf}}
pre{{white-space:pre-wrap;word-break:break-all;font-size:11px;color:#9a9}}</style>
<h2>Mood → MIDI · {len(rows)} rows from {html.escape(os.path.basename(src))}</h2>{''.join(cards)}"""
open(dst, "w").write(page)
print("wrote", dst, len(rows), "rows")
