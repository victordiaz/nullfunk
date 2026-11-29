(() => {
  "use strict";

  const DEVICE_META = {
    dev01: {
      code: "DEV-01",
      name: "Brushed Monolith",
      blenderImg: "renders/blender-dev01.png",
      conceptImg: "../variations/device-01-brushed-monolith.jpg",
      blend: "labs/3d-model/variations/dev01_brushed_monolith.blend",
      glb: "labs/3d-model/variations/dev01_brushed_monolith.glb",
      desc: "CNC brushed 304 steel angled desktop slab · 6 beveled color keycaps + LED pips · 2 knurled encoders (black + chrome) · named `Screen` mesh ready for @nullfunk/screen."
    },
    dev04: {
      code: "DEV-04",
      name: "Orange Bunker Field Box",
      blenderImg: "renders/blender-dev04.png",
      conceptImg: "../variations/device-04-orange-bunker.jpg",
      blend: "labs/3d-model/variations/dev04_orange_bunker.blend",
      glb: "labs/3d-model/variations/dev04_orange_bunker.glb",
      desc: "Bent safety-orange powder-coat shell · recessed charcoal faceplate · folded steel carry handle · 4×4 silicone pad matrix + amber LEDs · 4 color-coded rotary pots."
    },
    dev05: {
      code: "DEV-05",
      name: "Modular Solar Field Rig",
      blenderImg: "renders/blender-dev05.png",
      conceptImg: "../variations/device-05-modular-field-rig.jpg",
      blend: "labs/3d-model/variations/dev05_modular_field_rig.blend",
      glb: "labs/3d-model/variations/dev05_modular_field_rig.glb",
      desc: "Two-piece magnetic rig · 5 miniature color-coded faders + 4 chrome encoders · brushed speaker monolith with photovoltaic solar top strip · coiled orange patch cable."
    }
  };

  const SCENE_META = {
    scn01: { code: "SCN-01", name: "Rama Orange Iso + Floor Callouts" },
    scn03: { code: "SCN-03", name: "Concrete Plinth + Wall Light Projection" },
    scn04: { code: "SCN-04", name: "Charcoal Floor Grid + Blueprint Plane" }
  };

  const UI_META = {
    ui02: { code: "UI-02", name: "TX-6 1-Bit Pixel OLED Micro-Tiles" },
    ui04: { code: "UI-04", name: "Outline Cross-Axis Vector Selector" },
    ui05: { code: "UI-05", name: "Chartreuse Glyph Matrix // Neural Field" }
  };

  const BRAND_META = {
    br02: {
      code: "BR-02",
      name: "01/K Blush & Black Industrial Sleeve",
      wordmark: "brand/br02-wordmark.svg",
      icon: "brand/br02-icon.svg",
      partners: "brand/br02-partners-card.svg",
      swatches: ["#111112", "#F9D8D6", "#FFFFFF"],
      desc: "Stark pitch-black + pale blush-pink (#F9D8D6) technical mono display type (`NF/01`), bold circular dots, and hairline dividers inspired by Japanese battery & cassette sleeves."
    },
    br03: {
      code: "BR-03",
      name: "Architectural Monoline + Editorial Serif",
      wordmark: "brand/br03-wordmark.svg",
      icon: "brand/br03-icon.svg",
      partners: "brand/br03-partners-card.svg",
      swatches: ["#C8E2F8", "#121213", "#F2EFE9"],
      desc: "Calm museum diptych pairing pale sky-blue (#C8E2F8) and matte charcoal (#121213) with precision monoline geometric signal diagrams and classical editorial serif typography."
    }
  };

  const PRESETS = {
    "spicy berlin": {
      station_name: "BUNKER 04 // BERLIN DUST",
      dj_log: "Dust storm clearing over Sector 4. Locking 132 BPM hypnotic techno, opening filter sweep.",
      genre: "berlin-techno", frequency_mhz: 94.2, bpm: 132, key: "F minor",
      energy: 0.82, mutation_rate: 0.45, filter_mode: "low_pass", filter_cutoff: 4200,
      filter_resonance: 0.38, radio_static: 0.12, tape_wear: 0.24, delay_mix: 0.38,
      reverb_mix: 0.32, transition_bars: 4, muted_roles: ["pad"]
    },
    "velvet rust": {
      station_name: "SECTOR 09 // VELVET RUST",
      dj_log: "Amber haze across the rail yards. Dropping into warm dusty lofi chords and worn tape hiss.",
      genre: "lofi-hiphop", frequency_mhz: 88.6, bpm: 82, key: "D minor",
      energy: 0.44, mutation_rate: 0.28, filter_mode: "low_pass", filter_cutoff: 1850,
      filter_resonance: 0.22, radio_static: 0.34, tape_wear: 0.68, delay_mix: 0.25,
      reverb_mix: 0.56, transition_bars: 4, muted_roles: ["arp", "dub-stab"]
    },
    "foggy pine": {
      station_name: "TOWER 12 // NORTHERN DRIFT",
      dj_log: "Ionosphere quiet. Letting slow glacial pads and distant harmonic bells breathe through the fog.",
      genre: "ambient", frequency_mhz: 103.4, bpm: 66, key: "C major",
      energy: 0.26, mutation_rate: 0.18, filter_mode: "low_pass", filter_cutoff: 2400,
      filter_resonance: 0.15, radio_static: 0.19, tape_wear: 0.42, delay_mix: 0.52,
      reverb_mix: 0.84, transition_bars: 8, muted_roles: ["drums", "bass", "dub-stab"]
    },
    "acid rain": {
      station_name: "SUB-LEVEL 07 // 303 RAIN",
      dj_log: "Copper rain on concrete skylights. Pushing resonant 303 ladder filter and crisp 909 hats.",
      genre: "acid-house", frequency_mhz: 97.8, bpm: 126, key: "A minor",
      energy: 0.88, mutation_rate: 0.64, filter_mode: "band_pass", filter_cutoff: 3100,
      filter_resonance: 0.78, radio_static: 0.16, tape_wear: 0.22, delay_mix: 0.44,
      reverb_mix: 0.28, transition_bars: 2, muted_roles: ["chords"]
    },
    "midnight dub": {
      station_name: "RELAY 02 // ECHO CHAMBERS",
      dj_log: "Midnight static on the shortwave. Feeding dub chords deep into the RE-201 tape feedback loop.",
      genre: "dub-techno", frequency_mhz: 101.8, bpm: 118, key: "G minor",
      energy: 0.61, mutation_rate: 0.36, filter_mode: "low_pass", filter_cutoff: 1620,
      filter_resonance: 0.48, radio_static: 0.28, tape_wear: 0.55, delay_mix: 0.78,
      reverb_mix: 0.72, transition_bars: 4, muted_roles: ["lead", "arp"]
    },
    "solar jazz": {
      station_name: "ROOFTOP 05 // SOLAR CHARGE",
      dj_log: "Batteries at 92 percent under pale sun. Walking upright bass and warm Rhodes voicings.",
      genre: "jazz", frequency_mhz: 91.5, bpm: 108, key: "Eb major",
      energy: 0.54, mutation_rate: 0.52, filter_mode: "low_pass", filter_cutoff: 6800,
      filter_resonance: 0.14, radio_static: 0.08, tape_wear: 0.31, delay_mix: 0.18,
      reverb_mix: 0.46, transition_bars: 4, muted_roles: ["dub-stab", "arp"]
    }
  };

  const ALL_ROLES = ["drums", "bass", "chords", "pad", "arp", "lead", "dub-stab"];
  const GENRES = [
    "berlin-techno", "acid-house", "melodic-techno", "dub-techno",
    "lofi-hiphop", "jazz", "drum-and-bass", "synthwave", "ambient"
  ];

  const app = {
    dev: "dev01",
    scn: "scn01",
    ui: "ui02",
    br: "br02",
    labUi: "ui02",
    showBlenderInHero: false,
    tx6Dark: false,
    current: structuredClone(PRESETS["spicy berlin"]),
    target: structuredClone(PRESETS["spicy berlin"]),
    display: structuredClone(PRESETS["spicy berlin"]),
    phase: "LOCKED",
    phaseStart: performance.now(),
    streamFull: JSON.stringify(PRESETS["spicy berlin"], null, 2),
    recentField: "filter_cutoff",
    autoDj: false,
    autoTimer: null,
    audioOn: false,
    audioCtx: null,
    lastStep: -1
  };

  function hashStr(s) {
    let h = 2166136261;
    for (let i = 0; i < s.length; i++) { h ^= s.charCodeAt(i); h = Math.imul(h, 16777619); }
    return Math.abs(h);
  }

  function synthDirective(prompt) {
    const clean = (prompt || "").trim().toLowerCase();
    if (PRESETS[clean]) return structuredClone(PRESETS[clean]);
    const h = hashStr(clean || "nullfunk");
    const genre = GENRES[h % GENRES.length];
    return {
      station_name: `SECTOR ${String(1 + (h % 19)).padStart(2, "0")} // ${(clean || "SIGNAL").toUpperCase().slice(0, 16)}`,
      dj_log: `Tuning "${clean || "static"}" into ${genre}. Adjusting ZDF filter sweep and tape wear.`,
      genre,
      frequency_mhz: +(87.5 + ((h % 205) / 10)).toFixed(1),
      bpm: 74 + (h % 94),
      key: ["F minor", "D minor", "A minor", "G minor", "C major", "Eb major"][h % 6],
      energy: +(0.32 + ((h % 64) / 100)).toFixed(2),
      mutation_rate: +(0.22 + ((h % 55) / 100)).toFixed(2),
      filter_mode: ["low_pass", "band_pass", "high_pass", "notch"][h % 4],
      filter_cutoff: Math.round(520 + ((h % 85) * 110)),
      filter_resonance: +(0.15 + ((h % 65) / 100)).toFixed(2),
      radio_static: +(0.08 + ((h % 34) / 100)).toFixed(2),
      tape_wear: +(0.16 + ((h % 58) / 100)).toFixed(2),
      delay_mix: +(0.20 + ((h % 60) / 100)).toFixed(2),
      reverb_mix: +(0.24 + ((h % 60) / 100)).toFixed(2),
      transition_bars: [2, 4, 4, 8][h % 4],
      muted_roles: ALL_ROLES.filter((_, idx) => ((h >> idx) & 3) === 0).slice(0, 2)
    };
  }

  function triggerVibe(vibe) {
    app.current = structuredClone(app.display);
    app.target = synthDirective(vibe);
    app.phase = "SAMPLING";
    app.phaseStart = performance.now();
    app.streamFull = JSON.stringify(app.target, null, 2);
    updateConfiguratorUI();
  }

  /* ── Optional Web Audio Reactive Synth Preview ───────────── */
  function playStepAudio(stepIdx) {
    if (!app.audioOn || !app.audioCtx) return;
    const ctx = app.audioCtx;
    const now = ctx.currentTime;
    const d = app.display;

    // Kick / sub pulse on quarter notes
    if (stepIdx % 4 === 0 && !d.muted_roles.includes("drums")) {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "sine";
      osc.frequency.setValueAtTime(118, now);
      osc.frequency.exponentialRampToValueAtTime(42, now + 0.14);
      gain.gain.setValueAtTime(0.18 * (0.4 + d.energy * 0.6), now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.18);
      osc.connect(gain).connect(ctx.destination);
      osc.start(now);
      osc.stop(now + 0.19);
    }

    // Filtered saw bass note following filter_cutoff & resonance
    if ((stepIdx % 2 === 0 || stepIdx % 3 === 0) && !d.muted_roles.includes("bass")) {
      const osc = ctx.createOscillator();
      const flt = ctx.createBiquadFilter();
      const gain = ctx.createGain();
      const scale = [55, 65.4, 73.4, 82.4, 98, 110];
      osc.type = "sawtooth";
      osc.frequency.setValueAtTime(scale[(stepIdx + hashStr(d.genre)) % scale.length], now);
      flt.type = d.filter_mode === "band_pass" ? "bandpass" : (d.filter_mode === "high_pass" ? "highpass" : "lowpass");
      flt.frequency.setValueAtTime(Math.min(6000, Math.max(160, d.filter_cutoff * 0.7)), now);
      flt.Q.setValueAtTime(1 + d.filter_resonance * 12, now);
      gain.gain.setValueAtTime(0.06 * (0.3 + d.energy * 0.7), now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.16);
      osc.connect(flt).connect(gain).connect(ctx.destination);
      osc.start(now);
      osc.stop(now + 0.17);
    }
  }

  /* ── Shared 60fps UI Renderers (UI-02, UI-04, UI-05) ────── */
  function prepCanvas(canvas) {
    if (!canvas) return null;
    const r = canvas.getBoundingClientRect();
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const w = Math.max(280, Math.floor(r.width));
    const h = Math.max(180, Math.floor(r.height));
    if (canvas.width !== w * dpr || canvas.height !== h * dpr) {
      canvas.width = w * dpr;
      canvas.height = h * dpr;
    }
    const ctx = canvas.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    return { ctx, w, h };
  }

  function drawUi02(canvas, now, darkMode) {
    const c = prepCanvas(canvas);
    if (!c) return;
    const { ctx, w, h } = c;
    const d = app.display;
    const t = now * 0.001;

    ctx.fillStyle = darkMode ? "#0a0b0a" : "#ecece7";
    ctx.fillRect(0, 0, w, h);

    const cols = 3, rows = 2, pad = 14, gap = 10;
    const tw = (w - pad * 2 - gap * (cols - 1)) / cols;
    const th = (h - pad * 2 - gap * (rows - 1)) / rows;

    function tile(col, row, inv) {
      const x = Math.round(pad + col * (tw + gap));
      const y = Math.round(pad + row * (th + gap));
      const isDarkTile = darkMode ? !inv : inv;
      ctx.fillStyle = isDarkTile ? "#0d0e0d" : "#e1e1db";
      ctx.beginPath(); ctx.roundRect(x, y, Math.round(tw), Math.round(th), 7); ctx.fill();
      if (darkMode) {
        ctx.strokeStyle = "rgba(242,242,236,0.16)";
        ctx.stroke();
      }
      return {
        x, y, w: Math.round(tw), h: Math.round(th),
        fg: isDarkTile ? "#f2f2ec" : "#0d0e0d",
        bg: isDarkTile ? "#0d0e0d" : "#e1e1db"
      };
    }

    // Tile 1: Metronome BPM
    const t1 = tile(0, 0, true);
    ctx.fillStyle = t1.fg;
    ctx.font = "800 12px 'JetBrains Mono', monospace";
    ctx.fillText("NF-01", t1.x + 10, t1.y + 20);
    ctx.font = "600 10px 'JetBrains Mono', monospace";
    ctx.fillText(app.phase === "SAMPLING" ? "SLM●" : d.frequency_mhz.toFixed(1), t1.x + t1.w - 40, t1.y + 20);

    const mx = t1.x + t1.w / 2, my = t1.y + t1.h * 0.62;
    ctx.fillStyle = t1.fg;
    ctx.beginPath(); ctx.moveTo(mx, my - 30); ctx.lineTo(mx - 16, my + 12); ctx.lineTo(mx + 16, my + 12); ctx.closePath(); ctx.fill();
    const swing = Math.sin(t * (d.bpm / 60) * Math.PI) * 0.55;
    ctx.strokeStyle = t1.bg; ctx.lineWidth = 3;
    ctx.beginPath(); ctx.moveTo(mx, my + 8); ctx.lineTo(mx + Math.sin(swing) * 30, my + 8 - Math.cos(swing) * 30); ctx.stroke();
    ctx.fillStyle = t1.fg; ctx.font = "700 11px 'JetBrains Mono', monospace"; ctx.textAlign = "center";
    ctx.fillText(`${Math.round(d.bpm)} BPM`, mx, t1.y + t1.h - 10);
    ctx.textAlign = "left";

    // Tile 2: TPE Dual Cassette Reels
    const t2 = tile(1, 0, false);
    ctx.fillStyle = t2.fg; ctx.fillRect(t2.x + 10, t2.y + 9, t2.w - 20, 14);
    ctx.fillStyle = t2.bg; ctx.font = "700 9.5px 'JetBrains Mono', monospace";
    ctx.fillText("TPE // WEAR", t2.x + 15, t2.y + 19);
    const ry = t2.y + t2.h * 0.54;
    const ra = t * (2.2 + d.energy * 2) + Math.sin(t * 7) * d.tape_wear * 0.35;
    [t2.x + t2.w * 0.33, t2.x + t2.w * 0.67].forEach(rx => {
      ctx.strokeStyle = t2.fg; ctx.lineWidth = 2.2;
      ctx.beginPath(); ctx.arc(rx, ry, Math.min(18, t2.h * 0.16), 0, Math.PI * 2); ctx.stroke();
      ctx.fillStyle = t2.fg; ctx.beginPath(); ctx.arc(rx, ry, 4, 0, Math.PI * 2); ctx.fill();
      for (let s = 0; s < 3; s++) {
        const a = ra + s * (Math.PI * 2 / 3);
        ctx.beginPath(); ctx.moveTo(rx + Math.cos(a) * 5, ry + Math.sin(a) * 5); ctx.lineTo(rx + Math.cos(a) * 13, ry + Math.sin(a) * 13); ctx.stroke();
      }
    });
    ctx.fillStyle = t2.fg; ctx.font = "700 10px 'JetBrains Mono', monospace"; ctx.textAlign = "center";
    ctx.fillText(`WEAR ${Math.round(d.tape_wear * 100)}%`, t2.x + t2.w / 2, t2.y + t2.h - 10);
    ctx.textAlign = "left";

    // Tile 3: FLT Cut / Res
    const t3 = tile(2, 0, false);
    ctx.fillStyle = t3.fg; ctx.fillRect(t3.x + 10, t3.y + 9, t3.w - 20, 14);
    ctx.fillStyle = t3.bg; ctx.font = "700 9.5px 'JetBrains Mono', monospace";
    ctx.fillText(`FLT // ${d.filter_mode.slice(0, 2).toUpperCase()}`, t3.x + 15, t3.y + 19);
    const cutNorm = Math.min(1, (Math.log(d.filter_cutoff) - Math.log(80)) / (Math.log(18000) - Math.log(80)));
    const d1x = t3.x + t3.w * 0.3, d2x = t3.x + t3.w * 0.7, dy = t3.y + t3.h * 0.56;
    const dr = Math.min(16, t3.h * 0.15);
    ctx.fillStyle = t3.fg; ctx.beginPath(); ctx.arc(d1x, dy, dr, 0, Math.PI * 2); ctx.fill();
    const a1 = Math.PI * 0.75 + cutNorm * Math.PI * 1.5;
    ctx.strokeStyle = t3.bg; ctx.lineWidth = 2.2;
    ctx.beginPath(); ctx.moveTo(d1x, dy); ctx.lineTo(d1x + Math.cos(a1) * (dr - 2), dy + Math.sin(a1) * (dr - 2)); ctx.stroke();
    ctx.strokeStyle = t3.fg; ctx.beginPath(); ctx.arc(d2x, dy, dr, 0, Math.PI * 2); ctx.stroke();
    const a2 = Math.PI * 0.75 + d.filter_resonance * Math.PI * 1.5;
    ctx.beginPath(); ctx.moveTo(d2x, dy); ctx.lineTo(d2x + Math.cos(a2) * (dr - 2), dy + Math.sin(a2) * (dr - 2)); ctx.stroke();
    ctx.fillStyle = t3.fg; ctx.font = "700 10px 'JetBrains Mono', monospace"; ctx.textAlign = "center";
    ctx.fillText(`C:${Math.round(cutNorm * 99)}  R:${Math.round(d.filter_resonance * 99)}`, t3.x + t3.w / 2, t3.y + t3.h - 10);
    ctx.textAlign = "left";

    // Tile 4: REV Perspective Horizon
    const t4 = tile(0, 1, false);
    ctx.fillStyle = t4.fg; ctx.fillRect(t4.x + 10, t4.y + 9, t4.w - 20, 14);
    ctx.fillStyle = t4.bg; ctx.font = "700 9.5px 'JetBrains Mono', monospace";
    ctx.fillText("REV // DRONE", t4.x + 15, t4.y + 19);
    const hx = t4.x + 12, hy = t4.y + 32, hw = t4.w - 24, hh = t4.h - 56;
    ctx.fillStyle = t4.fg; ctx.fillRect(hx, hy, hw, hh);
    ctx.strokeStyle = t4.bg; ctx.lineWidth = 1.2;
    for (let i = 0; i <= 4; i++) {
      const yl = hy + Math.pow(i / 4, 1.5) * hh;
      ctx.beginPath(); ctx.moveTo(hx, yl); ctx.lineTo(hx + hw, yl); ctx.stroke();
    }
    const sh = (t * 0.6 * (0.4 + d.reverb_mix)) % 1;
    for (let i = -3; i <= 3; i++) {
      ctx.beginPath(); ctx.moveTo(hx + hw / 2 + (i + sh * 0.5) * 7, hy); ctx.lineTo(hx + hw / 2 + (i + sh * 0.5) * 30, hy + hh); ctx.stroke();
    }
    ctx.fillStyle = t4.fg; ctx.font = "700 10px 'JetBrains Mono', monospace"; ctx.textAlign = "center";
    ctx.fillText(`MIX ${Math.round(d.reverb_mix * 100)}%`, t4.x + t4.w / 2, t4.y + t4.h - 9);
    ctx.textAlign = "left";

    // Tile 5: DLY / CHO Wave
    const t5 = tile(1, 1, false);
    ctx.fillStyle = t5.fg; ctx.fillRect(t5.x + 10, t5.y + 9, t5.w - 20, 14);
    ctx.fillStyle = t5.bg; ctx.font = "700 9.5px 'JetBrains Mono', monospace";
    ctx.fillText("DLY // CHO", t5.x + 15, t5.y + 19);
    ctx.strokeStyle = t5.fg; ctx.lineWidth = 2;
    ctx.beginPath();
    for (let i = 0; i <= t5.w - 24; i += 2) {
      const sy = t5.y + t5.h * 0.54 + Math.sin(i * 0.22 + t * 5) * (9 + d.delay_mix * 16);
      if (i === 0) ctx.moveTo(t5.x + 12 + i, sy); else ctx.lineTo(t5.x + 12 + i, sy);
    }
    ctx.stroke();
    ctx.fillStyle = t5.fg; ctx.font = "700 10px 'JetBrains Mono', monospace"; ctx.textAlign = "center";
    ctx.fillText(d.genre.toUpperCase().slice(0, 13), t5.x + t5.w / 2, t5.y + t5.h - 9);
    ctx.textAlign = "left";

    // Tile 6: 7-Stem Vertical Meters + MUTE
    const t6 = tile(2, 1, false);
    ctx.fillStyle = t6.fg; ctx.font = "700 9.5px 'JetBrains Mono', monospace";
    ctx.fillText("STEMS // MUTE", t6.x + 12, t6.y + 20);
    const colS = (t6.w - 24) / ALL_ROLES.length;
    ALL_ROLES.forEach((role, idx) => {
      const muted = d.muted_roles.includes(role);
      const bx = Math.round(t6.x + 12 + idx * colS + 2);
      const segs = 7;
      const lvl = muted ? 1 : Math.max(2, Math.round((0.4 + 0.55 * Math.abs(Math.sin(t * 4.5 + idx * 1.1))) * segs * (0.45 + d.energy * 0.6)));
      for (let s = 0; s < segs; s++) {
        ctx.fillStyle = s < lvl ? t6.fg : (darkMode ? "rgba(242,242,236,0.12)" : "rgba(13,14,13,0.12)");
        ctx.fillRect(bx, t6.y + t6.h - 34 - s * 7, Math.max(4, colS - 6), 4);
      }
      if (muted) {
        ctx.fillStyle = t6.fg; ctx.fillRect(bx - 1, t6.y + t6.h - 24, Math.max(8, colS - 4), 13);
        ctx.fillStyle = t6.bg;
      } else {
        ctx.fillStyle = t6.fg;
      }
      ctx.font = "700 8.5px 'JetBrains Mono', monospace";
      ctx.fillText(String(idx + 1), bx + 1, t6.y + t6.h - 14);
    });
  }

  function drawUi04(canvas, now) {
    const c = prepCanvas(canvas);
    if (!c) return;
    const { ctx, w, h } = c;
    const d = app.display;
    const t = now * 0.001;

    ctx.fillStyle = "#000000";
    ctx.fillRect(0, 0, w, h);

    const cy = h / 2;
    const rowH = Math.min(56, h / 5.4);
    const activeIdx = Math.max(0, GENRES.indexOf(d.genre));
    const scrollOff = app.phase === "SAMPLING" ? Math.sin(t * 14) * 1.4 : 0;

    ctx.strokeStyle = "rgba(255,255,255,0.28)";
    ctx.lineWidth = 1;
    ctx.beginPath(); ctx.moveTo(0, cy - rowH / 2); ctx.lineTo(w, cy - rowH / 2); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(0, cy + rowH / 2); ctx.lineTo(w, cy + rowH / 2); ctx.stroke();

    function chamfer(x, y, tw, th, cut, stroke, lw) {
      ctx.beginPath();
      ctx.moveTo(x + cut, y); ctx.lineTo(x + tw - cut, y); ctx.lineTo(x + tw, y + cut);
      ctx.lineTo(x + tw, y + th - cut); ctx.lineTo(x + tw - cut, y + th); ctx.lineTo(x + cut, y + th);
      ctx.lineTo(x, y + th - cut); ctx.lineTo(x, y + cut); ctx.closePath();
      ctx.strokeStyle = stroke; ctx.lineWidth = lw; ctx.stroke();
    }

    for (let off = -2; off <= 2; off++) {
      const ry = cy + (off + scrollOff * 0.25) * rowH;
      const gIdx = ((activeIdx + off) % GENRES.length + GENRES.length) % GENRES.length;
      const isC = off === 0;
      const a = isC ? 1 : (Math.abs(off) === 1 ? 0.34 : 0.14);
      const col = `rgba(255,255,255,${a})`;
      const lw = isC ? 1.8 : 1.1;

      ctx.beginPath(); ctx.arc(42, ry, 16, 0, Math.PI * 2);
      ctx.strokeStyle = col; ctx.lineWidth = lw; ctx.stroke();
      ctx.fillStyle = col; ctx.font = "500 14px 'Inter', sans-serif";
      ctx.textAlign = "center"; ctx.textBaseline = "middle";
      ctx.fillText(String(gIdx + 1), 42, ry + 1);

      ctx.strokeRect(68, ry - 16, 44, 32);
      ctx.fillText(isC ? String(Math.round(d.bpm)) : String(90 + gIdx * 7), 90, ry + 1);

      chamfer(122, ry - 16, 174, 32, 7, col, lw);
      ctx.textAlign = "left";
      ctx.font = `${isC ? 500 : 400} 15px 'Inter', sans-serif`;
      ctx.fillText(GENRES[gIdx], 136, ry + 1);
    }

    const iconCx = w - Math.min(130, w * 0.24);
    const drawIcon = (type, x, y, stroke, lw) => {
      ctx.save(); ctx.translate(x, y); ctx.strokeStyle = stroke; ctx.lineWidth = lw;
      ctx.beginPath();
      if (type === 0) { ctx.moveTo(-11, 0); ctx.quadraticCurveTo(-5, -11, 0, 0); ctx.quadraticCurveTo(5, 11, 11, 0); }
      else if (type === 1) { ctx.moveTo(-11, 7); ctx.lineTo(0, -7); ctx.lineTo(11, 7); }
      else if (type === 2) { ctx.rect(-11, -7, 22, 14); ctx.moveTo(-2, 0); ctx.arc(-5, 0, 3, 0, Math.PI * 2); ctx.moveTo(8, 0); ctx.arc(5, 0, 3, 0, Math.PI * 2); }
      else if (type === 3) { ctx.arc(0, 0, 9, 0, Math.PI * 2); ctx.moveTo(4, 0); ctx.arc(0, 0, 4, 0, Math.PI * 2); }
      else { ctx.moveTo(0, 9); ctx.lineTo(0, -9); ctx.moveTo(-7, -3); ctx.arc(0, -3, 7, Math.PI, 0); }
      ctx.stroke(); ctx.restore();
    };

    for (let v = -2; v <= 2; v++) {
      if (v === 0) continue;
      drawIcon((v + 4) % 5, iconCx, cy + v * rowH, `rgba(255,255,255,${Math.abs(v) === 1 ? 0.34 : 0.14})`, 1.1);
    }
    const activeIcon = app.phase === "SAMPLING" ? Math.floor(t * 8) % 5 : 2;
    for (let hi = -2; hi <= 2; hi++) {
      drawIcon((activeIcon + hi + 5) % 5, iconCx + hi * 38, cy, hi === 0 ? "#fff" : "rgba(255,255,255,0.34)", hi === 0 ? 1.8 : 1.1);
    }
    ctx.textBaseline = "alphabetic";
  }

  function drawUi05(canvas, now) {
    const c = prepCanvas(canvas);
    if (!c) return;
    const { ctx, w, h } = c;
    const d = app.display;
    const t = now * 0.001;
    const beat = t * (d.bpm / 60);

    ctx.fillStyle = "#0b0c0b";
    ctx.fillRect(0, 0, w, h);

    const cols = 12, rows = 6;
    const padX = 36, padY = 30, botM = 42;
    const stepX = (w - padX * 2) / (cols - 1);
    const stepY = (h - padY - botM) / (rows - 1);
    const lime = "#d6f553";

    for (let r = 0; r < rows; r++) {
      for (let col = 0; col < cols; col++) {
        const x = padX + col * stepX;
        const y = padY + r * stepY;
        const muted = d.muted_roles.includes(ALL_ROLES[col % ALL_ROLES.length]);
        const wave = app.phase === "SAMPLING"
          ? Math.sin(t * 14 - col * 0.7 - r * 0.4)
          : Math.sin(beat * Math.PI + col * 0.55 + r * 0.9);
        const seed = (hashStr(d.genre) + col * 17 + r * 31) % 10;
        ctx.fillStyle = muted ? "rgba(214,245,83,0.16)" : lime;
        ctx.strokeStyle = muted ? "rgba(214,245,83,0.16)" : lime;
        ctx.lineWidth = 2;

        if (muted || (wave < -0.35 && seed > 5)) {
          ctx.beginPath(); ctx.arc(x, y, 1.8, 0, Math.PI * 2); ctx.fill();
        } else if (seed <= 1) {
          ctx.beginPath(); ctx.arc(x, y, 3.5 + Math.max(0, wave) * 5.5 * (0.4 + d.energy * 0.7), 0, Math.PI * 2); ctx.fill();
        } else if (seed === 2) {
          const s = 5 + Math.max(0, wave) * 3;
          ctx.beginPath(); ctx.moveTo(x, y - s); ctx.lineTo(x + s, y); ctx.lineTo(x, y + s); ctx.lineTo(x - s, y); ctx.closePath(); ctx.fill();
        } else if (seed === 3) {
          const s = 6 + Math.max(0, wave) * 2.5;
          ctx.beginPath();
          for (let k = 0; k < 6; k++) { const a = k * Math.PI / 3; k === 0 ? ctx.moveTo(x + Math.cos(a) * s, y + Math.sin(a) * s) : ctx.lineTo(x + Math.cos(a) * s, y + Math.sin(a) * s); }
          ctx.closePath(); ctx.fill();
        } else if (seed === 4) {
          ctx.beginPath(); ctx.moveTo(x - 5, y); ctx.lineTo(x + 5, y); ctx.moveTo(x, y - 5); ctx.lineTo(x, y + 5); ctx.stroke();
        } else if (seed === 5) {
          ctx.lineCap = "round"; ctx.beginPath();
          if (r % 2 === 0) { ctx.moveTo(x - 10, y); ctx.lineTo(x + 10, y); }
          else { ctx.moveTo(x, y - 10); ctx.lineTo(x, y + 10); }
          ctx.stroke();
        } else if (seed === 6 && col === 0 && r === rows - 1) {
          const arcR = 32;
          ctx.beginPath(); ctx.arc(x, y, arcR, -Math.PI / 2, -Math.PI / 2 + (Math.PI / 2) * Math.min(1, d.filter_cutoff / 10000)); ctx.stroke();
          ctx.beginPath(); ctx.moveTo(x, y); ctx.lineTo(x + arcR, y); ctx.stroke();
        } else {
          const s = 4 + Math.max(0, wave) * 2;
          ctx.fillRect(x - s / 2, y - s / 2, s, s);
        }
      }
    }

    ctx.fillStyle = "rgba(214,245,83,0.72)";
    ctx.font = "500 10.5px 'JetBrains Mono', monospace";
    ctx.fillText(`${d.frequency_mhz.toFixed(1)} MHz  ·  ${d.genre}  ·  ${Math.round(d.bpm)} BPM`, padX, h - 14);
    ctx.textAlign = "right";
    ctx.fillText(app.phase === "SAMPLING" ? `SLM → ${app.recentField}` : `CUTOFF ${Math.round(d.filter_cutoff)}Hz`, w - padX, h - 14);
    ctx.textAlign = "left";
  }

  function renderSelectedUi(canvas, uiId, now) {
    if (uiId === "ui02") drawUi02(canvas, now, app.tx6Dark);
    else if (uiId === "ui04") drawUi04(canvas, now);
    else drawUi05(canvas, now);
  }

  /* ── Build Static Sections ───────────────────────────────── */
  function buildModels() {
    const el = document.getElementById("modelsGrid");
    el.innerHTML = Object.entries(DEVICE_META).map(([k, m]) => `
      <article class="card">
        <div class="card-media" data-zoom="${m.blenderImg}" data-cap="${m.code} — ${m.name} (Blender 5.2 Cycles Render)">
          <img src="${m.blenderImg}" alt="${m.name}" />
          <span class="tag-float">${m.code} · BLENDER CYCLES</span>
        </div>
        <div class="card-body">
          <div style="display:flex; justify-content:space-between; align-items:center; gap:8px;">
            <h3 class="card-title">${m.code} — ${m.name}</h3>
            <button class="btn-ghost" data-zoom="${m.conceptImg}" data-cap="${m.code} — ${m.name} (Concept Render)" type="button">CONCEPT REF</button>
          </div>
          <p class="card-desc">${m.desc}</p>
          <div class="path-box">BLEND: ${m.blend}<br/>GLB:   ${m.glb}</div>
        </div>
      </article>
    `).join("");
  }

  function buildMatrix() {
    const el = document.getElementById("matrixGrid");
    const cells = [];
    for (const dev of ["dev01", "dev04", "dev05"]) {
      for (const scn of ["scn01", "scn03", "scn04"]) {
        const img = `matrix/${dev}-${scn}.jpg`;
        const label = `${DEVICE_META[dev].code} × ${SCENE_META[scn].code}`;
        cells.push(`
          <article class="matrix-card" data-cell="${dev}-${scn}">
            <div class="card-media" data-zoom="${img}" data-cap="${label} — ${DEVICE_META[dev].name} in ${SCENE_META[scn].name}">
              <img src="${img}" alt="${label}" loading="lazy" />
              <span class="tag-float">${label}</span>
            </div>
            <div class="matrix-foot">
              <span>${DEVICE_META[dev].name} · ${SCENE_META[scn].code}</span>
              <button class="btn-ghost" data-load-pair="${dev}:${scn}" type="button">LOAD IN MIXER</button>
            </div>
          </article>
        `);
      }
    }
    el.innerHTML = cells.join("");
  }

  function buildBrandKits() {
    const el = document.getElementById("brandKitsGrid");
    el.innerHTML = Object.entries(BRAND_META).map(([k, b]) => `
      <article class="brand-kit-card">
        <div style="display:flex; justify-content:space-between; align-items:center; gap:10px; flex-wrap:wrap;">
          <div>
            <div class="kicker" style="margin-bottom:2px;">${b.code} BRAND KIT</div>
            <h3 class="card-title">${b.name}</h3>
          </div>
          <button class="btn-ghost" data-pick-br="${k}" type="button">PREVIEW IN MIXER</button>
        </div>
        <p class="card-desc">${b.desc}</p>
        <div class="kit-svg-grid">
          <div class="kit-svg-box" data-zoom="${b.wordmark}" data-cap="${b.code} Horizontal Wordmark"><img src="${b.wordmark}" alt="${b.code} wordmark" /></div>
          <div class="kit-svg-box" data-zoom="${b.icon}" data-cap="${b.code} App/Hardware Icon"><img src="${b.icon}" alt="${b.code} icon" /></div>
        </div>
        <div class="kit-svg-box" data-zoom="${b.partners}" data-cap="${b.code} Partner Credits Card"><img src="${b.partners}" alt="${b.code} partners" /></div>
        <div class="swatch-row">
          ${b.swatches.map(hex => `<button class="swatch" data-hex="${hex}" type="button"><span class="swatch-dot" style="background:${hex}"></span>${hex}</button>`).join("")}
        </div>
        <div class="path-box">WORDMARK: labs/inspiration/studio/${b.wordmark}<br/>ICON:     labs/inspiration/studio/${b.icon}<br/>PARTNERS: labs/inspiration/studio/${b.partners}</div>
      </article>
    `).join("");
  }

  function updateConfiguratorUI() {
    const dMeta = DEVICE_META[app.dev];
    const sMeta = SCENE_META[app.scn];
    const uMeta = UI_META[app.ui];
    const bMeta = BRAND_META[app.br];

    const matrixPath = `matrix/${app.dev}-${app.scn}.jpg`;
    const imgEl = document.getElementById("heroMatrixImg");
    imgEl.src = app.showBlenderInHero ? dMeta.blenderImg : matrixPath;
    document.getElementById("heroMatrixTag").textContent = app.showBlenderInHero
      ? `${dMeta.code} · BLENDER 5.2 CYCLES`
      : `${dMeta.code} × ${sMeta.code}`;
    document.getElementById("heroMatrixCaption").textContent = app.showBlenderInHero
      ? `${dMeta.code} ${dMeta.name} — Real Blender .blend / .glb Render`
      : `${dMeta.code} ${dMeta.name} in ${sMeta.name}`;
    document.getElementById("heroSwapBlenderBtn").textContent = app.showBlenderInHero
      ? "VIEW SCENE COMPOSITION"
      : "VIEW BLENDER 3D RENDER";

    document.getElementById("heroUiTag").textContent = `${uMeta.code} · LIVE 60FPS`;
    document.getElementById("heroUiMeta").textContent =
      `${app.target.frequency_mhz.toFixed(1)} MHz · ${app.target.genre} · ${Math.round(app.target.bpm)} BPM`;
    document.getElementById("heroBrandImg").src = bMeta.wordmark;

    document.querySelectorAll("#devPills .pill").forEach(p => p.classList.toggle("active", p.dataset.dev === app.dev));
    document.querySelectorAll("#scnPills .pill").forEach(p => p.classList.toggle("active", p.dataset.scn === app.scn));
    document.querySelectorAll("#uiPills .pill").forEach(p => p.classList.toggle("active", p.dataset.ui === app.ui));
    document.querySelectorAll("#brPills .pill").forEach(p => p.classList.toggle("active", p.dataset.br === app.br));
    document.querySelectorAll(".matrix-card").forEach(c => c.classList.toggle("selected", c.dataset.cell === `${app.dev}-${app.scn}`));
  }

  function stepEngine(now) {
    const elapsed = now - app.phaseStart;
    if (app.phase === "SAMPLING") {
      const frac = Math.min(1, elapsed / 1350);
      const vis = app.streamFull.slice(0, Math.floor(frac * app.streamFull.length));
      for (const k of Object.keys(app.target)) {
        if (vis.includes(`"${k}"`)) app.recentField = k;
      }
      document.getElementById("labJsonStrip").textContent = vis + "▌";
      if (frac >= 1) {
        app.phase = "MORPHING";
        app.phaseStart = now;
      }
    } else if (app.phase === "MORPHING") {
      const t = Math.min(1, elapsed / 1600);
      const e = 1 - Math.pow(1 - t, 3);
      for (const f of ["frequency_mhz", "bpm", "energy", "mutation_rate", "filter_cutoff", "filter_resonance", "radio_static", "tape_wear", "delay_mix", "reverb_mix"]) {
        app.display[f] = app.current[f] + (app.target[f] - app.current[f]) * e;
      }
      Object.assign(app.display, {
        genre: app.target.genre, key: app.target.key, filter_mode: app.target.filter_mode,
        station_name: app.target.station_name, dj_log: app.target.dj_log,
        transition_bars: app.target.transition_bars, muted_roles: app.target.muted_roles
      });
      if (t >= 1) {
        app.phase = "LOCKED";
        app.display = structuredClone(app.target);
        document.getElementById("labJsonStrip").textContent = app.streamFull;
      }
    }

    // Audio step clock
    const stepIdx = Math.floor(((now / 1000) * (app.display.bpm / 60) * 4));
    if (stepIdx !== app.lastStep) {
      app.lastStep = stepIdx;
      playStepAudio(stepIdx % 16);
    }
  }

  function bindEvents() {
    document.querySelectorAll("#devPills .pill").forEach(b => b.addEventListener("click", () => { app.dev = b.dataset.dev; updateConfiguratorUI(); }));
    document.querySelectorAll("#scnPills .pill").forEach(b => b.addEventListener("click", () => { app.scn = b.dataset.scn; app.showBlenderInHero = false; updateConfiguratorUI(); }));
    document.querySelectorAll("#uiPills .pill").forEach(b => b.addEventListener("click", () => { app.ui = b.dataset.ui; updateConfiguratorUI(); }));
    document.querySelectorAll("#brPills .pill").forEach(b => b.addEventListener("click", () => { app.br = b.dataset.br; updateConfiguratorUI(); }));

    document.getElementById("heroSwapBlenderBtn").addEventListener("click", () => {
      app.showBlenderInHero = !app.showBlenderInHero;
      updateConfiguratorUI();
    });

    document.getElementById("heroMatrixMedia").addEventListener("click", () => {
      const img = document.getElementById("heroMatrixImg");
      openLightbox(img.src, document.getElementById("heroMatrixCaption").textContent);
    });

    const vibes = Object.keys(PRESETS);
    let vIdx = 1;
    document.getElementById("heroTriggerSlmBtn").addEventListener("click", () => {
      const next = vibes[vIdx++ % vibes.length];
      document.getElementById("labVibeInput").value = next;
      triggerVibe(next);
    });

    document.getElementById("labGenBtn").addEventListener("click", () => {
      triggerVibe(document.getElementById("labVibeInput").value);
    });
    document.getElementById("labVibeInput").addEventListener("keydown", e => {
      if (e.key === "Enter") triggerVibe(e.target.value);
    });
    document.querySelectorAll("[data-vibe]").forEach(b => b.addEventListener("click", () => {
      document.getElementById("labVibeInput").value = b.dataset.vibe;
      triggerVibe(b.dataset.vibe);
    }));

    document.getElementById("labAutoBtn").addEventListener("click", e => {
      app.autoDj = !app.autoDj;
      e.target.classList.toggle("active", app.autoDj);
      e.target.textContent = app.autoDj ? "AUTO-DJ: ON (7s)" : "AUTO-DJ: OFF";
      if (app.autoDj) {
        triggerVibe(vibes[vIdx++ % vibes.length]);
        app.autoTimer = setInterval(() => triggerVibe(vibes[vIdx++ % vibes.length]), 7000);
      } else {
        clearInterval(app.autoTimer);
      }
    });

    document.getElementById("labAudioBtn").addEventListener("click", e => {
      app.audioOn = !app.audioOn;
      if (app.audioOn && !app.audioCtx) {
        app.audioCtx = new (window.AudioContext || window.webkitAudioContext)();
      }
      if (app.audioCtx && app.audioCtx.state === "suspended") app.audioCtx.resume();
      e.target.classList.toggle("active", app.audioOn);
      e.target.textContent = app.audioOn ? "AUDIO PREVIEW: ON" : "AUDIO PREVIEW: OFF";
    });

    document.querySelectorAll("#labUiTabs .pill").forEach(b => b.addEventListener("click", () => {
      app.labUi = b.dataset.labUi;
      document.querySelectorAll("#labUiTabs .pill").forEach(p => p.classList.toggle("active", p.dataset.labUi === app.labUi));
    }));

    document.getElementById("tx6InvertBtn").addEventListener("click", e => {
      app.tx6Dark = !app.tx6Dark;
      e.target.textContent = app.tx6Dark ? "TX-6 MODE: DARK OLED" : "TX-6 MODE: PAPER LCD";
    });

    document.getElementById("muteRandomStemBtn").addEventListener("click", () => {
      const role = ALL_ROLES[Math.floor(Math.random() * ALL_ROLES.length)];
      const cur = new Set(app.display.muted_roles);
      if (cur.has(role)) cur.delete(role); else cur.add(role);
      app.display.muted_roles = Array.from(cur);
      app.target.muted_roles = Array.from(cur);
      document.getElementById("labJsonStrip").textContent = JSON.stringify(app.target, null, 2);
    });

    document.getElementById("copyFinalSpecBtn").addEventListener("click", e => {
      const d = DEVICE_META[app.dev], s = SCENE_META[app.scn], u = UI_META[app.ui], b = BRAND_META[app.br];
      const spec = [
        "# NULLFUNK NF-01 — LOCKED PRODUCTION DIRECTION",
        `- Device: ${d.code} ${d.name} (${d.blend} | ${d.glb})`,
        `- Scene:  ${s.code} ${s.name} (labs/inspiration/studio/matrix/${app.dev}-${app.scn}.jpg)`,
        `- UI:     ${u.code} ${u.name}`,
        `- Brand:  ${b.code} ${b.name} (labs/inspiration/studio/${b.wordmark})`
      ].join("\n");
      navigator.clipboard?.writeText(spec).catch(() => {});
      e.target.textContent = "COPIED LOCKED SPEC ✓";
      setTimeout(() => { e.target.textContent = "COPY LOCKED SPEC"; }, 1400);
    });

    document.addEventListener("click", e => {
      const pair = e.target.closest("[data-load-pair]");
      if (pair) {
        const [d, s] = pair.dataset.loadPair.split(":");
        app.dev = d; app.scn = s; app.showBlenderInHero = false;
        updateConfiguratorUI();
        document.getElementById("configurator").scrollIntoView({ behavior: "smooth" });
        return;
      }
      const br = e.target.closest("[data-pick-br]");
      if (br) {
        app.br = br.dataset.pickBr;
        updateConfiguratorUI();
        document.getElementById("configurator").scrollIntoView({ behavior: "smooth" });
        return;
      }
      const sw = e.target.closest("[data-hex]");
      if (sw) {
        navigator.clipboard?.writeText(sw.dataset.hex).catch(() => {});
        const orig = sw.innerHTML;
        sw.textContent = `COPIED ${sw.dataset.hex}`;
        setTimeout(() => { sw.innerHTML = orig; }, 900);
        return;
      }
      const zm = e.target.closest("[data-zoom]");
      if (zm) {
        openLightbox(zm.dataset.zoom, zm.dataset.cap || "");
      }
    });

    document.getElementById("closeLightboxBtn").addEventListener("click", closeLightbox);
    document.getElementById("lightboxModal").addEventListener("click", e => {
      if (e.target.id === "lightboxModal") closeLightbox();
    });
    document.addEventListener("keydown", e => { if (e.key === "Escape") closeLightbox(); });
  }

  function openLightbox(src, cap) {
    document.getElementById("lightboxImg").src = src;
    document.getElementById("lightboxCap").textContent = cap;
    document.getElementById("lightboxModal").classList.add("open");
  }

  function closeLightbox() {
    document.getElementById("lightboxModal").classList.remove("open");
  }

  function tick(now) {
    stepEngine(now);
    renderSelectedUi(document.getElementById("heroUiCanvas"), app.ui, now);
    renderSelectedUi(document.getElementById("labUiCanvas"), app.labUi, now);
    requestAnimationFrame(tick);
  }

  buildModels();
  buildMatrix();
  buildBrandKits();
  bindEvents();
  updateConfiguratorUI();
  document.getElementById("labJsonStrip").textContent = app.streamFull;
  requestAnimationFrame(tick);
})();
