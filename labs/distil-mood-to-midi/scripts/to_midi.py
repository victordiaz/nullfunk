"""Turn the model's JSON piece into a .mid file: python to_midi.py piece.json out.mid"""
import json, sys
import mido

def to_midi(piece, path, tpb=480):
    mid = mido.MidiFile(ticks_per_beat=tpb)
    meta = mido.MidiTrack()
    num, den = map(int, piece.get("time_signature", "4/4").split("/"))
    meta.append(mido.MetaMessage("set_tempo", tempo=mido.bpm2tempo(piece["tempo_bpm"])))
    meta.append(mido.MetaMessage("time_signature", numerator=num, denominator=den))
    meta.append(mido.MetaMessage("track_name", name=piece.get("title", "piece")))
    mid.tracks.append(meta)
    for t in piece["tracks"]:
        ch = t["channel"]
        tr = mido.MidiTrack()
        tr.append(mido.MetaMessage("track_name", name=t["role"]))
        if ch != 9:
            tr.append(mido.Message("program_change", channel=ch, program=t["program"], time=0))
        ev = []
        for pitch, start, dur, vel in t["notes"]:
            ev.append((round(start * tpb), 1, pitch, vel))
            ev.append((round((start + dur) * tpb), 0, pitch, 0))
        ev.sort()
        now = 0
        for tick, on, pitch, vel in ev:
            tr.append(mido.Message("note_on" if on else "note_off", channel=ch,
                                   note=pitch, velocity=vel, time=tick - now))
            now = tick
        mid.tracks.append(tr)
    mid.save(path)

if __name__ == "__main__":
    raw = open(sys.argv[1]).read()
    to_midi(json.loads(raw), sys.argv[2])
