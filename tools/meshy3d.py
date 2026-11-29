# /// script
# requires-python = ">=3.10"
# dependencies = ["requests", "pillow"]
# ///
"""Meshy image-to-3D: turn reference images into a textured GLB.

The API key is read from MESHY_API_KEY (environment or the repo's gitignored .env).

Usage:
    # one image (image-to-3d) or 2-4 views of the same subject (multi-image-to-3d)
    uv run tools/meshy3d.py create front.png [side.png back.png] --out output/meshy/victor.glb
    uv run tools/meshy3d.py create front.png --pose t-pose --polycount 30000 --out victor.glb

    # resume / re-download a task
    uv run tools/meshy3d.py fetch <task_id> --multi --out victor.glb

    # rig a T-pose GLB (Mixamo-compatible skeleton) and bake library animations onto it
    uv run tools/meshy3d.py library --search talk            # list action ids (free)
    uv run tools/meshy3d.py animate victor_tpose.glb --actions 28 56 308 --height 1.83 --out victor_anim.glb
"""
import argparse
import base64
import io
import json
import os
import sys
import time
from pathlib import Path

import requests
from PIL import Image, ImageOps

API = "https://api.meshy.ai/openapi/v1"
REPO = Path(__file__).resolve().parent.parent


def api_key():
    key = os.environ.get("MESHY_API_KEY")
    env = REPO / ".env"
    if not key and env.exists():
        for line in env.read_text().splitlines():
            if line.startswith("MESHY_API_KEY="):
                key = line.split("=", 1)[1].strip().strip('"').strip("'")
    if not key:
        sys.exit("MESHY_API_KEY is not set (environment or .env)")
    return key


def data_uri(path, max_side=1536):
    img = ImageOps.exif_transpose(Image.open(path)).convert("RGB")
    img.thumbnail((max_side, max_side))
    buf = io.BytesIO()
    img.save(buf, "JPEG", quality=92)
    return "data:image/jpeg;base64," + base64.b64encode(buf.getvalue()).decode()


def headers():
    return {"Authorization": f"Bearer {api_key()}", "Content-Type": "application/json"}


def endpoint(multi):
    return f"{API}/{'multi-image-to-3d' if multi else 'image-to-3d'}"


def create(a):
    multi = len(a.images) > 1
    body = {
        "ai_model": a.model,
        "topology": "triangle",
        "target_polycount": a.polycount,
        "should_remesh": True,
        "should_texture": True,
        "enable_pbr": False,
        "symmetry_mode": "auto",
    }
    if a.pose:
        body["pose_mode"] = a.pose
    if a.texture_prompt:
        body["texture_prompt"] = a.texture_prompt
    if multi:
        body["image_urls"] = [data_uri(p) for p in a.images]
    else:
        body["image_url"] = data_uri(a.images[0])
    r = requests.post(endpoint(multi), headers=headers(), json=body, timeout=120)
    if r.status_code >= 300:
        sys.exit(f"create failed: {r.status_code} {r.text[:500]}")
    task = r.json()["result"]
    print(f"task {task} ({'multi-image' if multi else 'image'}-to-3d)", flush=True)
    wait_and_download(task, multi, a.out)


def _assert_safe_https_url(url: str) -> str:
    from urllib.parse import urlparse
    import ipaddress
    import socket
    parsed = urlparse(url)
    host = (parsed.hostname or "").lower()
    if parsed.scheme != "https" or not host:
        sys.exit(f"refusing non-HTTPS URL: {url}")
    for _, _, _, _, sockaddr in socket.getaddrinfo(host, parsed.port or 443, type=socket.SOCK_STREAM):
        ip = ipaddress.ip_address(sockaddr[0])
        if ip.is_private or ip.is_loopback or ip.is_link_local or ip.is_reserved:
            sys.exit(f"refusing SSRF to private IP: {ip}")
    return url


def wait_and_download(task, multi, out, timeout=1800):
    deadline = time.time() + timeout
    last = None
    while time.time() < deadline:
        r = requests.get(_assert_safe_https_url(f"{endpoint(multi)}/{task}"), headers=headers(), timeout=60)
        if r.status_code >= 300:
            sys.exit(f"status failed: {r.status_code} {r.text[:300]}")
        t = r.json()
        status, prog = t.get("status"), t.get("progress")
        if (status, prog) != last:
            print(f"  {status} {prog}%", flush=True)
            last = (status, prog)
        if status == "SUCCEEDED":
            url = (t.get("model_urls") or {}).get("glb")
            if not url:
                sys.exit(f"no GLB in result: {json.dumps(t)[:500]}")
            out = Path(out)
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(requests.get(_assert_safe_https_url(url), timeout=300).content)
            (out.with_suffix(".task.json")).write_text(json.dumps(
                {k: t.get(k) for k in ("id", "status", "model_urls", "texture_urls", "thumbnail_url")}, indent=2))
            print(f"wrote {out} ({out.stat().st_size} bytes)")
            return
        if status in ("FAILED", "CANCELED", "EXPIRED"):
            sys.exit(f"task {status}: {t.get('task_error')}")
        time.sleep(10)
    sys.exit(f"timed out; resume with: fetch {task}{' --multi' if multi else ''}")


def poll(url, done_key, timeout=1800):
    """Poll a Meshy task until SUCCEEDED; return its JSON."""
    safe_url = _assert_safe_https_url(url)
    deadline, last = time.time() + timeout, None
    while time.time() < deadline:
        r = requests.get(safe_url, headers=headers(), timeout=60)
        if r.status_code >= 300:
            sys.exit(f"status failed: {r.status_code} {r.text[:300]}")
        t = r.json()
        if (t.get("status"), t.get("progress")) != last:
            last = (t.get("status"), t.get("progress"))
            print(f"  {done_key}: {last[0]} {last[1]}%", flush=True)
        if t.get("status") == "SUCCEEDED":
            return t
        if t.get("status") in ("FAILED", "CANCELED", "EXPIRED"):
            sys.exit(f"{done_key} {t.get('status')}: {t.get('task_error')}")
        time.sleep(5)
    sys.exit(f"{done_key} timed out: {url}")


def glb_data_uri(path):
    return "data:application/octet-stream;base64," + base64.b64encode(Path(path).read_bytes()).decode()


def library(a):
    params = {"search": a.search} if a.search else {}
    if a.category:
        params["category"] = a.category
    r = requests.get(f"{API}/animations/library", headers=headers(), params=params, timeout=60)
    if r.status_code >= 300:
        sys.exit(f"library failed: {r.status_code} {r.text[:300]}")
    items = r.json()
    items = items.get("result", items) if isinstance(items, dict) else items
    for it in items:
        if it.get("rig_type", "biped") == "biped":
            print(f"{it['action_id']:5}  {it['name']:40} {it.get('category')}/{it.get('sub_category')}")


def animate(a):
    """Rig a T-pose GLB with Meshy (Mixamo skeleton) and apply library actions (one merged GLB)."""
    body = {"model_url": glb_data_uri(a.model), "height_meters": a.height,
            "skeleton_template": "mixamo", "animation_type": "biped"}
    r = requests.post(f"{API}/rigging", headers=headers(), json=body, timeout=300)
    if r.status_code >= 300:
        sys.exit(f"rigging failed: {r.status_code} {r.text[:500]}")
    rig_id = r.json()["result"]
    print(f"rig task {rig_id}", flush=True)
    rig = poll(f"{API}/rigging/{rig_id}", "rig")
    out = Path(a.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    rigged = (rig.get("result") or {}).get("rigged_character_glb_url")
    if rigged:
        out.with_name(out.stem + "_rigged.glb").write_bytes(
            requests.get(_assert_safe_https_url(rigged), timeout=300).content
        )
    body = {"rig_task_id": rig_id, "action_ids": a.actions}
    r = requests.post(f"{API}/animations", headers=headers(), json=body, timeout=120)
    if r.status_code >= 300:
        sys.exit(f"animations failed: {r.status_code} {r.text[:500]}")
    anim_id = r.json()["result"]
    print(f"animation task {anim_id}", flush=True)
    anim = poll(f"{API}/animations/{anim_id}", "animate")
    url = (anim.get("result") or {}).get("animation_glb_url")
    if not url:
        sys.exit(f"no animation GLB: {json.dumps(anim)[:500]}")
    out.write_bytes(requests.get(_assert_safe_https_url(url), timeout=300).content)
    out.with_suffix(".task.json").write_text(json.dumps({"rig_task": rig_id, "animation_task": anim_id,
                                                         "actions": a.actions}, indent=2))
    print(f"wrote {out} ({out.stat().st_size} bytes)")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("create")
    c.add_argument("images", nargs="+", help="1 image, or 2-4 views of the same subject")
    c.add_argument("--out", required=True)
    c.add_argument("--model", default="latest")
    c.add_argument("--polycount", type=int, default=30000)
    c.add_argument("--pose", choices=["t-pose", "a-pose"], default=None)
    c.add_argument("--texture-prompt", default=None)
    c.set_defaults(fn=create)
    f = sub.add_parser("fetch")
    f.add_argument("task")
    f.add_argument("--multi", action="store_true")
    f.add_argument("--out", required=True)
    f.set_defaults(fn=lambda a: wait_and_download(a.task, a.multi, a.out))
    lib = sub.add_parser("library", help="list biped animation library actions (free)")
    lib.add_argument("--search", default=None)
    lib.add_argument("--category", default=None)
    lib.set_defaults(fn=library)
    an = sub.add_parser("animate", help="rig a T-pose GLB and apply library actions")
    an.add_argument("model", help="T-pose GLB facing +Z")
    an.add_argument("--actions", type=int, nargs="+", required=True, help="1-10 library action ids")
    an.add_argument("--height", type=float, default=1.83)
    an.add_argument("--out", required=True)
    an.set_defaults(fn=animate)
    a = ap.parse_args()
    a.fn(a)


if __name__ == "__main__":
    main()
