"""Tiny client for the F13 Espresso API (words -> one SVG)."""
import base64, http.client, json, os, sys, time

_ALLOWED_HOST = "ls-espresso-openai-yezmxbhcwq-ew.a.run.app"


def draw(request, labels=False, language="en", photo=False, retries=4):
    body = {"model": "espresso", "messages": [{"role": "user", "content": request}],
            "labels": labels, "language": language, "photo": photo}
    payload = json.dumps(body).encode()
    headers = {
        "Authorization": "Bearer " + (os.environ.get("F13_API_KEY") or os.environ["ESPRESSO_API_KEY"]),
        "Content-Type": "application/json",
    }
    for attempt in range(retries):
        conn = http.client.HTTPSConnection(_ALLOWED_HOST, timeout=300)
        try:
            conn.request("POST", "/v1/chat/completions", body=payload, headers=headers)
            r = conn.getresponse()
            raw = r.read()
            if r.status in (429, 502, 504) and attempt < retries - 1:
                time.sleep(float(r.getheader("Retry-After") or 2) + attempt)
                continue
            if r.status >= 400:
                raise RuntimeError(f"{r.status}: {raw.decode(errors='replace')[:300]}")
            data = json.loads(raw.decode())
            out = {"svg": data["choices"][0]["message"]["content"]}
            gi = data.get("generated_image")
            if gi:
                out["png"] = base64.b64decode(gi["image"]["b64_json"])
            return out
        finally:
            conn.close()


if __name__ == "__main__":
    print(draw(" ".join(sys.argv[1:]))["svg"])
