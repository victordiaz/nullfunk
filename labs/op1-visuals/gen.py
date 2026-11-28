import json, os, sys, time
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "f13-espresso"))
from espresso import draw
S = "minimal flat line drawing, simple geometric shapes, few parts"
JOBS = {
 "tape": f"two cassette tape reels connected by a tape, {S}",
 "tombola": f"a hexagon containing several bouncing balls, {S}",
 "vu": f"an analog VU meter with a needle, {S}",
 "spring": f"a coiled metal spring, {S}",
 "cow": f"a cartoon cow, {S}",
 "rocket": f"a cartoon rocket, {S}",
 "robot": f"a cartoon robot playing a keyboard, {S}",
 "speaker": f"a loudspeaker cone with sound waves, {S}",
 "keyboard": f"a small synthesizer keyboard with four round knobs, {S}",
 "planet": f"a planet with rings and small moons, {S}",
 "radio": f"a portable radio with antenna, {S}",
 "flower": f"a flower with many petals, {S}",
}
def run(k):
    t=time.time()
    try:
        r=draw(JOBS[k]); open(f"svg/{k}.svg","w").write(r["svg"]); return k, round(time.time()-t,1), len(r["svg"])
    except Exception as e: return k, "ERR", str(e)[:200]
with ThreadPoolExecutor(3) as ex:
    for res in ex.map(run, JOBS): print(*res, flush=True)
