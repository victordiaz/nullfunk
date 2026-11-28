# /// script
# requires-python = ">=3.10"
# dependencies = ["requests", "pillow"]
# ///
"""Gemini "Nano Banana" image generation / editing, plus character modeling sheets.

The API key is read from GEMINI_API_KEY (environment or the repo's gitignored .env).
Never pass it on the command line or commit it.

Usage:
    # one image, optional reference images
    uv run tools/nano_banana.py gen "a chrome robot dog" --out output/nb
    uv run tools/nano_banana.py gen "Put this person in a T-pose" --image photo.jpg

    # clean modeling sheet (T-poses + face close-ups) for a person, built from
    # <refs>/<name>_*.jpg photos; written to <out>/<name>/
    uv run tools/nano_banana.py sheet imanol \
        --refs labs/3d-viewer/references --out labs/3d-viewer/references/generated
    uv run tools/nano_banana.py sheet imanol --views t_front face_side   # subset

    uv run tools/nano_banana.py models          # list image models the key can use
"""
import argparse
import base64
import io
import os
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import requests
from PIL import Image, ImageOps

API = "https://generativelanguage.googleapis.com/v1beta"
DEFAULT_MODEL = "gemini-3-pro-image"  # Nano Banana Pro
REPO = Path(__file__).resolve().parent.parent

# ── shared modeling-sheet rules ─────────────────────────────────────────────
STYLE = (
    "Photorealistic 3D-modeling reference photo of the SAME real person shown in the "
    "reference images. Preserve their exact identity: face shape, proportions, skin tone, "
    "hairline, haircut, beard, ears and body build. Keep the same clothing (colours, "
    "fit, shoes) as in the references. "
    "Seamless flat neutral mid-grey studio background (#808080), no floor line, no props, "
    "no text, no watermark. Soft, even, shadowless studio lighting from the front, no "
    "dramatic rim light, no cast shadows on the background. "
    "Orthographic-looking camera: long telephoto lens, zero perspective distortion, "
    "camera exactly level with the subject. Sharp focus everywhere, high detail, neutral "
    "colour, no stylisation, no beautification."
)

TPOSE = (
    "Full body, head to toe, entire figure visible and centred with a small even margin, "
    "not cropped. Standard character-rigging T-pose: standing perfectly upright, arms "
    "fully extended straight out to the sides horizontally at shoulder height, elbows "
    "straight, palms facing down, fingers together and straight; legs straight, feet "
    "parallel and slightly apart (about shoulder width), weight even. Neutral relaxed "
    "face, mouth closed, looking straight ahead. Same scale and framing as a matching "
    "front/side/back turnaround so the views line up."
)

FACE = (
    "Head-and-shoulders close-up for head modeling: crop from just above the top of the "
    "hair to the collarbones, head centred and filling most of the frame. Neutral "
    "expression, mouth closed, eyes open looking level, head not tilted. Hair and ears "
    "fully visible."
)

VIEWS = {
    "t_front": f"{TPOSE} View: exact front view, body facing the camera squarely.",
    "t_side": f"{TPOSE} View: exact 90-degree right profile (subject faces the right edge "
              "of the image). Because the arms are spread sideways in the T-pose, from "
              "this side view they point straight AT the camera and straight away from it: "
              "the near arm is seen end-on, strongly foreshortened, as a hand and sleeve "
              "directly in front of the shoulder at shoulder height. Do NOT show the arms "
              "reaching forward, lowered or bent.",
    "t_back": f"{TPOSE} View: exact back view, subject facing directly away from the camera.",
    "face_front": f"{FACE} View: exact front view, face square to the camera, symmetric.",
    "face_side": f"{FACE} View: exact 90-degree right profile (subject faces the right "
                 "edge of the image), ear centred in the head.",
    "face_3q": f"{FACE} View: three-quarter view, head turned 45 degrees to their left.",
    "face_back": f"{FACE} View: exact back of the head, showing haircut and neckline.",
}
ANCHORS = {v: ("t_front" if v.startswith("t_") else "face_front") for v in VIEWS}
DEFAULT_VIEWS = ["t_front", "t_side", "t_back", "face_front", "face_side", "face_3q"]


# ── helpers ─────────────────────────────────────────────────────────────────
def api_key():
    key = os.environ.get("GEMINI_API_KEY")
    env = REPO / ".env"
    if not key and env.exists():
        for line in env.read_text().splitlines():
            if line.startswith("GEMINI_API_KEY="):
                key = line.split("=", 1)[1].strip().strip('"').strip("'")
    if not key:
        sys.exit("GEMINI_API_KEY is not set (environment or .env)")
    return key


def encode_image(path, max_side=1536):
    """Load, apply EXIF rotation, downscale and JPEG-encode a reference image."""
    img = ImageOps.exif_transpose(Image.open(path)).convert("RGB")
    img.thumbnail((max_side, max_side))
    buf = io.BytesIO()
    img.save(buf, "JPEG", quality=90)
    return {"inline_data": {"mime_type": "image/jpeg", "data": base64.b64encode(buf.getvalue()).decode()}}


def generate(prompt, images, out_path, model, aspect, size, key):
    body = {
        "contents": [{"role": "user", "parts": [{"text": prompt}, *images]}],
        "generationConfig": {
            "responseModalities": ["TEXT", "IMAGE"],
            "imageConfig": {"aspectRatio": aspect, "imageSize": size},
        },
    }
    r = requests.post(
        f"{API}/models/{model}:generateContent",
        headers={"x-goog-api-key": key, "Content-Type": "application/json"},
        json=body,
        timeout=300,
    )
    try:
        data = r.json()
    except ValueError:
        raise RuntimeError(f"{r.status_code} {r.text[:300]}")
    if "error" in data:
        raise RuntimeError(f"{data['error'].get('code')} {data['error'].get('message')}")

    parts = (data.get("candidates") or [{}])[0].get("content", {}).get("parts", [])
    blobs = [p for p in parts if "inlineData" in p or "inline_data" in p]
    if not blobs:
        text = " ".join(p.get("text", "") for p in parts)
        reason = (data.get("candidates") or [{}])[0].get("finishReason") or data.get("promptFeedback")
        raise RuntimeError(f"no image returned ({reason}) {text[:300]}")
    blob = blobs[-1].get("inlineData") or blobs[-1].get("inline_data")
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(base64.b64decode(blob["data"]))
    return out_path


# ── commands ────────────────────────────────────────────────────────────────
def cmd_gen(a):
    images = [encode_image(p) for p in a.image]
    out = Path(a.out) / f"{a.name}.png"
    print(generate(a.prompt, images, out, a.model, a.aspect_ratio, a.size, api_key()))


def cmd_sheet(a):
    refs = sorted(Path(a.refs).glob(f"{a.name}_*.jp*g")) + sorted(Path(a.refs).glob(f"{a.name}_*.png"))
    if not refs:
        sys.exit(f"no reference photos matching {a.refs}/{a.name}_*")
    print(f"{len(refs)} reference photos: {', '.join(p.name for p in refs)}")
    images = [encode_image(p) for p in refs]
    key = api_key()
    out_dir = Path(a.out) / a.name
    out = lambda view: out_dir / f"{a.name}_{view}.png"

    def job(view):
        prompt = f"{STYLE}\n\n{VIEWS[view]}"
        imgs = images
        # anchor every other view to the generated front view of the same group so
        # pose, proportions and framing scale stay consistent across the turnaround
        anchor = ANCHORS.get(view)
        if anchor and anchor != view and out(anchor).exists():
            imgs = [*images, encode_image(out(anchor), 2048)]
            prompt += (f"\n\nThe LAST reference image is the approved front view: match its "
                       "exact pose, body proportions, clothing, lighting, background and "
                       "framing scale (same head height and position in frame).")
        if a.extra:
            prompt += f"\n\n{a.extra}"
        try:
            return f"ok   {generate(prompt, imgs, out(view), a.model, a.aspect_ratio, a.size, key)}"
        except Exception as e:  # report and keep the other views going
            return f"FAIL {view}: {e}"

    # front views first (they anchor the rest), then everything else in parallel
    first = [v for v in a.views if v in ("t_front", "face_front")]
    rest = [v for v in a.views if v not in first]
    with ThreadPoolExecutor(max_workers=a.workers) as pool:
        for batch in (first, rest):
            for line in pool.map(job, batch):
                print(line)


def cmd_models(_a):
    r = requests.get(f"{API}/models", params={"pageSize": 200}, headers={"x-goog-api-key": api_key()}, timeout=60)
    for m in r.json().get("models", []):
        if "image" in m["name"] or "banana" in m.get("displayName", "").lower():
            print(f"{m['name'].removeprefix('models/'):40} {m.get('displayName', '')}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)

    def common(p, aspect):
        p.add_argument("--model", default=DEFAULT_MODEL)
        p.add_argument("--aspect-ratio", default=aspect, help="1:1, 3:4, 4:3, 9:16, 16:9, ...")
        p.add_argument("--size", default="2K", choices=["1K", "2K", "4K"])

    g = sub.add_parser("gen", help="one image from a prompt (+ optional reference images)")
    g.add_argument("prompt")
    g.add_argument("--image", action="append", default=[], help="reference image (repeatable)")
    g.add_argument("--out", default="output/nano_banana")
    g.add_argument("--name", default="image")
    common(g, "1:1")
    g.set_defaults(fn=cmd_gen)

    s = sub.add_parser("sheet", help="T-pose + face modeling sheet for a person")
    s.add_argument("name", help="person prefix of the reference photos, e.g. imanol")
    s.add_argument("--refs", default="labs/3d-viewer/references")
    s.add_argument("--out", default="labs/3d-viewer/references/generated")
    s.add_argument("--views", nargs="+", default=DEFAULT_VIEWS, choices=list(VIEWS))
    s.add_argument("--extra", default="", help="extra prompt text appended to every view")
    s.add_argument("--workers", type=int, default=3)
    common(s, "1:1")
    s.set_defaults(fn=cmd_sheet)

    m = sub.add_parser("models", help="list image models available to the key")
    m.set_defaults(fn=cmd_models)

    a = ap.parse_args()
    a.fn(a)


if __name__ == "__main__":
    main()
