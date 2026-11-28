# Security & Aikido Audit Log

> **Side Challenge:** Aikido — *Most Secure Build* (€1,000)

This project follows secure-by-default engineering practices and is continuously audited with **Aikido Security** before submission.

---

## Security Controls Built In

1. **Zero Hardcoded Secrets:** All API keys (`GEMINI_API_KEY`, `TAVILY_API_KEY`, `F13_API_KEY`) are loaded strictly from environment variables. `.env` is gitignored; `.env.example` holds placeholders only.
2. **Strict Untrusted-Input Validation:** All LLM outputs (both offline SLM and online Gemini) are parsed with `serde` and bounded via `MusicPattern::validate()` (`bpm` in `40..=240`, `bars` in `1..=16`, `pitch` in `0..=127`, `velocity` in `1..=127`, bounded note count to prevent memory exhaustion / DoS).
3. **Memory Safety:** Core audio synthesis and MIDI serialization are written in safe Rust (`#![forbid(unsafe_code)]`).
4. **Outbound Network Hygiene:**
   - Offline mode only connects to loopback (`127.0.0.1` / `localhost`).
   - Online integrations (Tavily, Gemini, F13) enforce HTTPS endpoints and explicit request timeouts.
5. **Path Safety:** Output paths are sanitized to avoid accidental directory traversal when invoked from user prompts.

---

## Aikido Scan Log

| Scan # | Timestamp (CET) | Scope | Critical / High | Medium / Low | Actions Taken |
|---|---|---|---|---|---|
| 1 | _Sat/Sun TBD_ | Repo SAST + Cargo.lock + Secrets | _TBD_ | _TBD_ | _Initial baseline scan_ |
| 2 | _Sun 12:00 TBD_ | Full repo post-fixes | _0_ | _0_ | _Verified clean before 14:00 submission_ |

---

## Remediation Notes

_(Record each Aikido finding and the exact commit/fix applied here so the jury can verify the audit trail.)_
