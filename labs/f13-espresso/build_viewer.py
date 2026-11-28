"""Bundle out/*.svg (+ photos) into one self-contained, dark viewer page."""
import base64, json, os, re

OUT = os.path.join(os.path.dirname(__file__), "out")
meta = json.load(open(f"{OUT}/meta.json"))


def scope_ids(svg, p):
    svg = re.sub(r'\bid="([^"]+)"', lambda m: f'id="{p}{m.group(1)}"', svg)
    svg = re.sub(r'url\(#([^)]+)\)', lambda m: f'url(#{p}{m.group(1)})', svg)
    svg = re.sub(r'href="#([^"]+)"', lambda m: f'href="#{p}{m.group(1)}"', svg)
    svg = re.sub(r'<\?xml[^>]*>', '', svg)
    return svg


cards = []
for i, m in enumerate(meta):
    if not m["ok"]:
        continue
    svg = scope_ids(open(f"{OUT}/{m['name']}.svg").read(), f"s{i}_")
    photo = ""
    if m["photo"] and os.path.exists(f"{OUT}/{m['name']}.png"):
        b64 = base64.b64encode(open(f"{OUT}/{m['name']}.png", "rb").read()).decode()
        photo = f'<img class="photo" src="data:image/png;base64,{b64}">'
    opts = " ".join(f"{k}={v}" for k, v in m["opts"].items() if k != "photo")
    cards.append(f'''<figure class="card" data-photo="{1 if photo else 0}">
  <div class="stage">{photo}<div class="draw">{svg}</div></div>
  <figcaption><span class="req">{m["request"]}</span><span class="meta">{opts} · {m["seconds"]}s</span>
  <span class="tools">{'<input type="range" min="0" max="100" value="0" class="fade" title="drawing ↔ photo">' if photo else ''}<button data-a="trace">trace</button><button data-a="explode">explode</button></span></figcaption>
</figure>''')

html = f'''<!doctype html><html><head><meta charset="utf-8"><title>Espresso experiments</title>
<style>
:root{{color-scheme:dark}}
body{{margin:0;background:#0d0d0f;color:#cfcfd4;font:14px/1.4 ui-sans-serif,system-ui,sans-serif}}
header{{padding:40px 48px 8px}} h1{{font-weight:500;font-size:20px;margin:0;color:#eee}}
header p{{margin:6px 0 0;color:#77777f}}
main{{display:grid;grid-template-columns:repeat(auto-fill,minmax(360px,1fr));gap:28px;padding:28px 48px 80px}}
.card{{margin:0}}
.stage{{position:relative;aspect-ratio:1;background:#f4f2ee;border-radius:10px;overflow:hidden}}
.stage .photo,.stage .draw{{position:absolute;inset:0;width:100%;height:100%}}
.stage .photo{{object-fit:contain;opacity:0;transition:opacity .2s}}
.stage .draw svg{{width:100%;height:100%;display:block}}
.stage .draw svg [data-component-id]{{transition:transform 1.2s cubic-bezier(.2,.8,.2,1)}}
figcaption{{display:flex;flex-direction:column;gap:4px;padding:10px 2px}}
.req{{color:#e6e6ea}} .meta{{color:#66666e;font-size:12px}}
.tools{{display:flex;gap:10px;align-items:center;margin-top:4px}}
button{{background:none;border:0;color:#8a8a93;font:inherit;font-size:12px;cursor:pointer;padding:0}}
button:hover{{color:#fff}}
input[type=range]{{accent-color:#bbb;width:110px}}
</style></head><body>
<header><h1>Espresso · first experiments</h1><p>words in, one SVG out. slide to fade into the photo, trace to redraw it, explode to pull the parts apart.</p></header>
<main>{"".join(cards)}</main>
<script>
document.querySelectorAll('.card').forEach(card=>{{
  const svg=card.querySelector('svg'), photo=card.querySelector('.photo'), draw=card.querySelector('.draw');
  const fade=card.querySelector('.fade');
  if(fade) fade.oninput=()=>{{const v=fade.value/100; photo.style.opacity=v; draw.style.opacity=1-v*0.85;}};
  card.querySelector('[data-a=trace]').onclick=()=>{{
    const shapes=[...svg.querySelectorAll('path,rect,circle,ellipse,polygon,polyline,line')];
    shapes.forEach((s,i)=>{{
      const cs=getComputedStyle(s); let L=1000; try{{L=s.getTotalLength()}}catch(e){{}}
      const fill=cs.fill, col=(fill&&fill!=='none')?fill:cs.stroke;
      s.getAnimations().forEach(a=>a.cancel());
      const d=Math.min(2400,400+L*1.5), delay=i*(3500/shapes.length);
      s.animate([{{stroke:col,strokeWidth:2,strokeDasharray:L,strokeDashoffset:L,fillOpacity:0}},
                 {{stroke:col,strokeWidth:2,strokeDasharray:L,strokeDashoffset:0,fillOpacity:0,offset:.75}},
                 {{strokeDashoffset:0,fillOpacity:1}}],{{duration:d,delay,easing:'ease-in-out',fill:'backwards'}});
    }});
    svg.querySelectorAll('text').forEach(t=>t.animate([{{opacity:0}},{{opacity:0,offset:.8}},{{opacity:1}}],{{duration:4500}}));
  }};
  let exploded=false;
  card.querySelector('[data-a=explode]').onclick=()=>{{
    exploded=!exploded;
    const vb=svg.viewBox.baseVal, cx=vb.x+vb.width/2, cy=vb.y+vb.height/2;
    svg.querySelectorAll(':scope > [data-component-id], :scope > g > [data-component-id]').forEach(g=>{{
      if(!exploded){{g.style.transform='';return}}
      const b=g.getBBox(), dx=b.x+b.width/2-cx, dy=b.y+b.height/2-cy, k=0.45;
      g.style.transform=`translate(${{dx*k}}px,${{dy*k}}px)`;
    }});
  }};
}});
</script></body></html>'''
open(f"{OUT}/index.html", "w").write(html)
print(f"{len(cards)} cards, {os.path.getsize(f'{OUT}/index.html')//1024} KB")
