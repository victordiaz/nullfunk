import json, os, re, sys, time
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(__file__))
from espresso import draw

OUT = os.path.join(os.path.dirname(__file__), "out")
JOBS = [
    # Reonic track: site visit
    ("house_solar", "a detached family house with solar panels on the roof and a heat pump beside it", dict(labels=True, photo=True)),
    ("heatpump_de", "an air source heat pump outdoor unit", dict(labels=True, language="de")),
    ("heatpump_diagram", "diagram of how an air source heat pump works", dict(photo=True)),
    ("fusebox", "a residential electrical fuse box, door open", dict(labels=True)),
    ("sitevisit_flow", "flowchart of a solar installer site visit: arrive, photograph roof, check roof orientation, measure roof area, inspect fuse box, check meter, note shading, customer sign-off", {}),
    ("roof_pie", "donut chart of roof area by orientation: South 42, East 18, West 22, North 18", {}),
    # Map + data
    ("berlin_map", "map of Berlin with the TV Tower, Brandenburg Gate and Tempelhof Field marked", {}),
    ("energy_line", "line chart of a home's solar output by hour: 6h 0, 8h 1.2, 10h 3.1, 12h 4.4, 14h 4.0, 16h 2.6, 18h 0.9, 20h 0", {}),
    # Creative
    ("robot_photo", "a friendly toy robot", dict(photo=True, labels=True)),
    ("synth", "a modular synthesizer with patch cables", dict(labels=True)),
    ("ear", "the human ear, labelled", dict(photo=True)),
    ("dream_mindmap", "mind map of a dream: falling, a red door, my grandmother, the sea, being late for an exam", {}),
]

def run(job):
    name, req, kw = job
    t = time.time()
    try:
        r = draw(req, **kw)
    except Exception as e:
        return name, req, kw, None, str(e), time.time() - t
    open(f"{OUT}/{name}.svg", "w").write(r["svg"])
    if "png" in r:
        open(f"{OUT}/{name}.png", "wb").write(r["png"])
    return name, req, kw, r, None, time.time() - t

meta = []
with ThreadPoolExecutor(2) as ex:
    futs = []
    for j in JOBS:
        futs.append(ex.submit(run, j)); time.sleep(0.6)
    for f in futs:
        name, req, kw, r, err, dt = f.result()
        n = len(re.findall(r"data-component-id", r["svg"])) if r else 0
        print(f"{name:18s} {dt:5.1f}s {'ERR '+err if err else 'ok'} {'photo' if r and 'png' in r else ''} comps={n} size={len(r['svg'])//1024 if r else 0}KB", flush=True)
        meta.append(dict(name=name, request=req, opts=kw, ok=err is None, photo=bool(r and "png" in r), seconds=round(dt, 1)))
json.dump(meta, open(f"{OUT}/meta.json", "w"), indent=1)
