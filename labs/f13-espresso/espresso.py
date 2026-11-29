"""Tiny client for the F13 Espresso API (words -> one SVG)."""
import base64, json, os, sys, time, urllib.parse, urllib.request, urllib.error

BASE = "https://ls-espresso-openai-yezmxbhcwq-ew.a.run.app/v1"
_ALLOWED_HOST = "ls-espresso-openai-yezmxbhcwq-ew.a.run.app"


def draw(request, labels=False, language="en", photo=False, retries=4):
    endpoint = BASE + "/chat/completions"
    parsed = urllib.parse.urlparse(endpoint)
    if parsed.scheme != "https" or parsed.hostname != _ALLOWED_HOST:
        raise ValueError(f"Refusing untrusted Espresso endpoint: {endpoint!r}")
    body = {"model": "espresso", "messages": [{"role": "user", "content": request}],
            "labels": labels, "language": language, "photo": photo}
    for attempt in range(retries):
        req = urllib.request.Request(
            endpoint, data=json.dumps(body).encode(),
            headers={"Authorization": "Bearer " + (os.environ.get("F13_API_KEY") or os.environ["ESPRESSO_API_KEY"]),
                     "Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(req, timeout=300) as r:
                data = json.load(r)
            out = {"svg": data["choices"][0]["message"]["content"]}
            gi = data.get("generated_image")
            if gi:
                out["png"] = base64.b64decode(gi["image"]["b64_json"])
            return out
        except urllib.error.HTTPError as e:
            if e.code in (429, 502, 504) and attempt < retries - 1:
                time.sleep(float(e.headers.get("Retry-After", 2)) + attempt)
                continue
            raise RuntimeError(f"{e.code}: {e.read().decode()[:300]}")


if __name__ == "__main__":
    print(draw(" ".join(sys.argv[1:]))["svg"])
