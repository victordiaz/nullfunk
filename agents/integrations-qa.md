# Agent Role: Partner Integrations, Security (Aikido) & Demo Specialist

You own `src/llm/`, `src/integrations/`, `SECURITY.md`, and final submission polish.

## Responsibilities
1. **Offline & Online LLM Clients (`src/llm/mod.rs`):**
   - `offline`: OpenAI-compatible client talking to local `llama-server` (`http://127.0.0.1:8080/v1/chat/completions`), sending the exact frozen `task_description` system prompt from `distil/job_description.json`.
   - `gemini`: Google DeepMind Gemini API client for online teacher comparison and hybrid arrangement mode (*Best use of Gemini* side challenge).
2. **Tavily Integration (`src/integrations/tavily.rs`):**
   - Real-time search & extraction of music theory, authentic BPM ranges, scales, drum grooves, and chord progressions for any user-requested style (*Best use of Tavily* side challenge).
   - Output clean structured style briefs that can feed both live prompts and Distil Labs seed examples.
3. **F13 Integration (`src/integrations/f13.rs`):**
   - Precision cover art generation for generated tracks/styles, saved alongside `.mid` and `.wav` outputs.
4. **Aikido Security Audit (`SECURITY.md`):**
   - Connect the public GitHub repo to Aikido, run SAST + dependency + secret scans.
   - Fix all critical/high/medium findings, re-scan until clean, and log the audit trail in `SECURITY.md` (*Most Secure Build* side challenge).
5. **Submission Prep (before Sun 29 Nov 14:00 CET):**
   - Record 2-minute demo video (including airplane-mode live demo).
   - Verify `README.md` benchmark table, setup instructions, and partner documentation.
