import base64, re, markdown, pathlib
d = pathlib.Path(__file__).parent
md = (d / "README.md").read_text()
b64 = lambda f: base64.b64encode((d / f).read_bytes()).decode()

def box(t, c="#2b2b40"): return f'<div class="bx" style="background:{c}">{t}</div>'
arrow = '<div class="ar">→</div>'
flow1 = '<div class="flow">' + arrow.join([
    box("Your sentence<br><small>rainy, energized, DnB</small>", "#3b2f1e"),
    box("llama-server<br><small>Qwen3.5-2B + LoRA · 1.2 GB · offline</small>"),
    box("Song JSON<br><small>tempo, key, 4 tracks</small>"),
    box("to_midi.py"),
    box(".mid file<br><small>play.py · GarageBand · synth</small>", "#1e3b2b")]) + '</div>'
steps = [("1", "Define the task", "task description + 5 genre seeds"), ("2", "Upload", "free"),
         ("3", "Teacher writes test set", "the exam · $1.68"), ("4", "Teacher evaluation", "target 96% · $2.17"),
         ("5", "Teacher writes 300 training songs", "$7.02"), ("6", "Train student", "LoRA, 2 epochs · $0.23"),
         ("7", "Good enough?", "no → add data for its mistakes, back to 5"), ("8–11", "Run on the Mac", "merge → GGUF → 4-bit → serve")]
flow2 = '<div class="steps">' + "".join(
    f'<div class="st{" loop" if n in ("5","6","7") else ""}"><b>{n}</b><div>{t}<br><small>{s}</small></div></div>' for n, t, s in steps
) + '</div><p class="cap">Steps 5–7 (highlighted) are the loop you repeat at the hackathon.</p>'
bars = [("Base 2B (untrained)", 27.8, "#666"), ("Our student (2B + LoRA)", 73.5, "#4dabf7"), ("Teacher (GLM-5.3)", 96.2, "#b197fc")]
chart = '<div class="chart">' + "".join(
    f'<div class="row"><span>{l}</span><div class="bar"><div style="width:{v}%;background:{c}">{v}%</div></div></div>' for l, v, c in bars
) + '</div>'
blocks = iter([flow1, flow2, chart])
md = re.sub(r"```mermaid\n.*?```", lambda m: f"<div>{next(blocks)}</div>", md, flags=re.S)
body = markdown.markdown(md, extensions=["tables", "fenced_code"])
body = body.replace('src="docs/piano_roll.png"', f'src="data:image/png;base64,{b64("piano_roll.png")}"')
player = (f'<div class="pl"><b>Listen:</b> <audio controls src="data:audio/mpeg;base64,{b64("Rainy_Neon_Stride.mp3")}"></audio>'
          f' <a download="Rainy_Neon_Stride.mid" href="data:audio/midi;base64,{b64("Rainy_Neon_Stride.mid")}">.mid</a>'
          ' <small>(free GM soundfont preview; your synth will sound better)</small></div>')
body = body.replace("</p>\n<h2>How it works", "</p>\n" + player + "\n<h2>How it works", 1) if "</p>\n<h2>How it works" in body else body
css = """body{background:#111;color:#ddd;font:15px/1.55 system-ui;max-width:960px;margin:auto;padding:24px}
h1{color:#fff}h2{color:#fff;border-bottom:1px solid #333;padding-bottom:4px;margin-top:36px}h3{color:#eee}
a{color:#8cf}code{background:#222;padding:1px 5px;border-radius:4px;font-size:13px}pre{background:#1a1a1a;padding:12px;border-radius:8px;overflow:auto}
pre code{background:none;padding:0}img{max-width:100%;border-radius:8px}table{border-collapse:collapse;width:100%;font-size:14px}
th,td{border:1px solid #333;padding:6px 8px;text-align:left;vertical-align:top}th{background:#1f1f1f}
.flow{display:flex;align-items:center;flex-wrap:wrap;gap:6px;margin:12px 0}.bx{padding:10px 12px;border-radius:8px;text-align:center;color:#fff}
.bx small,.st small{color:#aaa}.ar{color:#888;font-size:20px}
.steps{display:grid;grid-template-columns:repeat(4,1fr);gap:8px;margin:12px 0}.st{background:#1c1c28;border-radius:8px;padding:10px;display:flex;gap:8px}
.st b{color:#8cf;font-size:18px}.st.loop{background:#2a2238;outline:1px solid #b197fc}.cap{color:#999;font-size:13px}
.chart .row{display:flex;align-items:center;margin:6px 0}.chart span{width:220px;font-size:14px}.bar{flex:1;background:#222;border-radius:6px}
.bar div{padding:4px 8px;border-radius:6px;color:#111;font-weight:600}.pl{background:#1c1c1c;padding:10px;border-radius:8px;margin:12px 0}
.pl audio{vertical-align:middle;width:55%}"""
(d / "process.html").write_text(f"<!doctype html><meta charset=utf-8><title>Mood → MIDI: process</title><style>{css}</style>{body}")
print("ok", "Listen" in body)
