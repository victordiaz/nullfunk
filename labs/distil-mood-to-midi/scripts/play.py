"""Play a .mid through fluidsynth with a good soundbank, reverb and chorus.
  python play.py                      newest song in songs/
  python play.py songs/X.mid --bank sgm --loop
  python play.py songs/X.mid --wav X.wav
  python play.py --banks              list installed banks"""
import argparse, pathlib, shutil, subprocess, sys

here = pathlib.Path(__file__).parent
sf = here / "soundfonts"
BANKS = {"musescore": "MuseScore_General.sf3", "sgm": "SGM-V2.01.sf2", "generaluser": "GeneralUser-GS.sf2"}
installed = {k: sf / v for k, v in BANKS.items() if (sf / v).exists()}

p = argparse.ArgumentParser()
p.add_argument("midi", nargs="?")
p.add_argument("--bank", choices=list(BANKS), help="default: best installed")
p.add_argument("--sf", help="path to any .sf2/.sf3 (overrides --bank)")
p.add_argument("--gain", default="0.6")
p.add_argument("--reverb", type=float, default=0.6, help="room size 0-1 (0 = off)")
p.add_argument("--loop", action="store_true", help="repeat until Ctrl-C")
p.add_argument("--wav", help="render to a .wav file instead of playing")
p.add_argument("--banks", action="store_true")
a = p.parse_args()

if a.banks:
    sys.exit("\n".join(f"{k:12} {v.name}" for k, v in installed.items()) or "no banks in soundfonts/")
if not shutil.which("fluidsynth"):
    sys.exit("fluidsynth not found: brew install fluid-synth")
bank = a.sf or (installed.get(a.bank) if a.bank else next(iter(installed.values()), None))
if not bank:
    sys.exit(f"bank not found in {sf}")
midi = pathlib.Path(a.midi) if a.midi else max((here / "songs").glob("*.mid"), key=lambda f: f.stat().st_mtime)

fx = ["-r", "48000", "-o", "synth.polyphony=512",
      "-R", "1" if a.reverb else "0", "-C", "1",
      "-o", f"synth.reverb.room-size={a.reverb}", "-o", "synth.reverb.level=0.5",
      "-o", "synth.reverb.width=0.8", "-o", "synth.chorus.level=1.2"]
cmd = ["fluidsynth", "-ni", "-q", "-g", a.gain] + fx
if a.wav:
    subprocess.run(cmd + ["-F", a.wav, str(bank), str(midi)], check=True)
    sys.exit(print("wrote", a.wav))
print(f"playing {midi.name} with {pathlib.Path(bank).name} (Ctrl-C to stop)")
try:
    while True:
        subprocess.run(cmd + ["-a", "coreaudio", str(bank), str(midi)], stdout=subprocess.DEVNULL, check=True)
        if not a.loop:
            break
except KeyboardInterrupt:
    pass
