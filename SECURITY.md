# Security & Aikido Audit Log

> **Side Challenge:** Aikido — *Most Secure Build*

This project follows secure-by-default engineering practices and is continuously audited with **Aikido Security** before submission.

---

## Security Controls Built In

1. **Zero Hardcoded Secrets:** All API keys (`GEMINI_API_KEY`, `TAVILY_API_KEY`) are loaded strictly from environment variables. `.env` is gitignored; `.env.example` holds placeholders only.
2. **Strict Untrusted-Input Validation:** All LLM outputs (both offline SLM and online Gemini) are parsed with `serde` and strictly bounded via `DjDirective::validate()` and `MusicPattern::validate()` (`bpm`, `energy`, `filter_cutoff`, `filter_resonance <= 0.85`, `transition_bars`, `bars`, `pitch`, `velocity`, bounded note count) before reaching any DSP filter or sequencer.
3. **Memory Safety:** Core audio synthesis, DSP, and MIDI serialization are written in pure safe Rust (`#![forbid(unsafe_code)]`).
4. **Outbound Network Hygiene:**
   - Offline mode only connects to loopback (`127.0.0.1` / `localhost`) via explicit `http.client.HTTPConnection("127.0.0.1", ...)` or same-origin browser fetches.
   - Online scripts enforce HTTPS to explicit allowlisted hosts with explicit timeouts and zero `urllib.request.urlopen` dynamic URL calls.
5. **Path & Asset Safety:**
   - MCP file writes (`generate_cover_art`, `export_session`) enforce strict flat ASCII filename stems (`[A-Za-z0-9_-]{1,64}`) inside the canonicalized `./output/` directory with allowlisted extensions and zero nested directory creation.
   - Vite dev/preview middleware serves ONNX/WASM/GGUF assets exclusively via a startup-enumerated static allowlist `Map` (never passing `req.url` to `path.resolve` or `fs.createReadStream`).

---

## Aikido Scan Log

| Scan # | Timestamp (CET) | Scope | Critical / High | Medium / Low | Actions Taken |
|---|---|---|---|---|---|
| 1 | Sun 08:00 | Repo SAST + Cargo.lock + npm + Secrets | 11 issues | — | Remediated path traversal, CVEs, XSS, SSRF, SSL, and CI action pinning (`70f5125`) |
| 2 | Sun 13:10 | Full repo Aikido refined scan (5 grouped issues) | 0 Crit / 2 High | 3 Med / 0 Low | Remediated all 4 actionable code findings; verified Android 12+ `MAIN`/`LAUNCHER` requirement |
| 3 | Sun 13:57 | **Final scan** of `nullfunk` (`main`), 54 issues solved today | 0 Crit / 1 High | 2 Med / 1 Low | Final state for submission, see [screenshot](assets/screenshots/aikido-final-scan.png) and remaining issues below |

---

## Final Aikido Scan (Scan #3, submission)

Repository **`nullfunk`** · branch **`main`** · scanned Sun 29 Nov 2026, 13:57 CET · **54 issues solved today**.

![Aikido final scan results for the nullfunk repository](assets/screenshots/aikido-final-scan.png)

Remaining vulnerabilities, as reported by Aikido (the repo badge shows 3 issues; the list shows 4 grouped rows):

| Severity | Issue | Location (as reported) |
|---|---|---|
| High | Using document write methods can lead to XSS attacks | `nullfunk-kinetic-logo.html` and `index.html` |
| Medium | Potential user input in HTTP request may allow SSRF | `chatterbox_server.py`, `meshy3d.py` and 1 other |
| Medium | Android components with exported attribute active | `AndroidManifest.xml` (×2) |
| Low | HTTP request might enable SSRF | `nullfunk_wasm.js` |

Aikido also flags missing Gradle lockfiles for the Android build.

---

## Remediation Notes (Scan #2 — 5 Grouped Issues)

1. **[RUST · High] Path traversal attack possible (`crates/audio-engine/src/mcp/mod.rs`, `labs/audio-engine/src/mcp/mod.rs`)**
   - Replaced path-component joining with `sanitize_out_stem()` (strict `[A-Za-z0-9_-]{1,64}` flat filename allowlist) and `write_output_file()`, allowlisted image extensions in `generate_cover_art`, and removed dynamic `fs::create_dir_all(user_parent)` calls.
2. **[TS · High] Potential file inclusion attack via reading file (`apps/web/vite.config.ts`)**
   - Replaced `path.resolve(dir, reqUrl)` in `attachBrowserWasmAssetsMiddleware` with `collectAllowedAssets()`, a startup-enumerated `Map<string, StaticAssetEntry>` (skipping symlinks) so request URLs are only ever used as `Map.get()` lookup keys.
3. **[PY · Medium] Potential user input in HTTP request may allow SSRF (`tools/chatterbox_server.py`, `tools/benchmark_v2_models.py`, `tools/build_demo_audio.py`, `distil/generate_teacher_samples.py`, `labs/f13-espresso/espresso.py`)**
   - Removed arbitrary remote URL downloads from `tools/chatterbox_server.py` (offline local `clip:<name>` only).
   - Replaced all `urllib.request.urlopen()` calls across the remaining 4 scripts with `http.client.HTTPConnection("127.0.0.1", ...)` (for local loopback tools) or `http.client.HTTPSConnection(<allowlisted_host>, ...)` (for Gemini/Espresso APIs).
4. **[TS · Medium] HTTP request might enable SSRF (`apps/web/src/scene/ViewTransform.ts`, `labs/3d-viewer/src/components/ViewTransform.ts`, `packages/wasm-pkg/nullfunk_wasm.js`)**
   - Removed caller-supplied URL parameters from `loadViewTransform()` so it fetches only the hardcoded bundled LUT paths (`scene/view_transform_lut.{bin,json}`).
   - Hardened `packages/wasm-pkg/nullfunk_wasm.js` to reject arbitrary external string/URL inputs in `__wbg_init()` (fetching only the bundled `nullfunk_wasm_bg.wasm` or accepting a pre-fetched `Response` / `ArrayBuffer` / `WebAssembly.Module`), and updated `apps/web/src/audio/wasmAudioEngine.ts` to pass a pre-fetched `Response`.
5. **[Android · Medium] Android components with exported attribute active (`apps/android/app/src/main/AndroidManifest.xml`, `labs/android-app/app/src/main/AndroidManifest.xml`)**
   - **Expected platform requirement (safe to mark Ignored in Aikido):** `MainActivity` is the sole activity and declares `android.intent.action.MAIN` + `android.intent.category.LAUNCHER`. Android 12+ (`targetSdk >= 31`) requires `android:exported="true"` on the launcher activity for installation and home-screen launch, and `MainActivity` does not process untrusted external Intent extras.
