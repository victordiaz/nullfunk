import json
from to_midi import to_midi
D = "dataset-uploads/root-v1/"

def chords(prog, vel, length=4):
    return [[p, i*length, length, vel] for i, ch in enumerate(prog) for p in ch]

def seq(pattern):  # pattern: list of (pitch, dur) laid end to end; pitch None = rest
    out, t = [], 0
    for p, d in pattern:
        if p is not None: out.append([p, t, d, 90])
        t += d
    return out

# 1 rainy, energized, walking: A minor, 124 bpm, driving
am, f, c, g = [57,60,64], [53,57,60], [48,52,55], [55,59,62]
p1 = {"title": "Wet Pavement Sprint", "tempo_bpm": 124, "key": "A minor", "time_signature": "4/4", "bars": 4,
 "tracks": [
  {"role": "chords", "program": 89, "channel": 0, "notes": chords([am, f, c, g], 60)},
  {"role": "bass", "program": 38, "channel": 1, "notes": [[r, i*0.5, 0.5, 100] for i, r in enumerate([45]*8 + [41]*8 + [36]*8 + [43]*8)]},
  {"role": "melody", "program": 81, "channel": 2, "notes": seq([(76,0.5),(74,0.5),(72,1),(69,1),(72,1),
       (72,0.5),(74,0.5),(76,1),(77,1),(76,1), (79,1),(76,0.5),(74,0.5),(72,2), (74,0.5),(72,0.5),(71,1),(74,1),(76,1)])},
  {"role": "drums", "channel": 9, "notes": [n for b in range(16) for n in ([[36, b, 0.25, 110]] + ([[38, b, 0.25, 95]] if b % 2 else []) + [[42, b+0.5, 0.25, 70]])]}]}

# 2 sunny lazy sunday: F major, 84 bpm, electric piano, no drums
fm7, em7, dm7, cm7 = [53,57,60,64], [52,55,59,62], [50,53,57,60], [48,52,55,59]
p2 = {"title": "Balcony Coffee", "tempo_bpm": 84, "key": "F major", "time_signature": "4/4", "bars": 4,
 "tracks": [
  {"role": "chords", "program": 4, "channel": 0, "notes": chords([fm7, em7, dm7, cm7], 55)},
  {"role": "bass", "program": 32, "channel": 1, "notes": [[r, i*2, 2, 75] for i, r in enumerate([41, 48, 40, 47, 38, 45, 36, 43])]},
  {"role": "melody", "program": 73, "channel": 2, "notes": seq([(None,1),(72,1),(69,1),(67,1), (69,2),(64,2),
       (None,1),(65,1),(69,1),(72,1), (67,3),(None,1)])}]}

# 3 late night, can't sleep, anxious: D minor, 68 bpm, pad + sparse piano, no drums
dm, bb, gm, a = [50,57,62,65], [46,53,58,62], [43,50,55,58], [45,52,57,61]
p3 = {"title": "3 AM Window", "tempo_bpm": 68, "key": "D minor", "time_signature": "4/4", "bars": 4,
 "tracks": [
  {"role": "chords", "program": 89, "channel": 0, "notes": chords([dm, bb, gm, a], 45)},
  {"role": "bass", "program": 33, "channel": 1, "notes": [[r, i*4, 4, 60] for i, r in enumerate([38, 34, 31, 33])]},
  {"role": "melody", "program": 0, "channel": 2, "notes": seq([(74,1.5),(None,0.5),(77,0.5),(76,0.5),(None,1), (74,3),(None,1),
       (70,1.5),(None,0.5),(72,0.5),(74,0.5),(None,1), (73,4)])}]}

seeds = [
 ("it's raining today but i'm super energized, walking fast down the street with my headphones on", p1),
 ("lazy sunday morning, sunny, sitting on the balcony with a coffee, kind of happy and calm", p2),
 ("late at night, can't sleep, a bit anxious, looking at the city lights from my window", p3),
]
with open(D + "train.jsonl", "w") as fh:
    for i, (txt, p) in enumerate(seeds, 1):
        fh.write(json.dumps({"messages": [{"role": "user", "content": txt}, {"role": "assistant", "content": json.dumps(p, separators=(",", ":"))}]}) + "\n")
        to_midi(p, f"out/seed{i}.mid")
        print(i, len(json.dumps(p, separators=(",", ":"))), "chars")
