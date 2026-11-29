(() => {
  "use strict";

  const DUO_SCENES = [
    {
      id: "s01",
      title: "SCENE 01 — Concrete Gallery Plinth + Wall Projection + Victor & Imanol",
      wideImg: "renders/s01_wide_duo.png",
      closeImg: "renders/s01_hero_closeup.png",
      blend: "labs/3d-model/full-scenes/scene_01_monolith_concrete_duo.blend",
      chips: ["DEV-01 Brushed Monolith", "UI-04 Outline OLED (Baked 2K)", "SCN-03 Concrete Wall Projection", "Victor + Imanol"],
      desc: "Minimal brutalist concrete gallery with raking warm skylight, cool rim separation, Victor & Imanol flanking the cast-concrete plinth, baked UI-04 glowing on DEV-01, and luminous DISTIL LABS // QWEN3.5-0.8B JSON projected directly on the wall."
    },
    {
      id: "s02",
      title: "SCENE 02 — Rama Safety-Orange Cyclorama + Floor Print + Victor & Imanol",
      wideImg: "renders/s02_wide_duo.png",
      closeImg: "renders/s02_hero_closeup.png",
      blend: "labs/3d-model/full-scenes/scene_02_bunker_orange_duo.blend",
      chips: ["DEV-04 Orange Bunker", "UI-02 TX-6 Dark OLED (Baked 2K)", "SCN-01 Rama Orange Sweep", "Victor + Imanol"],
      desc: "Seamless matte safety-orange cyclorama with overhead studio softbox, matte-charcoal gallery riser holding DEV-04 Orange Bunker with baked UI-02 TX-6 OLED, matte-black floor JSON typography, and Victor & Imanol framed cleanly behind."
    },
    {
      id: "s03",
      title: "SCENE 03 — Charcoal Blueprint Studio + Rim Lighting + Victor & Imanol",
      wideImg: "renders/s03_wide_duo.png",
      closeImg: "renders/s03_hero_closeup.png",
      blend: "labs/3d-model/full-scenes/scene_03_modular_charcoal_duo.blend",
      chips: ["DEV-05 Modular Solar Rig", "UI-02 TX-6 Dark OLED (Baked 2K)", "SCN-04 Charcoal Floor Blueprint", "Victor + Imanol"],
      desc: "Moody matte-charcoal architectural studio with dramatic top pool lighting over DEV-05 Modular Solar Field Rig, crisp cyan/amber rim lighting on Victor & Imanol, and luminous white/orange partner blueprint decals mapped flat onto the studio floor."
    }
  ];

  const SOLO_SCENES = [
    {
      id: "s04",
      title: "SCENE 04 — DEV-01 Monolith × UI-02 Paper LCD × Charcoal Blueprint",
      img: "renders/s04_monolith_blueprint.png",
      blend: "labs/3d-model/full-scenes/scene_04_monolith_charcoal_hero.blend",
      chips: ["DEV-01 Monolith", "UI-02 Paper LCD", "SCN-04 Blueprint"]
    },
    {
      id: "s05",
      title: "SCENE 05 — DEV-04 Bunker × UI-04 Outline OLED × Concrete Wall",
      img: "renders/s05_bunker_concrete.png",
      blend: "labs/3d-model/full-scenes/scene_05_bunker_concrete_hero.blend",
      chips: ["DEV-04 Bunker", "UI-04 Outline OLED", "SCN-03 Wall Projection"]
    },
    {
      id: "s06",
      title: "SCENE 06 — DEV-05 Modular × UI-04 Outline OLED × Rama Orange",
      img: "renders/s06_modular_orange.png",
      blend: "labs/3d-model/full-scenes/scene_06_modular_orange_hero.blend",
      chips: ["DEV-05 Modular", "UI-04 Outline OLED", "SCN-01 Orange Sweep"]
    }
  ];

  const BRANDS = [
    {
      id: "br02",
      title: "BR-02 — 01/K Blush & Black Industrial Sleeve",
      wordmark: "../studio/brand/br02-wordmark.svg",
      partners: "../studio/brand/br02-partners-card.svg",
      desc: "Your selected pitch-black + pale blush-pink (#F9D8D6) technical mono sleeve identity (`NF/01`). Pairs effortlessly with brushed steel, matte charcoal, and concrete.",
      paths: "labs/inspiration/studio/brand/br02-wordmark.svg · br02-icon.svg · br02-partners-card.svg"
    },
    {
      id: "br-tx",
      title: "BR-LIVE-TX — 1-Bit Pixel OLED Identity (Matches UI-02)",
      wordmark: "brand/br-live-tx-wordmark.svg",
      partners: "brand/br-live-tx-partners.svg",
      desc: "Directly derived from UI-02's TX-6 1-bit pixel tile language: inverted black `NF-01` metronome tile, paper-LCD `#ECECE7` header bar, and modular monochrome partner tiles.",
      paths: "labs/inspiration/full-scenes/brand/br-live-tx-wordmark.svg · br-live-tx-partners.svg"
    },
    {
      id: "br-out",
      title: "BR-LIVE-OUTLINE — 1.5px Monoline Rail Identity (Matches UI-04)",
      wordmark: "brand/br-live-outline-wordmark.svg",
      partners: "brand/br-live-outline-partners.svg",
      desc: "Directly derived from UI-04's pitch-black monoline vector language: `(01) [NF] < NULLFUNK >` locked between full-width hairline rails with dimmed ghost context lines.",
      paths: "labs/inspiration/full-scenes/brand/br-live-outline-wordmark.svg · br-live-outline-partners.svg"
    }
  ];

  const picks = new Set();

  function renderDuoScenes() {
    document.getElementById("duoList").innerHTML = DUO_SCENES.map(s => `
      <article class="duo-card" data-pick-card="scene:${s.title}">
        <div class="duo-media-grid">
          <div class="shot-box" data-zoom="${s.wideImg}" data-cap="${s.title} — Wide Duo Shot">
            <img src="${s.wideImg}" alt="${s.title} Wide" loading="lazy" />
            <span class="shot-tag">WIDE · VICTOR &amp; IMANOL</span>
          </div>
          <div class="shot-box" data-zoom="${s.closeImg}" data-cap="${s.title} — Hero Close-Up">
            <img src="${s.closeImg}" alt="${s.title} Close-Up" loading="lazy" />
            <span class="shot-tag">HERO CLOSE-UP · BAKED 2K UI</span>
          </div>
        </div>
        <div class="duo-meta">
          <div style="max-width:960px;">
            <h3 style="font-size:18px; font-weight:700;">${s.title}</h3>
            <p class="sub" style="margin-top:6px;">${s.desc}</p>
            <div class="chip-row">${s.chips.map(c => `<span class="chip">${c}</span>`).join("")}</div>
            <div class="path-line">BLEND FILE: ${s.blend}</div>
          </div>
          <button class="btn-ghost" data-pick="scene:${s.title}" type="button">PICK SCENE</button>
        </div>
      </article>
    `).join("");
  }

  function renderSoloScenes() {
    document.getElementById("soloGrid").innerHTML = SOLO_SCENES.map(s => `
      <article class="hero-card" data-pick-card="scene:${s.title}">
        <div class="shot-box" data-zoom="${s.img}" data-cap="${s.title}">
          <img src="${s.img}" alt="${s.title}" loading="lazy" />
          <span class="shot-tag">CYCLES METAL GPU</span>
        </div>
        <div class="hero-card-body">
          <h3 style="font-size:15px; font-weight:700;">${s.title}</h3>
          <div class="chip-row">${s.chips.map(c => `<span class="chip">${c}</span>`).join("")}</div>
          <div class="path-line">${s.blend}</div>
          <div style="margin-top:auto; padding-top:10px; display:flex; justify-content:flex-end;">
            <button class="btn-ghost" data-pick="scene:${s.title}" type="button">PICK SCENE</button>
          </div>
        </div>
      </article>
    `).join("");
  }

  function renderBrands() {
    document.getElementById("brandGrid").innerHTML = BRANDS.map(b => `
      <article class="brand-card" data-pick-card="brand:${b.title}">
        <div style="display:flex; justify-content:space-between; align-items:center; gap:10px;">
          <h3 style="font-size:16px; font-weight:700;">${b.title}</h3>
          <button class="btn-ghost" data-pick="brand:${b.title}" type="button">PICK BRAND</button>
        </div>
        <p class="sub" style="margin-top:0; font-size:13px;">${b.desc}</p>
        <div class="svg-frame" data-zoom="${b.wordmark}" data-cap="${b.title} — Wordmark"><img src="${b.wordmark}" alt="${b.title}" /></div>
        <div class="svg-frame" data-zoom="${b.partners}" data-cap="${b.title} — Partner Card"><img src="${b.partners}" alt="${b.title} Partners" /></div>
        <div class="path-line">${b.paths}</div>
      </article>
    `).join("");
  }

  /* ── Live 60fps UI-02 & UI-04 Preview ──────────────────── */
  const VIBES = [
    { genre: "berlin-techno", freq: 94.2, bpm: 132, cutoff: 4200, res: 0.38, wear: 0.24, rev: 0.32, dly: 0.38, energy: 0.82, muted: ["pad"] },
    { genre: "acid-house",    freq: 97.8, bpm: 126, cutoff: 3100, res: 0.78, wear: 0.22, rev: 0.28, dly: 0.44, energy: 0.88, muted: ["chords"] },
    { genre: "dub-techno",    freq: 101.8, bpm: 118, cutoff: 1620, res: 0.48, wear: 0.55, rev: 0.72, dly: 0.78, energy: 0.61, muted: ["lead", "arp"] },
    { genre: "lofi-hiphop",   freq: 88.6, bpm: 82,  cutoff: 1850, res: 0.22, wear: 0.68, rev: 0.56, dly: 0.25, energy: 0.44, muted: ["arp", "dub-stab"] },
    { genre: "ambient",       freq: 103.4, bpm: 66, cutoff: 2400, res: 0.15, wear: 0.42, rev: 0.84, dly: 0.52, energy: 0.26, muted: ["drums", "bass"] }
  ];
  const ROLES = ["drums", "bass", "chords", "pad", "arp", "lead", "dub-stab"];
  const GENRES = ["berlin-techno", "acid-house", "dub-techno", "lofi-hiphop", "ambient", "jazz", "synthwave"];

  let vibeIdx = 0;
  let tx6Dark = true;
  let samplingUntil = 0;

  function prep(id) {
    const cv = document.getElementById(id);
    if (!cv) return null;
    const r = cv.getBoundingClientRect();
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const w = Math.max(300, Math.floor(r.width)), h = Math.max(200, Math.floor(r.height));
    if (cv.width !== w * dpr || cv.height !== h * dpr) { cv.width = w * dpr; cv.height = h * dpr; }
    const ctx = cv.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    return { ctx, w, h };
  }

  function drawUi02(now) {
    const c = prep("canvasUi02"); if (!c) return;
    const { ctx, w, h } = c;
    const d = VIBES[vibeIdx], t = now * 0.001, sampling = now < samplingUntil;
    ctx.fillStyle = tx6Dark ? "#0a0b0a" : "#ecece7";
    ctx.fillRect(0, 0, w, h);

    const cols = 3, rows = 2, pad = 14, gap = 10;
    const tw = (w - pad * 2 - gap * 2) / 3, th = (h - pad * 2 - gap) / 2;

    function tile(col, row, inv) {
      const x = Math.round(pad + col * (tw + gap)), y = Math.round(pad + row * (th + gap));
      const dk = tx6Dark ? !inv : inv;
      ctx.fillStyle = dk ? "#0d0e0d" : "#e1e1db";
      ctx.beginPath(); ctx.roundRect(x, y, Math.round(tw), Math.round(th), 7); ctx.fill();
      if (tx6Dark) { ctx.strokeStyle = "rgba(242,242,236,0.16)"; ctx.stroke(); }
      return { x, y, w: Math.round(tw), h: Math.round(th), fg: dk ? "#f2f2ec" : "#0d0e0d", bg: dk ? "#0d0e0d" : "#e1e1db" };
    }

    const t1 = tile(0, 0, true);
    ctx.fillStyle = t1.fg; ctx.font = "800 12px 'JetBrains Mono', monospace";
    ctx.fillText("NF-01", t1.x + 10, t1.y + 20);
    ctx.fillText(sampling ? "SLM●" : d.freq.toFixed(1), t1.x + t1.w - 42, t1.y + 20);
    const mx = t1.x + t1.w / 2, my = t1.y + t1.h * 0.62;
    ctx.beginPath(); ctx.moveTo(mx, my - 30); ctx.lineTo(mx - 16, my + 12); ctx.lineTo(mx + 16, my + 12); ctx.closePath(); ctx.fill();
    const sw = Math.sin(t * (d.bpm / 60) * Math.PI) * 0.55;
    ctx.strokeStyle = t1.bg; ctx.lineWidth = 3;
    ctx.beginPath(); ctx.moveTo(mx, my + 8); ctx.lineTo(mx + Math.sin(sw) * 30, my + 8 - Math.cos(sw) * 30); ctx.stroke();
    ctx.fillStyle = t1.fg; ctx.textAlign = "center"; ctx.fillText(`${d.bpm} BPM`, mx, t1.y + t1.h - 10); ctx.textAlign = "left";

    const t2 = tile(1, 0, false);
    ctx.fillStyle = t2.fg; ctx.fillRect(t2.x + 10, t2.y + 9, t2.w - 20, 14);
    ctx.fillStyle = t2.bg; ctx.font = "700 9.5px 'JetBrains Mono', monospace"; ctx.fillText("TPE // WEAR", t2.x + 15, t2.y + 19);
    const ry = t2.y + t2.h * 0.54, ra = t * 3 + Math.sin(t * 7) * d.wear * 0.35;
    [t2.x + t2.w * 0.33, t2.x + t2.w * 0.67].forEach(rx => {
      ctx.strokeStyle = t2.fg; ctx.lineWidth = 2.2;
      ctx.beginPath(); ctx.arc(rx, ry, 16, 0, Math.PI * 2); ctx.stroke();
      ctx.fillStyle = t2.fg; ctx.beginPath(); ctx.arc(rx, ry, 4, 0, Math.PI * 2); ctx.fill();
      for (let s = 0; s < 3; s++) { const a = ra + s * 2.094; ctx.beginPath(); ctx.moveTo(rx + Math.cos(a) * 5, ry + Math.sin(a) * 5); ctx.lineTo(rx + Math.cos(a) * 13, ry + Math.sin(a) * 13); ctx.stroke(); }
    });
    ctx.fillStyle = t2.fg; ctx.textAlign = "center"; ctx.fillText(`WEAR ${Math.round(d.wear * 100)}%`, t2.x + t2.w / 2, t2.y + t2.h - 10); ctx.textAlign = "left";

    const t3 = tile(2, 0, false);
    ctx.fillStyle = t3.fg; ctx.fillRect(t3.x + 10, t3.y + 9, t3.w - 20, 14);
    ctx.fillStyle = t3.bg; ctx.fillText("FLT // ZDF", t3.x + 15, t3.y + 19);
    const d1x = t3.x + t3.w * 0.3, d2x = t3.x + t3.w * 0.7, dy = t3.y + t3.h * 0.56;
    ctx.fillStyle = t3.fg; ctx.beginPath(); ctx.arc(d1x, dy, 15, 0, Math.PI * 2); ctx.fill();
    ctx.strokeStyle = t3.fg; ctx.lineWidth = 2.2; ctx.beginPath(); ctx.arc(d2x, dy, 15, 0, Math.PI * 2); ctx.stroke();
    ctx.textAlign = "center"; ctx.fillText(`${d.cutoff}Hz · Q${Math.round(d.res * 99)}`, t3.x + t3.w / 2, t3.y + t3.h - 10); ctx.textAlign = "left";

    const t4 = tile(0, 1, false);
    ctx.fillStyle = t4.fg; ctx.fillRect(t4.x + 10, t4.y + 9, t4.w - 20, 14);
    ctx.fillStyle = t4.bg; ctx.fillText("REV // DRONE", t4.x + 15, t4.y + 19);
    const hx = t4.x + 12, hy = t4.y + 32, hw = t4.w - 24, hh = t4.h - 56;
    ctx.fillStyle = t4.fg; ctx.fillRect(hx, hy, hw, hh);
    ctx.strokeStyle = t4.bg; ctx.lineWidth = 1.2;
    for (let i = 1; i <= 4; i++) { const yl = hy + Math.pow(i / 4, 1.5) * hh; ctx.beginPath(); ctx.moveTo(hx, yl); ctx.lineTo(hx + hw, yl); ctx.stroke(); }
    for (let i = -3; i <= 3; i++) { ctx.beginPath(); ctx.moveTo(hx + hw / 2 + i * 7, hy); ctx.lineTo(hx + hw / 2 + i * 28, hy + hh); ctx.stroke(); }
    ctx.fillStyle = t4.fg; ctx.textAlign = "center"; ctx.fillText(`MIX ${Math.round(d.rev * 100)}%`, t4.x + t4.w / 2, t4.y + t4.h - 9); ctx.textAlign = "left";

    const t5 = tile(1, 1, false);
    ctx.fillStyle = t5.fg; ctx.fillRect(t5.x + 10, t5.y + 9, t5.w - 20, 14);
    ctx.fillStyle = t5.bg; ctx.fillText("DLY // CHO", t5.x + 15, t5.y + 19);
    ctx.strokeStyle = t5.fg; ctx.lineWidth = 2; ctx.beginPath();
    for (let i = 0; i <= t5.w - 24; i += 2) { const sy = t5.y + t5.h * 0.54 + Math.sin(i * 0.22 + t * 5) * (9 + d.dly * 15); i === 0 ? ctx.moveTo(t5.x + 12 + i, sy) : ctx.lineTo(t5.x + 12 + i, sy); }
    ctx.stroke();
    ctx.fillStyle = t5.fg; ctx.textAlign = "center"; ctx.fillText(d.genre.toUpperCase(), t5.x + t5.w / 2, t5.y + t5.h - 9); ctx.textAlign = "left";

    const t6 = tile(2, 1, false);
    ctx.fillStyle = t6.fg; ctx.fillText("STEMS // MUTE", t6.x + 12, t6.y + 20);
    const colS = (t6.w - 24) / ROLES.length;
    ROLES.forEach((role, idx) => {
      const m = d.muted.includes(role), bx = Math.round(t6.x + 12 + idx * colS + 2);
      const lvl = m ? 1 : Math.max(2, Math.round((0.4 + 0.55 * Math.abs(Math.sin(t * 4.5 + idx))) * 7 * d.energy));
      for (let s = 0; s < 7; s++) { ctx.fillStyle = s < lvl ? t6.fg : "rgba(128,128,128,0.18)"; ctx.fillRect(bx, t6.y + t6.h - 34 - s * 7, Math.max(4, colS - 6), 4); }
      if (m) { ctx.fillStyle = t6.fg; ctx.fillRect(bx - 1, t6.y + t6.h - 24, Math.max(8, colS - 4), 13); ctx.fillStyle = t6.bg; } else ctx.fillStyle = t6.fg;
      ctx.fillText(String(idx + 1), bx + 1, t6.y + t6.h - 14);
    });
  }

  function drawUi04(now) {
    const c = prep("canvasUi04"); if (!c) return;
    const { ctx, w, h } = c;
    const d = VIBES[vibeIdx], t = now * 0.001, sampling = now < samplingUntil;
    ctx.fillStyle = "#000000"; ctx.fillRect(0, 0, w, h);

    const cy = h / 2, rowH = 54, activeIdx = Math.max(0, GENRES.indexOf(d.genre));
    const scrollOff = sampling ? Math.sin(t * 14) * 1.4 : 0;
    ctx.strokeStyle = "rgba(255,255,255,0.28)"; ctx.lineWidth = 1;
    ctx.beginPath(); ctx.moveTo(0, cy - rowH / 2); ctx.lineTo(w, cy - rowH / 2); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(0, cy + rowH / 2); ctx.lineTo(w, cy + rowH / 2); ctx.stroke();

    for (let off = -2; off <= 2; off++) {
      const ry = cy + (off + scrollOff * 0.25) * rowH;
      const gIdx = ((activeIdx + off) % GENRES.length + GENRES.length) % GENRES.length;
      const isC = off === 0, a = isC ? 1 : (Math.abs(off) === 1 ? 0.34 : 0.14);
      const col = `rgba(255,255,255,${a})`, lw = isC ? 1.8 : 1.1;
      ctx.beginPath(); ctx.arc(42, ry, 16, 0, Math.PI * 2); ctx.strokeStyle = col; ctx.lineWidth = lw; ctx.stroke();
      ctx.fillStyle = col; ctx.font = "500 14px 'Inter', sans-serif"; ctx.textAlign = "center"; ctx.textBaseline = "middle";
      ctx.fillText(String(gIdx + 1), 42, ry + 1);
      ctx.strokeRect(68, ry - 16, 44, 32);
      ctx.fillText(isC ? String(d.bpm) : String(90 + gIdx * 7), 90, ry + 1);
      const x = 122, y = ry - 16, tw = 176, th = 32, cut = 7;
      ctx.beginPath();
      ctx.moveTo(x + cut, y); ctx.lineTo(x + tw - cut, y); ctx.lineTo(x + tw, y + cut); ctx.lineTo(x + tw, y + th - cut);
      ctx.lineTo(x + tw - cut, y + th); ctx.lineTo(x + cut, y + th); ctx.lineTo(x, y + th - cut); ctx.lineTo(x, y + cut); ctx.closePath();
      ctx.stroke();
      ctx.textAlign = "left"; ctx.fillText(GENRES[gIdx], 136, ry + 1);
    }

    const iconCx = w - 122;
    const drawIcon = (type, x, y, stroke, lw) => {
      ctx.save(); ctx.translate(x, y); ctx.strokeStyle = stroke; ctx.lineWidth = lw; ctx.beginPath();
      if (type === 0) { ctx.moveTo(-11, 0); ctx.quadraticCurveTo(-5, -11, 0, 0); ctx.quadraticCurveTo(5, 11, 11, 0); }
      else if (type === 1) { ctx.moveTo(-11, 7); ctx.lineTo(0, -7); ctx.lineTo(11, 7); }
      else if (type === 2) { ctx.rect(-11, -7, 22, 14); ctx.moveTo(-2, 0); ctx.arc(-5, 0, 3, 0, Math.PI * 2); ctx.moveTo(8, 0); ctx.arc(5, 0, 3, 0, Math.PI * 2); }
      else if (type === 3) { ctx.arc(0, 0, 9, 0, Math.PI * 2); ctx.moveTo(4, 0); ctx.arc(0, 0, 4, 0, Math.PI * 2); }
      else { ctx.moveTo(0, 9); ctx.lineTo(0, -9); ctx.moveTo(-7, -3); ctx.arc(0, -3, 7, Math.PI, 0); }
      ctx.stroke(); ctx.restore();
    };
    for (let v = -2; v <= 2; v++) if (v !== 0) drawIcon((v + 4) % 5, iconCx, cy + v * rowH, `rgba(255,255,255,${Math.abs(v) === 1 ? 0.34 : 0.14})`, 1.1);
    const activeIcon = sampling ? Math.floor(t * 8) % 5 : 2;
    for (let hi = -2; hi <= 2; hi++) drawIcon((activeIcon + hi + 5) % 5, iconCx + hi * 38, cy, hi === 0 ? "#fff" : "rgba(255,255,255,0.34)", hi === 0 ? 1.8 : 1.1);
    ctx.textBaseline = "alphabetic";
  }

  function updatePicksBtn() {
    document.getElementById("copyPicksBtn").textContent = `COPY PICKS (${picks.size})`;
  }

  document.getElementById("triggerVibeBtn").addEventListener("click", () => {
    vibeIdx = (vibeIdx + 1) % VIBES.length;
    samplingUntil = performance.now() + 900;
    const d = VIBES[vibeIdx];
    const txt = `${d.freq.toFixed(1)} MHz · ${d.genre} · ${d.bpm} BPM · ${d.cutoff} Hz`;
    document.getElementById("uiMeta02").textContent = txt;
    document.getElementById("uiMeta04").textContent = txt;
  });

  document.getElementById("toggleTx6Btn").addEventListener("click", e => {
    tx6Dark = !tx6Dark;
    e.target.textContent = tx6Dark ? "UI-02: DARK OLED" : "UI-02: PAPER LCD";
  });

  document.getElementById("copyPicksBtn").addEventListener("click", e => {
    const out = ["# NULLFUNK NF-01 — FINAL SCENE & BRAND PICKS", ...Array.from(picks).map(p => `- ${p}`)].join("\n");
    navigator.clipboard?.writeText(out).catch(() => {});
    e.target.textContent = "COPIED PICKS ✓";
    setTimeout(updatePicksBtn, 1200);
  });

  document.addEventListener("click", e => {
    const pk = e.target.closest("[data-pick]");
    if (pk) {
      const val = pk.dataset.pick;
      if (picks.has(val)) { picks.delete(val); pk.classList.remove("active"); pk.textContent = pk.textContent.replace("✓ ", ""); }
      else { picks.add(val); pk.classList.add("active"); if (!pk.textContent.startsWith("✓")) pk.textContent = "✓ " + pk.textContent; }
      const card = document.querySelector(`[data-pick-card="${CSS.escape(val)}"]`);
      if (card) card.classList.toggle("picked", picks.has(val));
      updatePicksBtn();
      return;
    }
    const zm = e.target.closest("[data-zoom]");
    if (zm) {
      document.getElementById("lightboxImg").src = zm.dataset.zoom;
      document.getElementById("lightboxCap").textContent = zm.dataset.cap || "";
      document.getElementById("lightboxModal").classList.add("open");
    }
  });

  document.getElementById("closeLightboxBtn").addEventListener("click", () => document.getElementById("lightboxModal").classList.remove("open"));
  document.getElementById("lightboxModal").addEventListener("click", e => { if (e.target.id === "lightboxModal") e.target.classList.remove("open"); });
  document.addEventListener("keydown", e => { if (e.key === "Escape") document.getElementById("lightboxModal").classList.remove("open"); });

  renderDuoScenes();
  renderSoloScenes();
  renderBrands();

  function tick(now) {
    drawUi02(now);
    drawUi04(now);
    requestAnimationFrame(tick);
  }
  requestAnimationFrame(tick);
})();
