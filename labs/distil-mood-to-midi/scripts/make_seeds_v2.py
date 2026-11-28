import json
from to_midi import to_midi
D = "dataset-uploads/root-v2/"

def chords(prog, vel, length=4, offs=0):
    return [[p, i*length+offs, length, vel] for i, ch in enumerate(prog) for p in ch]
def seq(pattern, vel=95, t=0):
    out = []
    for p, d in pattern:
        if p is not None: out.append([p, t, d, vel])
        t += d
    return out
def drums(bars, hits):  # hits: list of (pitch, [beats within bar], vel, dur)
    return sorted([[p, b*4+x, d, v] for b in range(bars) for p, xs, v, d in hits for x in xs], key=lambda n: n[1])

# 1 drum and bass, F minor 174: Fm Db Ab Eb
dnb = {"title": "Neon Puddles", "tempo_bpm": 174, "key": "F minor", "time_signature": "4/4", "bars": 4, "tracks": [
 {"role": "chords", "program": 89, "channel": 0, "notes": chords([[53,56,60],[49,53,56],[48,51,56],[51,55,58]], 55)},
 {"role": "bass", "program": 38, "channel": 1, "notes": [n for i, r in enumerate([29, 25, 32, 27]) for n in ([[r, i*4, 1.5, 110], [r, i*4+2.5, 0.5, 100], [r+12, i*4+3, 1, 95]])]},
 {"role": "melody", "program": 81, "channel": 2, "notes": seq([(72,0.5),(75,0.5),(77,1),(80,1),(77,1), (73,1.5),(72,0.5),(68,2), (72,0.5),(75,0.5),(77,1),(79,1),(80,1), (82,1.5),(80,0.5),(79,2)])},
 {"role": "drums", "channel": 9, "notes": drums(4, [(36,[0,2.5],115,0.25),(38,[1,3],110,0.25),(38,[1.75,3.75],50,0.25),(42,[0,0.5,1,1.5,2,2.5,3,3.5],65,0.25)])}]}

# 2 lo-fi hip hop, F major 82, swung
lofi = {"title": "Balcony Steam", "tempo_bpm": 82, "key": "F major", "time_signature": "4/4", "bars": 4, "tracks": [
 {"role": "chords", "program": 4, "channel": 0, "notes": chords([[53,57,60,64],[52,55,59,62],[50,53,57,60],[48,52,55,59]], 55)},
 {"role": "bass", "program": 33, "channel": 1, "notes": [[r, i*2, 1.67, 80] for i, r in enumerate([41, 41, 40, 45, 38, 41, 36, 43])]},
 {"role": "melody", "program": 11, "channel": 2, "notes": seq([(None,0.67),(72,0.33),(69,1),(67,0.67),(65,1.33), (64,2),(None,2), (None,0.67),(72,0.33),(74,1),(72,0.67),(69,1.33), (67,3),(None,1)], 80)},
 {"role": "drums", "channel": 9, "notes": drums(4, [(36,[0,2.67],90,0.25),(38,[1,3],75,0.25),(42,[0,0.67,1,1.67,2,2.67,3,3.67],45,0.2)])}]}

# 3 metal, E minor 160: E5 C5 D5 B5 chugs
pc = lambda r: [r, r+7, r+12]
metal = {"title": "Clock Out, Lift Heavy", "tempo_bpm": 160, "key": "E minor", "time_signature": "4/4", "bars": 4, "tracks": [
 {"role": "chords", "program": 30, "channel": 0, "notes": [[p, i*4+x, 0.5 if x < 2 else 2, 110] for i, r in enumerate([40, 36, 38, 35]) for x in (0, 0.5, 1, 1.5, 2) for p in pc(r)]},
 {"role": "bass", "program": 34, "channel": 1, "notes": [[r, i*4+x*0.5, 0.5, 110] for i, r in enumerate([28, 24, 26, 23]) for x in range(8)]},
 {"role": "melody", "program": 29, "channel": 2, "notes": seq([(76,1),(79,0.5),(78,0.5),(76,1),(74,1), (72,2),(71,1),(72,1), (74,1),(76,0.5),(74,0.5),(72,1),(71,1), (71,4)], 105)},
 {"role": "drums", "channel": 9, "notes": drums(4, [(36,[0,0.5,1,1.5,2,2.5,3,3.5],105,0.25),(38,[1,3],120,0.25),(49,[0],100,1)])}]}

# 4 house, A minor 124
house = {"title": "Mirror, Keys, Go", "tempo_bpm": 124, "key": "A minor", "time_signature": "4/4", "bars": 4, "tracks": [
 {"role": "chords", "program": 0, "channel": 0, "notes": [[p, i*4+x, 0.4, 85] for i, ch in enumerate([[57,60,64,67],[53,57,60,64],[55,59,62,65],[52,55,59,64]]) for x in (0.5, 1.5, 2.5, 3.25) for p in ch]},
 {"role": "bass", "program": 39, "channel": 1, "notes": [[r, i*4+x, 0.4, 100] for i, r in enumerate([45, 41, 43, 40]) for x in (0.5, 1.5, 2.5, 3.5)]},
 {"role": "melody", "program": 80, "channel": 2, "notes": seq([(None,2),(76,0.5),(76,0.5),(79,1), (77,1),(76,1),(72,2), (None,2),(76,0.5),(76,0.5),(81,1), (79,1.5),(76,0.5),(76,2)], 90)},
 {"role": "drums", "channel": 9, "notes": drums(4, [(36,[0,1,2,3],115,0.25),(39,[1,3],95,0.25),(46,[0.5,1.5,2.5,3.5],70,0.25)])}]}

# 5 ambient, D minor 66, 8 bars, no drums
amb = {"title": "3 AM Window", "tempo_bpm": 66, "key": "D minor", "time_signature": "4/4", "bars": 8, "tracks": [
 {"role": "chords", "program": 89, "channel": 0, "notes": chords([[50,57,62,65],[46,53,58,62],[43,50,55,58],[45,52,57,61]], 45, 8)},
 {"role": "bass", "program": 38, "channel": 1, "notes": [[r, i*8, 8, 55] for i, r in enumerate([26, 34, 31, 33])]},
 {"role": "melody", "program": 11, "channel": 2, "notes": seq([(None,2),(74,1),(77,1),(76,2),(74,2), (None,2),(70,1),(72,1),(74,4), (None,2),(67,1),(70,1),(72,2),(69,2), (None,2),(73,1),(76,1),(74,4)], 60)}]}

seeds = [
 ("it's raining today but i'm super energized, walking fast down the street with my headphones on", dnb),
 ("lazy sunday morning, sunny, sitting on the balcony with a coffee, kind of happy and calm", lofi),
 ("absolutely furious after a terrible day at work, heading to the gym to lift something heavy", metal),
 ("friday night, getting ready to go out with my friends, excited and a bit tipsy already", house),
 ("late at night, can't sleep, a bit anxious, looking at the city lights from my window", amb),
]
with open(D + "train.jsonl", "w") as fh:
    for i, (txt, p) in enumerate(seeds, 1):
        fh.write(json.dumps({"messages": [{"role": "user", "content": txt}, {"role": "assistant", "content": json.dumps(p, separators=(",", ":"))}]}) + "\n")
        to_midi(p, f"out/v2_seed{i}.mid")
        print(i, p["title"], len(json.dumps(p, separators=(",", ":"))), "chars")
