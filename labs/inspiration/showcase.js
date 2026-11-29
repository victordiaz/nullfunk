(() => {
  "use strict";

  /* ═══════════════════════════════════════════════════════════
     1. DATA CATALOG
     ═══════════════════════════════════════════════════════════ */

  const DEVICES = [
    {
      id: "dev-01",
      code: "DEV-01",
      title: "Brushed Monolith",
      img: "variations/device-01-brushed-monolith.jpg",
      desc: "Thick CNC-milled brushed stainless steel angled desktop slab with exposed hex corner screws, wide recessed amber OLED, 6 color-coded tactile keycaps, and twin knurled encoders (anodized black + raw chrome).",
      specs: ["CNC 304 Steel", "6 Color Keycaps", "2 Knurled Encoders", "Recessed OLED"],
      refs: ["device/brushed-steel-tablet-vinyl-ui.png", "device/te-op-1.png"]
    },
    {
      id: "dev-02",
      code: "DEV-02",
      title: "Neural Cassette Deck",
      img: "variations/device-02-cassette-deck.jpg",
      desc: "Pocket anodized aluminum Walkman form factor where a translucent smoked-amber 'NF-01 // AI-DJ' neural cartridge protrudes from the top slot, paired with a motorized spinning tape-reel jog wheel and tactile slide switches.",
      specs: ["Anodized Aluminum", "Swappable SLM Tape", "Motorized Jog Wheel", "Slide Switches"],
      refs: ["device/toshiba-kt-as10-cassette.png", "device/te-tp-7.webp"]
    },
    {
      id: "dev-03",
      code: "DEV-03",
      title: "Field Schematic Handheld",
      img: "variations/device-03-field-schematic.jpg",
      desc: "Rugged vertical survival transceiver machined from weathered bead-blasted titanium with patina edges, twin recessed micro-speakers, brass side thumbwheel, telescoping antenna, and CAD blueprint OLED.",
      specs: ["Weathered Titanium", "Brass Thumbwheel", "Telescoping Antenna", "Blueprint OLED"],
      refs: ["device/brushed-metal-handheld-schematic-screen.jpg", "device/te-op-xy.webp"]
    },
    {
      id: "dev-04",
      code: "DEV-04",
      title: "Orange Bunker Field Box",
      img: "variations/device-04-orange-bunker.jpg",
      desc: "Bent sheet-metal portable synth-radio in safety orange and charcoal powder-coat with folded steel carry handle, 4×4 silicone step/stem matrix with LED pips, and 4 color-coded rotary pots.",
      specs: ["Bent Sheet Metal", "4×4 Step Matrix", "Carry Bail", "4 Color Pots"],
      refs: ["device/te-ep-133.webp", "device/te-computer-1.webp"]
    },
    {
      id: "dev-05",
      code: "DEV-05",
      title: "Modular Solar Field Rig",
      img: "variations/device-05-modular-field-rig.jpg",
      desc: "Two-piece magnetic field system: slim aluminum controller with miniature color-coded faders linked by a coiled orange braided patch cable to a brushed speaker block with integrated top solar trickle-charge cells.",
      specs: ["2-Piece Modular", "Micro Faders", "Coiled Patch Cable", "Solar Strip"],
      refs: ["device/te-field-system.webp", "device/te-ob-4.png", "device/te-tx-6.webp"]
    }
  ];

  const PARTNERS = {
    distil: {
      name: "DISTIL LABS",
      role: "OFFLINE SLM · QWEN3.5-0.8B",
      note: "160 tokens · 100% offline local inference",
      accent: "#ff4d00"
    },
    gemini: {
      name: "GEMINI",
      role: "TEACHER DISTILLATION · HYBRID",
      note: "Synthetic mood-to-DSP teacher trajectories",
      accent: "#2ee6d6"
    },
    tavily: {
      name: "TAVILY",
      role: "MUSIC THEORY RESEARCH",
      note: "28-genre modal harmony & voicing corpus",
      accent: "#e5a024"
    },
    aikido: {
      name: "AIKIDO",
      role: "SECURITY AUDIT · #![forbid(unsafe_code)]",
      note: "Clamped untrusted LLM bounds · zero leaks",
      accent: "#14ff00"
    },
    f13: {
      name: "F13",
      role: "INDUSTRIAL & UI VISUALS",
      note: "Hardware schematic & tactile OLED direction",
      accent: "#f2efe9"
    }
  };

  const SCENES = [
    {
      id: "scn-01",
      code: "SCN-01",
      title: "Rama Orange Iso + Floor Callouts",
      img: "variations/scene-01-rama-orange-iso.jpg",
      desc: "Flat saturated safety-orange seamless void. Hand presses a glowing keycap while the ribbed backplate stands behind. Partner & JSON telemetry sit flat in isometric perspective on the orange sweep — zero boxes.",
      specs: ["Flat Orange Sweep", "Isometric Hand", "Perspective Floor Type", "Zero Clutter"],
      refs: ["composition/rama-macropad-hand-orange.jpg"],
      overlayStyle: "iso-orange"
    },
    {
      id: "scn-02",
      code: "SCN-02",
      title: "Media Skin Red + Margin Narration",
      img: "variations/scene-02-media-skin-red.jpg",
      desc: "Stark white gallery void with a monochrome crimson-lit hand holding the NF-01 upright. Partner credits and live DjDirective JSON align along hairline typographic axes in the white negative space.",
      specs: ["Pure White Void", "Crimson Duotone", "Editorial Hairlines", "Poster Framing"],
      refs: ["composition/media-skin-red-hand.png"],
      overlayStyle: "editorial-white"
    },
    {
      id: "scn-03",
      code: "SCN-03",
      title: "Concrete Plinth + Wall Light Projection",
      img: "variations/scene-03-concrete-projection.jpg",
      desc: "Radically minimal bare concrete gallery. The NF-01 sits alone on a raw monolith plinth while partner narration and live JSON are cast directly onto the concrete wall by an architectural light projector.",
      specs: ["Bare Concrete Wall", "Architectural Projection", "Zero Props", "Dieter Rams Gallery"],
      refs: ["device/brushed-steel-tablet-vinyl-ui.png"],
      overlayStyle: "wall-projection"
    },
    {
      id: "scn-04",
      code: "SCN-04",
      title: "Charcoal Floor Grid + Blueprint Plane",
      img: "variations/scene-04-floor-telemetry.jpg",
      desc: "High-angle isometric matte-charcoal studio floor with hairline 10mm grid. Partner credits and live JSON parameters are mapped flat in perspective onto the floor with razor-thin orange leader lines to the chassis.",
      specs: ["Matte Charcoal Grid", "Flat Floor Telemetry", "AR Leader Lines", "Swiss Precision"],
      refs: ["aesthetics/all-star-code-grid-blocks.webp", "device/toshiba-kt-as10-cassette.png"],
      overlayStyle: "floor-blueprint"
    },
    {
      id: "scn-05",
      code: "SCN-05",
      title: "Alabaster Plinth + Volumetric Light-Sheet",
      img: "variations/scene-05-plinth-lightplane.jpg",
      desc: "Pure warm-white gallery void with a single diagonal shadow. Partner credits are subtly engraved into the stone plinth face while a whisper-thin translucent amber JSON light-sheet rises directly from the OLED.",
      specs: ["Travertine Plinth", "Engraved Partners", "Rising Light-Sheet", "Museum Minimal"],
      refs: ["device/brushed-metal-handheld-schematic-screen.jpg"],
      overlayStyle: "plinth-beam"
    }
  ];

  const UI_VARIATIONS = [
    {
      id: "ui-01",
      code: "UI-01",
      title: "SZK Particle Reverb & Cream Dials",
      desc: "Faithful to szk-1992's restraint: pure matte #111211 void with zero bounding boxes, whisper-thin elbow leader lines, teal decay envelope, concentric warm-gold stereo rings with drifting reverb particles, silk-smooth white EQ curve with sky-blue & amber handles, and solid cream knobs with values inside.",
      specs: ["Zero Boxes", "Cream Value Knobs", "Concentric Gold Rings", "Sky/Amber EQ Handles"],
      refs: ["ui/szk-plugin-ui-dark-knobs.gif", "ui/particle-reverb-plugin-ui.gif"]
    },
    {
      id: "ui-02",
      code: "UI-02",
      title: "TX-6 1-Bit Pixel OLED Micro-Tiles",
      desc: "Inspired by Teenage Engineering's TX-6 pixel matrix system: 6 razor-sharp 1-bit monochrome OLED tiles showing a swinging BPM metronome pendulum, spinning dual cassette reels (tape_wear), pixel FLT cut/res dials, dithered REV horizon grid, DLY warp wave, and 7-stem MUTE bars.",
      specs: ["1-Bit Monochrome", "BPM Pendulum", "Spinning TPE Reels", "7-Stem Mute Matrix"],
      refs: ["brand/arena-19810227.png"]
    },
    {
      id: "ui-03",
      code: "UI-03",
      title: "Geex Opposing Curved Arc Dials",
      desc: "Sculptural dark-graphite interface with fine film grain and two massive opposing circular arc wheels lined with radial tick marks. Both arcs physically spin with smooth inertia as the SLM tunes to a new frequency, locking inside a hairline dashed focus lens.",
      specs: ["Opposing Arc Wheels", "Radial Tick Rim", "Dashed Focus Lens", "Inertia Tuning"],
      refs: ["ui/geex-dual-wheel-alarm-picker.gif"]
    },
    {
      id: "ui-04",
      code: "UI-04",
      title: "Outline Cross-Axis Vector Selector",
      desc: "Pure pitch-black 1.5px monoline vector UI: circular index badge, square BPM box, and chamfered octagonal genre tag locked between full-width hairline rails, intersecting a cross-axis horizontal FX & vertical stem icon matrix where only the active center row glows white.",
      specs: ["1.5px Monoline", "Chamfered Tags", "Cross-Axis Icons", "Stepped Dimming"],
      refs: ["ui/outline-wheel-selector.gif"]
    },
    {
      id: "ui-05",
      code: "UI-05",
      title: "Chartreuse Glyph Matrix // Neural Field",
      desc: "Hypnotic sparse matrix of chartreuse-lime (#D6F553) geometric glyphs (circles, diamonds, hexagons, quarter-arcs, pluses, bars) on pitch black. Ripples left-to-right as SLM tokens stream in, then breathes across the 7 audio stems on the beat with quiet bottom-margin telemetry.",
      specs: ["Chartreuse #D6F553", "Geometric Glyphs", "SLM Token Ripple", "Zero Clutter"],
      refs: ["brand/arena-4305393.gif", "ui/szk-plugin-ui-dark-knobs.gif"]
    }
  ];

  const BRANDS = [
    {
      id: "br-01",
      code: "BR-01",
      title: "Earendil Monochrome Poetic Serif",
      desc: "Grainy monochrome film-grain dark horizon with refined italic editorial serif statement ('The airwaves are dead. The radio plays on.'), tiny cobalt-framed crest top-left, and sparse geometric corner glyphs.",
      swatches: ["#141517", "#F4F2EC", "#5AA2FF", "#8C939E"],
      refs: ["brand/earendil-monochrome-serif.png"]
    },
    {
      id: "br-02",
      code: "BR-02",
      title: "01/K Blush & Black Industrial Sleeve",
      desc: "Inspired by the 01/K Alkaline Battery die-line: stark pitch-black paired with pale blush-pink (#F9D8D6), geometric technical display numerals ('NF/01'), bold solid circular dots, and razor-thin hairline dividers.",
      swatches: ["#111112", "#F9D8D6", "#FFFFFF"],
      refs: ["brand/arena-30407099.jpg"]
    },
    {
      id: "br-03",
      code: "BR-03",
      title: "Architectural Monoline + Editorial Serif",
      desc: "Split diptych identity in pale sky-blue (#C8E2F8) and matte charcoal (#121213), pairing precision radiating/intersecting monoline geometric signal diagrams with calm classical editorial serif typography.",
      swatches: ["#C8E2F8", "#121213", "#F2EFE9"],
      refs: ["brand/arena-43233470.png"]
    },
    {
      id: "br-04",
      code: "BR-04",
      title: "Risograph Zine // Coral & Cobalt",
      desc: "Neo-brutalist risograph print language on matte off-white paper: oversized fluorescent coral-orange disc (#FF5A3C), cobalt-blue (#1B4FD8) halftone frequency cutout (94.2), diagonal industrial hatch square, and serial barcodes.",
      swatches: ["#F4F3EF", "#FF5A3C", "#1B4FD8", "#2B2D30"],
      refs: ["brand/arena-5919572.jpg", "brand/halftone-numerals-blue.jpg"]
    },
    {
      id: "br-05",
      code: "BR-05",
      title: "Optical Modular Grid & Chartreuse Matrix",
      desc: "Dark hairline construction grid where NF-01 is constructed from optical-art patterned tiles (stripes, dots, concentric frames) that scramble and lock on click, accented by chartreuse #D6F553 geometric signal glyphs.",
      swatches: ["#0D0E0D", "#D6F553", "#FF6B9E", "#5CC8FF"],
      refs: ["brand/arena-27554008.jpg", "brand/arena-4305393.gif", "brand/isomorphic-labs-grid-numerals.gif"]
    }
  ];

  const SOURCES = [
    { file: "brand/earendil-monochrome-serif.png", label: "brand / earendil-serif" },
    { file: "brand/arena-19810227.png", label: "ui+brand / te-tx6-oled-icons" },
    { file: "brand/arena-30407099.jpg", label: "brand / 01k-blush-packaging" },
    { file: "brand/arena-43233470.png", label: "brand / architectural-monoline-serif" },
    { file: "brand/arena-5919572.jpg", label: "brand / risograph-coral-cobalt" },
    { file: "brand/arena-27554008.jpg", label: "brand / optical-grid-type" },
    { file: "brand/arena-4305393.gif", label: "ui+brand / chartreuse-glyph-matrix" },
    { file: "ui/szk-plugin-ui-dark-knobs.gif", label: "ui / szk-dark-knobs" },
    { file: "ui/particle-reverb-plugin-ui.gif", label: "ui / particle-reverb" },
    { file: "ui/geex-dual-wheel-alarm-picker.gif", label: "ui / geex-dual-wheel" },
    { file: "ui/outline-wheel-selector.gif", label: "ui / outline-wheel" },
    { file: "device/brushed-steel-tablet-vinyl-ui.png", label: "device / brushed-steel-tablet" },
    { file: "device/brushed-metal-handheld-schematic-screen.jpg", label: "device / handheld-schematic" },
    { file: "device/toshiba-kt-as10-cassette.png", label: "device / toshiba-cassette" },
    { file: "device/te-op-1.png", label: "device / te-op-1" },
    { file: "device/te-tp-7.webp", label: "device / te-tp-7" },
    { file: "device/te-ep-133.webp", label: "device / te-ep-133" },
    { file: "device/te-field-system.webp", label: "device / te-field-system" },
    { file: "composition/rama-macropad-hand-orange.jpg", label: "composition / rama-orange" },
    { file: "composition/media-skin-red-hand.png", label: "composition / media-skin-red" },
    { file: "aesthetics/all-star-code-grid-blocks.webp", label: "aesthetics / code-grid-blocks" },
    { file: "aesthetics/grafana-motion-color-blocks.gif", label: "aesthetics / grafana-blocks" },
    { file: "brand/never-settle-kinetic-type.gif", label: "brand / never-settle" },
    { file: "brand/halftone-numerals-blue.jpg", label: "brand / halftone-blue" },
    { file: "brand/isomorphic-labs-grid-numerals.gif", label: "brand / isomorphic-numerals" },
    { file: "brand/tomorrow-is-nice-pixel-sticker.png", label: "brand / pixel-sticker" }
  ];

  /* ═══════════════════════════════════════════════════════════
     2. SIMULATED SLM DjDirective ENGINE
     ═══════════════════════════════════════════════════════════ */

  const PRESET_DIRECTIVES = {
    "spicy berlin": {
      station_name: "BUNKER 04 // BERLIN DUST",
      dj_log: "Dust storm clearing over Sector 4. Locking 132 BPM hypnotic techno, opening filter sweep.",
      genre: "berlin-techno",
      frequency_mhz: 94.2,
      bpm: 132,
      key: "F minor",
      energy: 0.82,
      mutation_rate: 0.45,
      filter_mode: "low_pass",
      filter_cutoff: 4200.0,
      filter_resonance: 0.38,
      radio_static: 0.12,
      tape_wear: 0.24,
      delay_mix: 0.38,
      reverb_mix: 0.32,
      transition_bars: 4,
      muted_roles: ["pad"]
    },
    "velvet rust": {
      station_name: "SECTOR 09 // VELVET RUST",
      dj_log: "Amber haze across the rail yards. Dropping into warm dusty lofi chords and worn tape hiss.",
      genre: "lofi-hiphop",
      frequency_mhz: 88.6,
      bpm: 82,
      key: "D minor",
      energy: 0.44,
      mutation_rate: 0.28,
      filter_mode: "low_pass",
      filter_cutoff: 1850.0,
      filter_resonance: 0.22,
      radio_static: 0.34,
      tape_wear: 0.68,
      delay_mix: 0.25,
      reverb_mix: 0.56,
      transition_bars: 4,
      muted_roles: ["arp", "dub-stab"]
    },
    "foggy pine": {
      station_name: "TOWER 12 // NORTHERN DRIFT",
      dj_log: "Ionosphere quiet. Letting slow glacial pads and distant harmonic bells breathe through the fog.",
      genre: "ambient",
      frequency_mhz: 103.4,
      bpm: 66,
      key: "C major",
      energy: 0.26,
      mutation_rate: 0.18,
      filter_mode: "low_pass",
      filter_cutoff: 2400.0,
      filter_resonance: 0.15,
      radio_static: 0.19,
      tape_wear: 0.42,
      delay_mix: 0.52,
      reverb_mix: 0.84,
      transition_bars: 8,
      muted_roles: ["drums", "bass", "dub-stab"]
    },
    "acid rain": {
      station_name: "SUB-LEVEL 07 // 303 RAIN",
      dj_log: "Copper rain on concrete skylights. Pushing resonant 303 ladder filter and crisp 909 hats.",
      genre: "acid-house",
      frequency_mhz: 97.8,
      bpm: 126,
      key: "A minor",
      energy: 0.88,
      mutation_rate: 0.64,
      filter_mode: "band_pass",
      filter_cutoff: 3100.0,
      filter_resonance: 0.78,
      radio_static: 0.16,
      tape_wear: 0.22,
      delay_mix: 0.44,
      reverb_mix: 0.28,
      transition_bars: 2,
      muted_roles: ["chords"]
    },
    "midnight dub": {
      station_name: "RELAY 02 // ECHO CHAMBERS",
      dj_log: "Midnight static on the shortwave. Feeding dub chords deep into the RE-201 tape feedback loop.",
      genre: "dub-techno",
      frequency_mhz: 101.8,
      bpm: 118,
      key: "G minor",
      energy: 0.61,
      mutation_rate: 0.36,
      filter_mode: "low_pass",
      filter_cutoff: 1620.0,
      filter_resonance: 0.48,
      radio_static: 0.28,
      tape_wear: 0.55,
      delay_mix: 0.78,
      reverb_mix: 0.72,
      transition_bars: 4,
      muted_roles: ["lead", "arp"]
    },
    "solar jazz": {
      station_name: "ROOFTOP 05 // SOLAR CHARGE",
      dj_log: "Batteries at 92 percent under pale sun. Walking upright bass and warm Rhodes voicings.",
      genre: "jazz",
      frequency_mhz: 91.5,
      bpm: 108,
      key: "Eb major",
      energy: 0.54,
      mutation_rate: 0.52,
      filter_mode: "low_pass",
      filter_cutoff: 6800.0,
      filter_resonance: 0.14,
      radio_static: 0.08,
      tape_wear: 0.31,
      delay_mix: 0.18,
      reverb_mix: 0.46,
      transition_bars: 4,
      muted_roles: ["dub-stab", "arp"]
    }
  };

  const ALL_ROLES = ["drums", "bass", "chords", "pad", "arp", "lead", "dub-stab"];
  const GENRES = [
    "berlin-techno", "acid-house", "melodic-techno", "dub-techno",
    "lofi-hiphop", "jazz", "drum-and-bass", "synthwave", "ambient"
  ];

  function hashString(str) {
    let h = 2166136261;
    for (let i = 0; i < str.length; i++) {
      h ^= str.charCodeAt(i);
      h = Math.imul(h, 16777619);
    }
    return Math.abs(h);
  }

  function synthesizeDirectiveFromPrompt(prompt) {
    const clean = (prompt || "").trim().toLowerCase();
    if (PRESET_DIRECTIVES[clean]) {
      return structuredClone(PRESET_DIRECTIVES[clean]);
    }
    const h = hashString(clean || "nullfunk");
    const genre = GENRES[h % GENRES.length];
    const freq = +(87.5 + ((h % 205) / 10)).toFixed(1);
    const bpm = 72 + (h % 98);
    const keys = ["F minor", "D minor", "A minor", "G minor", "C major", "Eb major"];
    const fModes = ["low_pass", "band_pass", "high_pass", "notch"];
    const energy = +((0.28 + ((h % 68) / 100))).toFixed(2);
    const muted = ALL_ROLES.filter((_, idx) => ((h >> idx) & 3) === 0).slice(0, 2);
    return {
      station_name: `SECTOR ${String(1 + (h % 19)).padStart(2, "0")} // ${(clean || "SIGNAL").toUpperCase().slice(0, 18)}`,
      dj_log: `Tuning "${clean || "open static"}" into ${genre}. Adjusting filter sweep and tape saturation.`,
      genre,
      frequency_mhz: Math.min(108.0, Math.max(87.5, freq)),
      bpm,
      key: keys[h % keys.length],
      energy,
      mutation_rate: +(0.2 + ((h % 55) / 100)).toFixed(2),
      filter_mode: fModes[h % fModes.length],
      filter_cutoff: Math.round(450 + ((h % 90) * 110)),
      filter_resonance: +(0.12 + ((h % 68) / 100)).toFixed(2),
      radio_static: +(0.08 + ((h % 35) / 100)).toFixed(2),
      tape_wear: +(0.15 + ((h % 60) / 100)).toFixed(2),
      delay_mix: +(0.18 + ((h % 62) / 100)).toFixed(2),
      reverb_mix: +(0.22 + ((h % 65) / 100)).toFixed(2),
      transition_bars: [2, 4, 4, 8][h % 4],
      muted_roles: muted
    };
  }

  const state = {
    current: structuredClone(PRESET_DIRECTIVES["spicy berlin"]),
    target: structuredClone(PRESET_DIRECTIVES["spicy berlin"]),
    display: structuredClone(PRESET_DIRECTIVES["spicy berlin"]),
    history: [
      structuredClone(PRESET_DIRECTIVES["midnight dub"]),
      structuredClone(PRESET_DIRECTIVES["velvet rust"]),
      structuredClone(PRESET_DIRECTIVES["spicy berlin"])
    ],
    phase: "LOCKED", // "SAMPLING" | "MORPHING" | "LOCKED"
    phaseStart: performance.now(),
    streamJsonFull: "",
    streamChars: 0,
    streamFieldsDone: new Set(),
    recentField: "filter_cutoff",
    morphProgress: 1,
    activePartner: "distil",
    diegeticOn: true,
    autoDj: false,
    autoDjTimer: null,
    picks: { device: {}, scene: {}, ui: {}, brand: {} }
  };

  const PICKS_STORAGE_KEY = "nullfunk_nf01_direction_picks_v1";
  try {
    const saved = JSON.parse(localStorage.getItem(PICKS_STORAGE_KEY) || "null");
    if (saved && typeof saved === "object") {
      for (const k of ["device", "scene", "ui", "brand"]) {
        if (saved[k] && typeof saved[k] === "object") state.picks[k] = saved[k];
      }
    }
  } catch (_) {}

  function savePicks() {
    try {
      localStorage.setItem(PICKS_STORAGE_KEY, JSON.stringify(state.picks));
    } catch (_) {}
  }

  state.streamJsonFull = JSON.stringify(state.current, null, 2);
  state.streamChars = state.streamJsonFull.length;

  function triggerGeneration(vibeText) {
    const next = synthesizeDirectiveFromPrompt(vibeText);
    state.current = structuredClone(state.display);
    state.target = next;
    state.phase = "SAMPLING";
    state.phaseStart = performance.now();
    state.streamJsonFull = JSON.stringify(next, null, 2);
    state.streamChars = 0;
    state.streamFieldsDone = new Set();
    state.morphProgress = 0;
    state.history.push(structuredClone(next));
    if (state.history.length > 6) state.history.shift();
    updateSlmHud();
    renderSceneOverlays();
  }

  function lerp(a, b, t) {
    return a + (b - a) * t;
  }

  function stepEngine(now) {
    const elapsed = now - state.phaseStart;

    if (state.phase === "SAMPLING") {
      // ~1.45s realistic local SLM token stream
      const dur = 1450;
      const frac = Math.min(1, elapsed / dur);
      state.streamChars = Math.floor(frac * state.streamJsonFull.length);
      const visible = state.streamJsonFull.slice(0, state.streamChars);
      const keys = Object.keys(state.target);
      for (const k of keys) {
        if (visible.includes(`"${k}"`) && !state.streamFieldsDone.has(k)) {
          state.streamFieldsDone.add(k);
          state.recentField = k;
        }
      }
      renderJsonStream(visible);
      if (frac >= 1) {
        state.phase = "MORPHING";
        state.phaseStart = now;
        updateSlmHud();
      }
    } else if (state.phase === "MORPHING") {
      const morphDur = 1900;
      const t = Math.min(1, elapsed / morphDur);
      const ease = 1 - Math.pow(1 - t, 3);
      state.morphProgress = ease;
      const numFields = [
        "frequency_mhz", "bpm", "energy", "mutation_rate",
        "filter_cutoff", "filter_resonance", "radio_static",
        "tape_wear", "delay_mix", "reverb_mix"
      ];
      for (const f of numFields) {
        state.display[f] = lerp(state.current[f], state.target[f], ease);
      }
      state.display.genre = state.target.genre;
      state.display.key = state.target.key;
      state.display.filter_mode = state.target.filter_mode;
      state.display.station_name = state.target.station_name;
      state.display.dj_log = state.target.dj_log;
      state.display.transition_bars = state.target.transition_bars;
      state.display.muted_roles = state.target.muted_roles;

      if (t >= 1) {
        state.phase = "LOCKED";
        state.display = structuredClone(state.target);
        updateSlmHud();
        renderSceneOverlays();
      }
    }
  }

  function highlightJson(str) {
    return str
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/"([^"]+)":/g, '<span class="json-key">"$1"</span>:')
      .replace(/: "([^"]*)"/g, ': <span class="json-str">"$1"</span>')
      .replace(/: (-?\d+(?:\.\d+)?)/g, ': <span class="json-num">$1</span>');
  }

  function renderJsonStream(text) {
    const el = document.getElementById("jsonStreamBox");
    if (!el) return;
    const cursor = state.phase === "SAMPLING" ? "▌" : "";
    el.innerHTML = highlightJson(text) + cursor;
  }

  function updateSlmHud() {
    const pill = document.getElementById("slmPhasePill");
    const txt = document.getElementById("slmPhaseText");
    const meta = document.getElementById("slmMeta");
    if (!pill || !txt || !meta) return;

    pill.classList.remove("sampling", "morphing");
    if (state.phase === "SAMPLING") {
      pill.classList.add("sampling");
      txt.textContent = "SLM SAMPLING · QWEN3.5-0.8B";
    } else if (state.phase === "MORPHING") {
      pill.classList.add("morphing");
      txt.textContent = `MORPHING · ${state.target.transition_bars} BARS`;
    } else {
      txt.textContent = "LOCKED · PLAYING";
    }

    const d = state.target;
    meta.innerHTML = `<strong>${d.frequency_mhz.toFixed(1)} MHz</strong> · ${d.genre} · <strong>${Math.round(d.bpm)} BPM</strong> · ${d.key} · cutoff ${Math.round(d.filter_cutoff)} Hz`;
  }

  /* ═══════════════════════════════════════════════════════════
     3. BUILD DOM SECTIONS
     ═══════════════════════════════════════════════════════════ */

  function makeRefThumbs(refs) {
    return refs.map(r => `<img class="ref-thumb" src="${r}" alt="${r}" title="Inspiration: ${r}" data-zoom="${r}" data-cap="Source: labs/inspiration/${r}" />`).join("");
  }

  function renderDevices() {
    const grid = document.getElementById("deviceGrid");
    grid.innerHTML = DEVICES.map(d => `
      <article class="var-card" data-category="device" data-id="${d.id}">
        <div class="card-media" data-zoom="${d.img}" data-cap="${d.code} — ${d.title}">
          <img src="${d.img}" alt="${d.title}" loading="lazy" />
          <span class="card-tag">${d.code}</span>
        </div>
        <div class="card-body">
          <div class="card-title-row">
            <h3 class="card-title">${d.title}</h3>
          </div>
          <p class="card-desc">${d.desc}</p>
          <div class="spec-row">${d.specs.map(s => `<span class="spec-chip">${s}</span>`).join("")}</div>
          <div class="card-footer">
            <div class="ref-thumbs"><span class="ref-label">REF</span>${makeRefThumbs(d.refs)}</div>
            <button class="pick-btn" data-pick="device:${d.id}:${d.code} ${d.title}" type="button">PICK DIRECTION</button>
          </div>
        </div>
      </article>
    `).join("");
  }

  function buildSceneSvg(scn) {
    const p = PARTNERS[state.activePartner];
    const d = state.target;
    const jsonLine = `{"genre":"${d.genre}","bpm":${Math.round(d.bpm)},"cutoff":${Math.round(d.filter_cutoff)}}`;

    if (scn.overlayStyle === "iso-orange") {
      return `
        <svg class="scene-diegetic ${state.diegeticOn ? "" : "hidden"}" viewBox="0 0 800 500" preserveAspectRatio="xMidYMid slice">
          <g opacity="0.92">
            <line x1="510" y1="295" x2="640" y2="365" stroke="#111" stroke-width="1.2" stroke-dasharray="3 3" />
            <circle cx="510" cy="295" r="3.5" fill="#111" />
            <g transform="translate(495, 392) skewX(-28) rotate(-14)">
              <text x="0" y="0" fill="#111" font-family="JetBrains Mono, monospace" font-size="13" font-weight="800" letter-spacing="2">${p.name} // ${p.role}</text>
              <text x="0" y="18" fill="#111" opacity="0.78" font-family="JetBrains Mono, monospace" font-size="11">${jsonLine}</text>
            </g>
          </g>
        </svg>`;
    }

    if (scn.overlayStyle === "editorial-white") {
      return `
        <svg class="scene-diegetic ${state.diegeticOn ? "" : "hidden"}" viewBox="0 0 800 500" preserveAspectRatio="xMidYMid slice">
          <line x1="48" y1="54" x2="275" y2="54" stroke="#d9261c" stroke-width="1" opacity="0.7" />
          <text x="48" y="44" fill="#111" font-family="JetBrains Mono, monospace" font-size="12" font-weight="800" letter-spacing="2">${p.name}</text>
          <text x="48" y="72" fill="#444" font-family="JetBrains Mono, monospace" font-size="10">${p.role}</text>
          <text x="48" y="90" fill="#d9261c" font-family="JetBrains Mono, monospace" font-size="10">${p.note}</text>
          <line x1="530" y1="420" x2="755" y2="420" stroke="#111" stroke-width="1" opacity="0.35" />
          <text x="530" y="438" fill="#111" font-family="JetBrains Mono, monospace" font-size="10" opacity="0.8">freq: ${d.frequency_mhz.toFixed(1)} MHz · ${d.key}</text>
          <text x="530" y="454" fill="#d9261c" font-family="JetBrains Mono, monospace" font-size="10">cutoff: ${Math.round(d.filter_cutoff)}Hz · energy: ${d.energy.toFixed(2)}</text>
        </svg>`;
    }

    if (scn.overlayStyle === "wall-projection") {
      return `
        <svg class="scene-diegetic ${state.diegeticOn ? "" : "hidden"}" viewBox="0 0 800 500" preserveAspectRatio="xMidYMid slice">
          <defs>
            <filter id="projGlow"><feGaussianBlur stdDeviation="1.5" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
          </defs>
          <g filter="url(#projGlow)" opacity="0.88">
            <text x="400" y="96" text-anchor="middle" fill="#fff4d6" font-family="JetBrains Mono, monospace" font-size="13" font-weight="700" letter-spacing="4">${p.name} · ${p.role}</text>
            <text x="400" y="118" text-anchor="middle" fill="#ffe6a8" opacity="0.85" font-family="JetBrains Mono, monospace" font-size="11">${jsonLine}</text>
          </g>
        </svg>`;
    }

    if (scn.overlayStyle === "floor-blueprint") {
      return `
        <svg class="scene-diegetic ${state.diegeticOn ? "" : "hidden"}" viewBox="0 0 800 500" preserveAspectRatio="xMidYMid slice">
          <g transform="translate(88, 108) skewX(26) rotate(-18)" opacity="0.9">
            <line x1="0" y1="14" x2="170" y2="14" stroke="${p.accent}" stroke-width="1" />
            <text x="0" y="8" fill="${p.accent}" font-family="JetBrains Mono, monospace" font-size="12" font-weight="700" letter-spacing="2">${p.name}</text>
            <text x="0" y="30" fill="#e5e7eb" font-family="JetBrains Mono, monospace" font-size="10">${p.role}</text>
            <text x="0" y="45" fill="#9ca3af" font-family="JetBrains Mono, monospace" font-size="10">"bpm": ${Math.round(d.bpm)}, "static": ${d.radio_static.toFixed(2)}</text>
          </g>
        </svg>`;
    }

    return `
      <svg class="scene-diegetic ${state.diegeticOn ? "" : "hidden"}" viewBox="0 0 800 500" preserveAspectRatio="xMidYMid slice">
        <g opacity="0.86">
          <line x1="400" y1="215" x2="545" y2="145" stroke="#e5a024" stroke-width="1" stroke-dasharray="2 3" />
          <circle cx="400" cy="215" r="3" fill="#e5a024" />
          <text x="552" y="142" fill="#4a4033" font-family="JetBrains Mono, monospace" font-size="11" font-weight="700" letter-spacing="1.5">${p.name}</text>
          <text x="552" y="158" fill="#6b5e4d" font-family="JetBrains Mono, monospace" font-size="10">${p.role}</text>
          <text x="552" y="174" fill="#9a6b16" font-family="JetBrains Mono, monospace" font-size="10">${d.frequency_mhz.toFixed(1)} MHz · ${Math.round(d.bpm)} BPM</text>
        </g>
      </svg>`;
  }

  function renderScenes() {
    const grid = document.getElementById("sceneGrid");
    grid.innerHTML = SCENES.map(s => `
      <article class="var-card" data-category="scene" data-id="${s.id}">
        <div class="card-media" data-zoom="${s.img}" data-cap="${s.code} — ${s.title}">
          <img src="${s.img}" alt="${s.title}" loading="lazy" />
          <div class="scene-overlay-slot" data-scene-id="${s.id}">${buildSceneSvg(s)}</div>
          <span class="card-tag">${s.code}</span>
        </div>
        <div class="card-body">
          <div class="card-title-row">
            <h3 class="card-title">${s.title}</h3>
          </div>
          <p class="card-desc">${s.desc}</p>
          <div class="spec-row">${s.specs.map(sp => `<span class="spec-chip">${sp}</span>`).join("")}</div>
          <div class="card-footer">
            <div class="ref-thumbs"><span class="ref-label">REF</span>${makeRefThumbs(s.refs)}</div>
            <button class="pick-btn" data-pick="scene:${s.id}:${s.code} ${s.title}" type="button">PICK DIRECTION</button>
          </div>
        </div>
      </article>
    `).join("");
  }

  function renderSceneOverlays() {
    for (const s of SCENES) {
      const slot = document.querySelector(`.scene-overlay-slot[data-scene-id="${s.id}"]`);
      if (slot) slot.innerHTML = buildSceneSvg(s);
    }
  }

  function renderUiCards() {
    const grid = document.getElementById("uiGrid");
    grid.innerHTML = UI_VARIATIONS.map(u => `
      <article class="ui-card" data-category="ui" data-id="${u.id}">
        <div class="ui-stage">
          <canvas id="canvas-${u.id}"></canvas>
          <span class="ui-badge-float">${u.code} · LIVE 60FPS</span>
        </div>
        <div class="card-body">
          <div class="card-title-row">
            <h3 class="card-title">${u.title}</h3>
          </div>
          <p class="card-desc">${u.desc}</p>
          <div class="spec-row">${u.specs.map(sp => `<span class="spec-chip">${sp}</span>`).join("")}</div>
          <div class="card-footer">
            <div class="ref-thumbs"><span class="ref-label">REF</span>${makeRefThumbs(u.refs)}</div>
            <button class="pick-btn" data-pick="ui:${u.id}:${u.code} ${u.title}" type="button">PICK DIRECTION</button>
          </div>
        </div>
      </article>
    `).join("");
  }

  function renderBrandCards() {
    const grid = document.getElementById("brandGrid");
    grid.innerHTML = BRANDS.map(b => {
      let stageHtml = "";
      if (b.id === "br-01") {
        stageHtml = `
          <div class="b1-earendil" id="brandStage-br-01">
            <div class="b1-earendil-horizon"></div>
            <div class="b1-e-top">
              <span class="b1-crest">▲</span>
              <span>◐ &nbsp; SIGNAL</span>
            </div>
            <div class="b1-serif-center">
              Nullfunk crafts sound for a quiet world.<br/>
              The airwaves are <u>dead</u>, the <u>radio</u> plays on.
            </div>
            <div class="b1-e-bot">
              <span>NULLFUNK NF-01</span>
              <span style="letter-spacing:0.25em;">▛ ▚ ▙</span>
            </div>
          </div>`;
      } else if (b.id === "br-02") {
        stageHtml = `
          <div class="b2-pack" id="brandStage-br-02">
            <div class="b2-pack-top">
              <span>NF/01 · AUTONOMOUS RADIO-SYNTH</span>
              <span>94.2 MHz</span>
            </div>
            <div class="b2-pack-mid">
              <div class="b2-pack-big">NF/01</div>
              <div class="b2-pack-dot"></div>
            </div>
            <div class="b2-pack-bot">
              <span>NULLFUNK<br/>OFFLINE NEURAL ENGINE</span>
              <span style="font-size:20px; font-weight:800;">AA</span>
            </div>
          </div>`;
      } else if (b.id === "br-03") {
        stageHtml = `
          <div class="b3-arch" id="brandStage-br-03">
            <div class="b3-panel b3-panel-light">
              <svg viewBox="0 0 180 150" fill="none" stroke="#111214" stroke-width="1.6">
                <rect x="42" y="24" width="96" height="96" transform="rotate(45 90 72)" />
                <rect x="52" y="34" width="76" height="76" />
                <rect x="66" y="48" width="48" height="48" transform="rotate(45 90 72)" />
                <circle cx="90" cy="72" r="2.8" fill="#111214" />
              </svg>
              <div class="b3-serif-head">Nullfunk<br/>NF-01</div>
            </div>
            <div class="b3-panel b3-panel-dark">
              <svg viewBox="0 0 180 150" fill="none" stroke="#f2efe9" stroke-width="1.5">
                <circle cx="90" cy="48" r="28" />
                <circle cx="112" cy="60" r="28" />
                <circle cx="112" cy="84" r="28" />
                <circle cx="90" cy="96" r="28" />
                <circle cx="68" cy="84" r="28" />
                <circle cx="68" cy="60" r="28" />
              </svg>
              <div class="b3-serif-head">The radio<br/>plays on</div>
            </div>
          </div>`;
      } else if (b.id === "br-04") {
        stageHtml = `<div class="b4-riso"><canvas id="brandCanvas-br-04"></canvas></div>`;
      } else if (b.id === "br-05") {
        stageHtml = `<div class="b5-opt"><canvas id="brandCanvas-br-05"></canvas></div>`;
      }

      const swatches = b.swatches.map(hex =>
        `<button class="swatch" data-copy-hex="${hex}" type="button"><span class="swatch-dot" style="background:${hex}"></span>${hex}</button>`
      ).join("");

      return `
        <article class="brand-card" data-category="brand" data-id="${b.id}">
          <div class="brand-stage" data-replay-brand="${b.id}">
            ${stageHtml}
            <button class="brand-replay" data-replay-brand="${b.id}" type="button">↻ REPLAY SIGNAL</button>
          </div>
          <div class="card-body">
            <div class="card-title-row">
              <h3 class="card-title">${b.code} — ${b.title}</h3>
            </div>
            <p class="card-desc">${b.desc}</p>
            <div class="swatch-row">${swatches}</div>
            <div class="card-footer">
              <div class="ref-thumbs"><span class="ref-label">REF</span>${makeRefThumbs(b.refs)}</div>
              <button class="pick-btn" data-pick="brand:${b.id}:${b.code} ${b.title}" type="button">PICK DIRECTION</button>
            </div>
          </div>
        </article>
      `;
    }).join("");
  }

  function renderSources() {
    const grid = document.getElementById("sourceGrid");
    grid.innerHTML = SOURCES.map(s => `
      <div class="source-item" data-zoom="${s.file}" data-cap="labs/inspiration/${s.file}">
        <img src="${s.file}" alt="${s.label}" loading="lazy" />
        <div class="source-cap">${s.label}</div>
      </div>
    `).join("");
  }

  /* ═══════════════════════════════════════════════════════════
     4. LIVE 60FPS UI RENDERERS (5 VARIATIONS)
     ═══════════════════════════════════════════════════════════ */

  function setupCanvas(id) {
    const canvas = document.getElementById(id);
    if (!canvas) return null;
    const rect = canvas.getBoundingClientRect();
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const w = Math.max(300, Math.floor(rect.width));
    const h = Math.max(200, Math.floor(rect.height));
    if (canvas.width !== w * dpr || canvas.height !== h * dpr) {
      canvas.width = w * dpr;
      canvas.height = h * dpr;
    }
    const ctx = canvas.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    return { ctx, w, h };
  }

  // ── UI-01: SZK Particle Reverb & Cream Knobs (zero boxes!) ──
  function drawSzkKnob(ctx, cx, cy, r, val, label, displayStr) {
    const startA = Math.PI * 0.72;
    const endA = Math.PI * 2.28;
    const valA = startA + (endA - startA) * Math.max(0, Math.min(1, val));

    // Label above left
    ctx.fillStyle = "#7a7e82";
    ctx.font = "500 11px 'Inter', sans-serif";
    ctx.textAlign = "left";
    ctx.fillText(label, cx - r - 6, cy - r - 10);

    // Subtle dark outer track
    ctx.beginPath();
    ctx.arc(cx, cy, r + 5, startA, endA);
    ctx.strokeStyle = "#26282a";
    ctx.lineWidth = 2.6;
    ctx.lineCap = "round";
    ctx.stroke();

    // Sky-cyan progress arc
    ctx.beginPath();
    ctx.arc(cx, cy, r + 5, startA, valA);
    ctx.strokeStyle = "#5cc8ff";
    ctx.lineWidth = 2.6;
    ctx.lineCap = "round";
    ctx.stroke();

    // Solid cream circular face
    ctx.beginPath();
    ctx.arc(cx, cy, r, 0, Math.PI * 2);
    ctx.fillStyle = "#f4f2e8";
    ctx.fill();

    // Rim pointer tab sticking out
    ctx.save();
    ctx.translate(cx, cy);
    ctx.rotate(valA);
    ctx.fillStyle = "#f4f2e8";
    ctx.fillRect(r - 4, -2.5, 9, 5);
    ctx.restore();

    // Centered crisp dark value INSIDE the cream knob
    ctx.fillStyle = "#111211";
    ctx.font = "600 10.5px 'Inter', sans-serif";
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.fillText(displayStr, cx, cy + 0.5);
    ctx.textAlign = "left";
    ctx.textBaseline = "alphabetic";
  }

  function drawUi01(now) {
    const c = setupCanvas("canvas-ui-01");
    if (!c) return;
    const { ctx, w, h } = c;
    const d = state.display;
    const t = now * 0.001;
    const beat = t * (d.bpm / 60);
    const pulse = Math.pow(1 - (beat % 1), 3) * d.energy;

    // Pure matte #111211 void — NO boxes, NO background grid
    ctx.fillStyle = "#111211";
    ctx.fillRect(0, 0, w, h);

    // Subtle corner status dot (top-left)
    ctx.fillStyle = state.phase === "SAMPLING" ? "#e6a845" : "#2f3234";
    ctx.beginPath();
    ctx.arc(24, 24, 3.5, 0, Math.PI * 2);
    ctx.fill();

    // ── Top-left: Teal decay envelope curve + teal % readouts ──
    const ex = 34, ey = 54, ew = 56, eh = 44;
    ctx.beginPath();
    ctx.moveTo(ex, ey + eh);
    ctx.quadraticCurveTo(ex + 6, ey - 8, ex + 12, ey + eh * 0.45);
    ctx.quadraticCurveTo(ex + 22, ey + eh - 3, ex + ew, ey + eh);
    const eGrad = ctx.createLinearGradient(ex, ey, ex, ey + eh);
    eGrad.addColorStop(0, "rgba(74, 210, 184, 0.25)");
    eGrad.addColorStop(1, "rgba(74, 210, 184, 0.0)");
    ctx.fillStyle = eGrad;
    ctx.fill();
    ctx.strokeStyle = "#4ad2b8";
    ctx.lineWidth = 2;
    ctx.stroke();

    ctx.fillStyle = "#4ad2b8";
    ctx.font = "500 15px 'Inter', sans-serif";
    ctx.fillText(`${(d.energy * 100).toFixed(1)} %`, ex, ey + eh + 28);
    ctx.fillStyle = "rgba(74, 210, 184, 0.72)";
    ctx.fillText(`${(d.mutation_rate * 100).toFixed(1)} %`, ex, ey + eh + 50);
    ctx.fillStyle = "#4ad2b8";
    ctx.fillText(`${(d.reverb_mix * 100).toFixed(1)} %`, ex, h - 68);

    // ── Mid-left: Concentric warm-gold stereo rings + teal L/R bar + floating particles ──
    const rcx = w * 0.30, rcy = h * 0.56;
    const maxR = 40;
    for (let i = 1; i <= 10; i++) {
      const rr = (i / 10) * maxR;
      const alpha = (0.14 + (i / 10) * 0.65) * (0.75 + 0.25 * Math.sin(t * 2.4 - i * 0.5));
      ctx.beginPath();
      ctx.arc(rcx, rcy, rr, 0, Math.PI * 2);
      ctx.strokeStyle = `rgba(217, 181, 111, ${alpha.toFixed(2)})`;
      ctx.lineWidth = 1.25;
      ctx.stroke();
    }

    // Crisp teal L [=======] R stereo bar bisecting rings
    const barW = 92 * (0.45 + d.reverb_mix * 0.55);
    ctx.strokeStyle = "#4ad2b8";
    ctx.lineWidth = 1.6;
    ctx.strokeRect(rcx - barW / 2, rcy - 4, barW, 8);
    ctx.fillStyle = "#4ad2b8";
    ctx.font = "600 12px 'Inter', sans-serif";
    ctx.fillText("L", rcx - barW / 2 - 14, rcy + 4);
    ctx.fillText("R", rcx + barW / 2 + 6, rcy + 4);

    // Floating reverb particle bubbles rising above rings
    const pCount = 9;
    for (let i = 0; i < pCount; i++) {
      const cycle = ((t * (0.35 + d.energy * 0.4) + i * 0.14) % 1);
      const px = rcx - 22 + Math.sin(i * 2.1 + t) * 18;
      const py = rcy - 46 - cycle * 74;
      const pr = 2.5 + (i % 3) * 2.2;
      ctx.beginPath();
      ctx.arc(px, py, pr, 0, Math.PI * 2);
      ctx.strokeStyle = cycle < 0.6 ? `rgba(244, 242, 232, ${(1 - cycle) * 0.85})` : "rgba(90,94,98,0.45)";
      ctx.lineWidth = 1.3;
      ctx.stroke();
    }

    // Elbow leader line from rings to % readout
    ctx.strokeStyle = "#45484c";
    ctx.lineWidth = 1.1;
    ctx.beginPath();
    ctx.moveTo(rcx + 22, rcy - 34);
    ctx.lineTo(rcx + 48, rcy - 78);
    ctx.lineTo(rcx + 62, rcy - 78);
    ctx.stroke();
    ctx.beginPath();
    ctx.arc(rcx + 74, rcy - 78, 5, 0, Math.PI * 2);
    ctx.strokeStyle = "#f4f2e8";
    ctx.lineWidth = 1.4;
    ctx.stroke();
    ctx.fillStyle = "#f4f2e8";
    ctx.font = "500 15px 'Inter', sans-serif";
    ctx.fillText(`${(d.radio_static * 100).toFixed(1)} %`, rcx + 88, rcy - 73);

    // Top particle readouts (matching particle-reverb-plugin-ui.gif)
    ctx.fillStyle = "#f4f2e8";
    ctx.font = "500 15px 'Inter', sans-serif";
    ctx.fillText(`○  ${(d.tape_wear * 100).toFixed(1)} %`, w * 0.20, 68);
    ctx.fillText(`◎  ${d.frequency_mhz.toFixed(1)} MHz`, w * 0.44, 68);

    // Pitch / BPM gold micro-table bottom-left
    ctx.fillStyle = "#d9b56f";
    ctx.font = "500 12px 'Inter', sans-serif";
    ctx.fillText("bpm", w * 0.21, h - 46);
    ctx.fillText("key", w * 0.21, h - 24);
    ctx.font = "600 13px 'Inter', sans-serif";
    ctx.fillText(`${Math.round(d.bpm)}`, w * 0.29, h - 46);
    ctx.fillStyle = "rgba(217,181,111,0.75)";
    ctx.fillText(d.key, w * 0.29, h - 24);

    // ── Bottom-center: Silk-smooth white EQ curve over soft FFT mountain ──
    const fx = w * 0.45, fy = h * 0.48, fw = w * 0.30, fh = 96;
    const normCut = Math.min(0.92, Math.max(0.18, (Math.log(d.filter_cutoff) - Math.log(80)) / (Math.log(18000) - Math.log(80))));

    // Soft dark-grey FFT silhouette
    ctx.beginPath();
    ctx.moveTo(fx, fy + fh);
    for (let i = 0; i <= 48; i++) {
      const u = i / 48;
      const spec = (0.18 + 0.42 * Math.sin(u * Math.PI) * (0.6 + 0.4 * Math.abs(Math.sin(t * 3 + i * 0.6))) + pulse * 0.2) * (u < normCut ? 1 : 0.25);
      ctx.lineTo(fx + u * fw, fy + fh - spec * fh * 0.78);
    }
    ctx.lineTo(fx + fw, fy + fh);
    ctx.closePath();
    const sGrad = ctx.createLinearGradient(fx, fy, fx, fy + fh);
    sGrad.addColorStop(0, "rgba(255,255,255,0.14)");
    sGrad.addColorStop(1, "rgba(255,255,255,0.02)");
    ctx.fillStyle = sGrad;
    ctx.fill();

    // Smooth white filter curve
    ctx.beginPath();
    for (let i = 0; i <= 60; i++) {
      const u = i / 60;
      const lowRoll = Math.min(1, u / 0.28);
      const hiRoll = u > normCut ? Math.max(0, 1 - Math.pow((u - normCut) / 0.14, 2)) : 1;
      const resBump = d.filter_resonance * 0.22 * Math.exp(-Math.pow((u - normCut) * 14, 2));
      const y = fy + fh - Math.min(1.04, (lowRoll * hiRoll * 0.78 + resBump)) * fh;
      const x = fx + u * fw;
      if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    }
    ctx.strokeStyle = "#f4f2e8";
    ctx.lineWidth = 1.8;
    ctx.stroke();

    // Solid sky-blue low-cut dot + hollow amber high-cut ring
    const hiX = fx + normCut * fw;
    const hiY = fy + fh - (0.78 + d.filter_resonance * 0.22) * fh;
    ctx.beginPath();
    ctx.arc(fx + fw * 0.12, fy + fh * 0.64, 6.5, 0, Math.PI * 2);
    ctx.fillStyle = "#5cc8ff";
    ctx.fill();

    ctx.beginPath();
    ctx.arc(hiX, Math.max(fy + 8, hiY), 7, 0, Math.PI * 2);
    ctx.strokeStyle = "#e6a845";
    ctx.lineWidth = 2;
    ctx.stroke();

    // 3 tiny tick marks under EQ
    ctx.strokeStyle = "#3a3d40";
    ctx.lineWidth = 1.5;
    for (let m = 1; m <= 3; m++) {
      const mx = fx + (fw * m) / 4;
      ctx.beginPath(); ctx.moveTo(mx, fy + fh + 6); ctx.lineTo(mx, fy + fh + 12); ctx.stroke();
    }

    // Sky-blue & amber Hz readouts underneath
    ctx.fillStyle = "#5cc8ff";
    ctx.font = "500 13px 'Inter', sans-serif";
    ctx.fillText("48.0 Hz", fx + 2, h - 46);
    ctx.fillStyle = "#e6a845";
    const cutStr = d.filter_cutoff >= 1000 ? `${(d.filter_cutoff / 1000).toFixed(1)} kHz` : `${Math.round(d.filter_cutoff)} Hz`;
    ctx.fillText(cutStr, fx + fw * 0.56, h - 46);

    ctx.fillStyle = state.phase === "SAMPLING" ? "#e6a845" : "#6b7076";
    ctx.font = "500 11px 'Inter', sans-serif";
    ctx.fillText(state.phase === "SAMPLING" ? `slm → ${state.recentField}` : d.genre, fx + 2, h - 24);

    // ── Far-right column: 3 Solid Cream Knobs with centered dark values ──
    const kx = w - 66;
    drawSzkKnob(ctx, kx, 82, 26, d.delay_mix, "delay", `${(d.delay_mix * 100).toFixed(1)} %`);
    drawSzkKnob(ctx, kx, 184, 26, d.energy, "drive", `${((d.energy - 0.5) * 12).toFixed(1)} dB`);
    drawSzkKnob(ctx, kx, 286, 26, d.reverb_mix, "mix", `${(d.reverb_mix * 100).toFixed(1)} %`);
  }

  // ── UI-02: TX-6 1-Bit Pixel OLED Micro-Tiles (arena-19810227) ──
  function drawUi02(now) {
    const c = setupCanvas("canvas-ui-02");
    if (!c) return;
    const { ctx, w, h } = c;
    const d = state.display;
    const t = now * 0.001;

    // Warm matte Teenage Engineering anodized paper-grey surface
    ctx.fillStyle = "#ecece7";
    ctx.fillRect(0, 0, w, h);

    const cols = 3, rows = 2, pad = 16, gap = 12;
    const tw = (w - pad * 2 - gap * (cols - 1)) / cols;
    const th = (h - pad * 2 - gap * (rows - 1)) / rows;

    function tileRect(col, row, inverted) {
      const x = Math.round(pad + col * (tw + gap));
      const y = Math.round(pad + row * (th + gap));
      ctx.fillStyle = inverted ? "#0d0e0d" : "#e1e1db";
      ctx.beginPath();
      ctx.roundRect(x, y, Math.round(tw), Math.round(th), 7);
      ctx.fill();
      return { x, y, w: Math.round(tw), h: Math.round(th), fg: inverted ? "#f2f2ec" : "#0d0e0d", bg: inverted ? "#0d0e0d" : "#e1e1db" };
    }

    // Tile 1 (Inverted black): NF-01 + swinging metronome pendulum at live BPM
    const t1 = tileRect(0, 0, true);
    ctx.fillStyle = t1.fg;
    ctx.font = "800 13px 'JetBrains Mono', monospace";
    ctx.fillText("NF-01", t1.x + 12, t1.y + 22);
    ctx.font = "600 10px 'JetBrains Mono', monospace";
    ctx.fillText(state.phase === "SAMPLING" ? "SLM●" : `${d.frequency_mhz.toFixed(1)}`, t1.x + t1.w - 44, t1.y + 22);

    const mx = t1.x + t1.w / 2, my = t1.y + t1.h * 0.64;
    // Pixel metronome triangle body
    ctx.fillStyle = t1.fg;
    ctx.beginPath();
    ctx.moveTo(mx, my - 36);
    ctx.lineTo(mx - 18, my + 12);
    ctx.lineTo(mx + 18, my + 12);
    ctx.closePath();
    ctx.fill();
    // Swinging pendulum arm
    const swing = Math.sin(t * (d.bpm / 60) * Math.PI) * 0.55;
    ctx.strokeStyle = t1.bg;
    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.moveTo(mx, my + 8);
    ctx.lineTo(mx + Math.sin(swing) * 34, my + 8 - Math.cos(swing) * 34);
    ctx.stroke();
    ctx.fillStyle = t1.fg;
    ctx.font = "700 12px 'JetBrains Mono', monospace";
    ctx.textAlign = "center";
    ctx.fillText(`${Math.round(d.bpm)} BPM`, mx, t1.y + t1.h - 14);
    ctx.textAlign = "left";

    // Tile 2: TPE — Dual spinning pixel cassette reels (tape_wear)
    const t2 = tileRect(1, 0, false);
    ctx.fillStyle = t2.fg;
    ctx.fillRect(t2.x + 12, t2.y + 10, t2.w - 24, 14);
    ctx.fillStyle = t2.bg;
    ctx.font = "700 10px 'JetBrains Mono', monospace";
    ctx.fillText("TPE // WEAR", t2.x + 18, t2.y + 20);

    const reelY = t2.y + t2.h * 0.52;
    const reelA = t * (2.2 + d.energy * 2) + Math.sin(t * 7) * d.tape_wear * 0.35;
    [t2.x + t2.w * 0.33, t2.x + t2.w * 0.67].forEach(rx => {
      ctx.strokeStyle = t2.fg;
      ctx.lineWidth = 2.5;
      ctx.beginPath(); ctx.arc(rx, reelY, 17, 0, Math.PI * 2); ctx.stroke();
      ctx.beginPath(); ctx.arc(rx, reelY, 5, 0, Math.PI * 2); ctx.fillStyle = t2.fg; ctx.fill();
      for (let s = 0; s < 3; s++) {
        const a = reelA + s * (Math.PI * 2 / 3);
        ctx.beginPath();
        ctx.moveTo(rx + Math.cos(a) * 6, reelY + Math.sin(a) * 6);
        ctx.lineTo(rx + Math.cos(a) * 14, reelY + Math.sin(a) * 14);
        ctx.stroke();
      }
    });
    ctx.fillStyle = t2.fg;
    ctx.font = "700 11px 'JetBrains Mono', monospace";
    ctx.textAlign = "center";
    ctx.fillText(`WEAR ${Math.round(d.tape_wear * 100)}%`, t2.x + t2.w / 2, t2.y + t2.h - 14);
    ctx.textAlign = "left";

    // Tile 3: FLT — Pixel CUT / RES dials
    const t3 = tileRect(2, 0, false);
    ctx.fillStyle = t3.fg;
    ctx.fillRect(t3.x + 12, t3.y + 10, t3.w - 24, 14);
    ctx.fillStyle = t3.bg;
    ctx.font = "700 10px 'JetBrains Mono', monospace";
    ctx.fillText(`FLT // ${d.filter_mode.slice(0, 2).toUpperCase()}`, t3.x + 18, t3.y + 20);

    const cutNorm = Math.min(1, (Math.log(d.filter_cutoff) - Math.log(80)) / (Math.log(18000) - Math.log(80)));
    // Solid black dial (CUT) + hollow dial (RES) matching TX-6 reference
    const d1x = t3.x + t3.w * 0.3, d2x = t3.x + t3.w * 0.7, dy = t3.y + t3.h * 0.56;
    ctx.fillStyle = t3.fg;
    ctx.beginPath(); ctx.arc(d1x, dy, 16, 0, Math.PI * 2); ctx.fill();
    const a1 = Math.PI * 0.75 + cutNorm * Math.PI * 1.5;
    ctx.strokeStyle = t3.bg; ctx.lineWidth = 2.5;
    ctx.beginPath(); ctx.moveTo(d1x, dy); ctx.lineTo(d1x + Math.cos(a1) * 14, dy + Math.sin(a1) * 14); ctx.stroke();

    ctx.strokeStyle = t3.fg; ctx.lineWidth = 2.2;
    ctx.beginPath(); ctx.arc(d2x, dy, 16, 0, Math.PI * 2); ctx.stroke();
    const a2 = Math.PI * 0.75 + d.filter_resonance * Math.PI * 1.5;
    ctx.beginPath(); ctx.moveTo(d2x, dy); ctx.lineTo(d2x + Math.cos(a2) * 14, dy + Math.sin(a2) * 14); ctx.stroke();

    ctx.fillStyle = t3.fg;
    ctx.font = "700 10px 'JetBrains Mono', monospace";
    ctx.textAlign = "center";
    ctx.fillText(`CUT ${Math.round(cutNorm * 99)}`, d1x, t3.y + t3.h - 14);
    ctx.fillText(`RES ${Math.round(d.filter_resonance * 99)}`, d2x, t3.y + t3.h - 14);
    ctx.textAlign = "left";

    // Tile 4: FRZ / REV — Perspective pixel horizon grid
    const t4 = tileRect(0, 1, false);
    ctx.fillStyle = t4.fg;
    ctx.fillRect(t4.x + 12, t4.y + 10, t4.w - 24, 14);
    ctx.fillStyle = t4.bg;
    ctx.font = "700 10px 'JetBrains Mono', monospace";
    ctx.fillText("REV // DRONE", t4.x + 18, t4.y + 20);

    const hx = t4.x + 14, hy = t4.y + 38, hw = t4.w - 28, hh = t4.h - 68;
    ctx.fillStyle = t4.fg;
    ctx.fillRect(hx, hy, hw, hh);
    ctx.strokeStyle = t4.bg;
    ctx.lineWidth = 1.4;
    for (let i = 0; i <= 4; i++) {
      const yLine = hy + Math.pow(i / 4, 1.5) * hh;
      ctx.beginPath(); ctx.moveTo(hx, yLine); ctx.lineTo(hx + hw, yLine); ctx.stroke();
    }
    const shift = (t * 0.6 * (0.4 + d.reverb_mix)) % 1;
    for (let i = -3; i <= 3; i++) {
      ctx.beginPath();
      ctx.moveTo(hx + hw / 2 + (i + shift * 0.5) * 8, hy);
      ctx.lineTo(hx + hw / 2 + (i + shift * 0.5) * 34, hy + hh);
      ctx.stroke();
    }
    ctx.fillStyle = t4.fg;
    ctx.font = "700 10px 'JetBrains Mono', monospace";
    ctx.textAlign = "center";
    ctx.fillText(`MIX ${Math.round(d.reverb_mix * 100)}%`, t4.x + t4.w / 2, t4.y + t4.h - 12);
    ctx.textAlign = "left";

    // Tile 5: CHO / DLY — Crisp pixel sine wave
    const t5 = tileRect(1, 1, false);
    ctx.fillStyle = t5.fg;
    ctx.fillRect(t5.x + 12, t5.y + 10, t5.w - 24, 14);
    ctx.fillStyle = t5.bg;
    ctx.font = "700 10px 'JetBrains Mono', monospace";
    ctx.fillText("DLY // CHO", t5.x + 18, t5.y + 20);

    ctx.strokeStyle = t5.fg;
    ctx.lineWidth = 2.2;
    ctx.beginPath();
    for (let i = 0; i <= t5.w - 28; i += 2) {
      const sx = t5.x + 14 + i;
      const sy = t5.y + t5.h * 0.53 + Math.sin(i * 0.22 + t * 5) * (12 + d.delay_mix * 18);
      if (i === 0) ctx.moveTo(sx, sy); else ctx.lineTo(sx, sy);
    }
    ctx.stroke();
    ctx.fillStyle = t5.fg;
    ctx.font = "700 10px 'JetBrains Mono', monospace";
    ctx.textAlign = "center";
    ctx.fillText(d.genre.toUpperCase().slice(0, 12), t5.x + t5.w / 2, t5.y + t5.h - 12);
    ctx.textAlign = "left";

    // Tile 6: 7-Stem Vertical Pixel Meters + Inverted MUTE pills
    const t6 = tileRect(2, 1, false);
    ctx.fillStyle = t6.fg;
    ctx.font = "700 10px 'JetBrains Mono', monospace";
    ctx.fillText("STEMS // MUTE", t6.x + 14, t6.y + 22);

    const colStep = (t6.w - 28) / ALL_ROLES.length;
    ALL_ROLES.forEach((role, idx) => {
      const muted = d.muted_roles.includes(role);
      const bx = Math.round(t6.x + 14 + idx * colStep + 3);
      const maxSegs = 8;
      const level = muted ? 1 : Math.max(2, Math.round((0.4 + 0.55 * Math.abs(Math.sin(t * 4.5 + idx * 1.1))) * maxSegs * (0.45 + d.energy * 0.6)));
      for (let s = 0; s < maxSegs; s++) {
        const sy = t6.y + t6.h - 40 - s * 8;
        ctx.fillStyle = s < level ? t6.fg : "rgba(13,14,13,0.12)";
        ctx.fillRect(bx, sy, Math.max(4, colStep - 7), 5);
      }
      if (muted) {
        ctx.fillStyle = t6.fg;
        ctx.fillRect(bx - 1, t6.y + t6.h - 28, Math.max(8, colStep - 4), 14);
        ctx.fillStyle = t6.bg;
      } else {
        ctx.fillStyle = t6.fg;
      }
      ctx.font = "700 9px 'JetBrains Mono', monospace";
      ctx.fillText(String(idx + 1), bx + 1, t6.y + t6.h - 18);
    });
  }

  // ── UI-03: Geex Opposing Curved Arc Dials (geex-dual-wheel) ─
  function drawUi03(now) {
    const c = setupCanvas("canvas-ui-03");
    if (!c) return;
    const { ctx, w, h } = c;
    const d = state.display;
    const t = now * 0.001;

    // Deep matte graphite with subtle radial sheen
    const bg = ctx.createRadialGradient(w / 2, h / 2, 20, w / 2, h / 2, w * 0.7);
    bg.addColorStop(0, "#24262b");
    bg.addColorStop(1, "#141518");
    ctx.fillStyle = bg;
    ctx.fillRect(0, 0, w, h);

    const cy = h * 0.48;
    const arcR = h * 0.72;
    const leftCx = w * 0.5 - arcR - 6;
    const rightCx = w * 0.5 + arcR + 6;
    const spin = state.phase === "SAMPLING" ? (t * 9.5) : 0;

    // Draw opposing circular tick rims
    function drawArcRim(cx, isLeft) {
      ctx.save();
      ctx.strokeStyle = "rgba(255,255,255,0.16)";
      ctx.lineWidth = 1;
      for (let i = -36; i <= 36; i++) {
        const a = (isLeft ? 0 : Math.PI) + i * 0.024;
        const len = i % 5 === 0 ? 14 : 7;
        const r1 = arcR;
        const r2 = arcR - len;
        ctx.beginPath();
        ctx.moveTo(cx + Math.cos(a) * r1, cy + Math.sin(a) * r1);
        ctx.lineTo(cx + Math.cos(a) * r2, cy + Math.sin(a) * r2);
        ctx.stroke();
      }
      ctx.restore();
    }

    drawArcRim(leftCx, true);
    drawArcRim(rightCx, false);

    // Numbers curving along both opposing arcs
    const freqInt = Math.floor(d.frequency_mhz);
    const freqDec = Math.round((d.frequency_mhz - freqInt) * 10) % 10;

    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    for (let off = -3; off <= 3; off++) {
      const dist = Math.abs(off);
      const alpha = Math.max(0.14, 1 - dist * 0.28);
      const size = dist === 0 ? 44 : (dist === 1 ? 26 : 19);

      // Left arc: integer MHz (e.g. 94)
      const la = off * 0.145;
      const lx = leftCx + Math.cos(la) * (arcR - 46);
      const ly = cy + Math.sin(la) * (arcR - 46);
      const lVal = 87 + (((Math.round(freqInt + off + spin) - 87) % 22) + 22) % 22;
      ctx.fillStyle = `rgba(255,255,255,${alpha})`;
      ctx.font = `${dist === 0 ? 500 : 400} ${size}px 'Inter', sans-serif`;
      ctx.fillText(String(lVal), lx, ly);

      // Right arc: decimal + tenth (e.g. .20)
      const ra = Math.PI - off * 0.145;
      const rx = rightCx + Math.cos(ra) * (arcR - 46);
      const ry = cy + Math.sin(ra) * (arcR - 46);
      const rVal = (((Math.round(freqDec * 10 + off * 10 + spin * 10)) % 100) + 100) % 100;
      ctx.fillText(String(rVal).padStart(2, "0"), rx, ry);
    }
    ctx.textBaseline = "alphabetic";

    // Subtle rounded hairline dashed focus lens around center pair
    ctx.save();
    ctx.strokeStyle = state.phase === "SAMPLING" ? "rgba(255,77,0,0.65)" : "rgba(255,255,255,0.22)";
    ctx.lineWidth = 1;
    ctx.setLineDash([3, 3]);
    ctx.beginPath();
    ctx.roundRect(w / 2 - 96, cy - 30, 192, 60, 14);
    ctx.stroke();
    ctx.restore();

    // Quiet bottom bar (matching Geex minimal footer)
    ctx.fillStyle = "rgba(255,255,255,0.85)";
    ctx.font = "500 12px 'Inter', sans-serif";
    ctx.fillText(`${d.genre}`, w * 0.24, h - 32);
    ctx.fillText(`${Math.round(d.bpm)} BPM`, w * 0.5, h - 32);
    ctx.fillText(`${d.key}`, w * 0.76, h - 32);

    ctx.fillStyle = "#6c727c";
    ctx.font = "400 10px 'Inter', sans-serif";
    ctx.fillText("Genre", w * 0.24, h - 16);
    ctx.fillText(state.phase === "SAMPLING" ? "SLM Tuning…" : `Morph ${d.transition_bars} bars`, w * 0.5, h - 16);
    ctx.fillText("Harmony", w * 0.76, h - 16);
    ctx.textAlign = "left";
  }

  // ── UI-04: Outline Cross-Axis Vector Selector (outline-wheel) ─
  function drawUi04(now) {
    const c = setupCanvas("canvas-ui-04");
    if (!c) return;
    const { ctx, w, h } = c;
    const d = state.display;
    const t = now * 0.001;

    // Pure pitch black #000000
    ctx.fillStyle = "#000000";
    ctx.fillRect(0, 0, w, h);

    const cy = h / 2;
    const rowH = 54;
    const activeIdx = Math.max(0, GENRES.indexOf(d.genre));
    const scrollOff = state.phase === "SAMPLING" ? Math.sin(t * 14) * 1.4 : 0;

    // Two full-width hairline horizontal rails framing the center row
    ctx.strokeStyle = "rgba(255,255,255,0.28)";
    ctx.lineWidth = 1;
    ctx.beginPath(); ctx.moveTo(0, cy - rowH / 2); ctx.lineTo(w, cy - rowH / 2); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(0, cy + rowH / 2); ctx.lineTo(w, cy + rowH / 2); ctx.stroke();

    function drawChamferTag(x, y, tw, th, cut, stroke, lw) {
      ctx.beginPath();
      ctx.moveTo(x + cut, y);
      ctx.lineTo(x + tw - cut, y);
      ctx.lineTo(x + tw, y + cut);
      ctx.lineTo(x + tw, y + th - cut);
      ctx.lineTo(x + tw - cut, y + th);
      ctx.lineTo(x + cut, y + th);
      ctx.lineTo(x, y + th - cut);
      ctx.lineTo(x, y + cut);
      ctx.closePath();
      ctx.strokeStyle = stroke;
      ctx.lineWidth = lw;
      ctx.stroke();
    }

    // Vertical list of genres (rows -2..+2)
    for (let off = -2; off <= 2; off++) {
      const ry = cy + (off + scrollOff * 0.25) * rowH;
      const gIdx = ((activeIdx + off) % GENRES.length + GENRES.length) % GENRES.length;
      const isCenter = off === 0;
      const alpha = isCenter ? 1.0 : (Math.abs(off) === 1 ? 0.34 : 0.14);
      const col = `rgba(255,255,255,${alpha})`;
      const lw = isCenter ? 1.8 : 1.2;

      // Circular index badge (7)
      ctx.beginPath();
      ctx.arc(46, ry, 18, 0, Math.PI * 2);
      ctx.strokeStyle = col;
      ctx.lineWidth = lw;
      ctx.stroke();
      ctx.fillStyle = col;
      ctx.font = "500 16px 'Inter', sans-serif";
      ctx.textAlign = "center";
      ctx.textBaseline = "middle";
      ctx.fillText(String(gIdx + 1), 46, ry + 1);

      // Square BPM / freq code box [03]
      ctx.strokeRect(74, ry - 18, 46, 36);
      ctx.fillText(isCenter ? String(Math.round(d.bpm)) : String(90 + gIdx * 7), 97, ry + 1);

      // Chamfered octagonal tag < berlin-techno >
      drawChamferTag(130, ry - 18, 178, 36, 8, col, lw);
      ctx.textAlign = "left";
      ctx.font = `${isCenter ? 500 : 400} 17px 'Inter', sans-serif`;
      ctx.fillText(GENRES[gIdx], 144, ry + 1);
    }

    // Right side: Cross-axis monoline vector icon matrix
    const iconCx = w - 126;
    const drawIcon = (type, x, y, stroke, lw) => {
      ctx.save();
      ctx.translate(x, y);
      ctx.strokeStyle = stroke;
      ctx.lineWidth = lw;
      ctx.beginPath();
      if (type === 0) { // wave
        ctx.moveTo(-12, 0); ctx.quadraticCurveTo(-6, -12, 0, 0); ctx.quadraticCurveTo(6, 12, 12, 0);
      } else if (type === 1) { // filter slope
        ctx.moveTo(-12, 8); ctx.lineTo(0, -8); ctx.lineTo(12, 8);
      } else if (type === 2) { // cassette / tape
        ctx.rect(-12, -8, 24, 16); ctx.moveTo(-5, 0); ctx.arc(-5, 0, 3, 0, Math.PI * 2); ctx.moveTo(8, 0); ctx.arc(5, 0, 3, 0, Math.PI * 2);
      } else if (type === 3) { // echo rings
        ctx.arc(0, 0, 10, 0, Math.PI * 2); ctx.moveTo(5, 0); ctx.arc(0, 0, 5, 0, Math.PI * 2);
      } else { // antenna / radio
        ctx.moveTo(0, 10); ctx.lineTo(0, -10); ctx.moveTo(-8, -4); ctx.arc(0, -4, 8, Math.PI, 0);
      }
      ctx.stroke();
      ctx.restore();
    };

    // Vertical column of dimmed icons
    for (let v = -2; v <= 2; v++) {
      if (v === 0) continue;
      const alpha = Math.abs(v) === 1 ? 0.34 : 0.14;
      drawIcon((v + 4) % 5, iconCx, cy + v * rowH, `rgba(255,255,255,${alpha})`, 1.2);
    }

    // Horizontal row of crossing icons along the active rail
    const activeIcon = state.phase === "SAMPLING" ? Math.floor(t * 8) % 5 : 2;
    for (let hIdx = -2; hIdx <= 2; hIdx++) {
      const ix = iconCx + hIdx * 42;
      const isLit = hIdx === 0;
      drawIcon((activeIcon + hIdx + 5) % 5, ix, cy, isLit ? "#ffffff" : "rgba(255,255,255,0.34)", isLit ? 1.8 : 1.2);
    }
    ctx.textBaseline = "alphabetic";
  }

  // ── UI-05: Chartreuse Glyph Matrix // Neural Field (arena-4305393) ─
  function drawUi05(now) {
    const c = setupCanvas("canvas-ui-05");
    if (!c) return;
    const { ctx, w, h } = c;
    const d = state.display;
    const t = now * 0.001;
    const beat = t * (d.bpm / 60);

    // Pure deep matte black #0b0c0b
    ctx.fillStyle = "#0b0c0b";
    ctx.fillRect(0, 0, w, h);

    const cols = 11, rows = 6;
    const padX = 42, padY = 36, bottomMargin = 46;
    const stepX = (w - padX * 2) / (cols - 1);
    const stepY = (h - padY - bottomMargin) / (rows - 1);
    const lime = "#d6f553";

    for (let r = 0; r < rows; r++) {
      for (let col = 0; col < cols; col++) {
        const x = padX + col * stepX;
        const y = padY + r * stepY;
        const stemIdx = col % ALL_ROLES.length;
        const muted = d.muted_roles.includes(ALL_ROLES[stemIdx]);

        // Wavefront during SLM sampling vs rhythmic breathing during playback
        const wave = state.phase === "SAMPLING"
          ? Math.sin(t * 14 - col * 0.7 - r * 0.4)
          : Math.sin(beat * Math.PI + col * 0.55 + r * 0.9);

        const seed = (hashString(d.genre) + col * 17 + r * 31) % 10;
        ctx.fillStyle = muted ? "rgba(214,245,83,0.16)" : lime;
        ctx.strokeStyle = muted ? "rgba(214,245,83,0.16)" : lime;
        ctx.lineWidth = 2;

        if (muted || (wave < -0.35 && seed > 5)) {
          // Hairline tiny dot
          ctx.beginPath(); ctx.arc(x, y, 1.8, 0, Math.PI * 2); ctx.fill();
        } else if (seed === 0 || seed === 1) {
          // Solid circle scaling with energy
          const rad = 3.5 + Math.max(0, wave) * 5.5 * (0.4 + d.energy * 0.7);
          ctx.beginPath(); ctx.arc(x, y, rad, 0, Math.PI * 2); ctx.fill();
        } else if (seed === 2) {
          // Diamond
          const s = 5 + Math.max(0, wave) * 3;
          ctx.beginPath();
          ctx.moveTo(x, y - s); ctx.lineTo(x + s, y); ctx.lineTo(x, y + s); ctx.lineTo(x - s, y);
          ctx.closePath(); ctx.fill();
        } else if (seed === 3) {
          // Hexagon
          const s = 6 + Math.max(0, wave) * 2.5;
          ctx.beginPath();
          for (let k = 0; k < 6; k++) {
            const a = (k * Math.PI) / 3;
            const px = x + Math.cos(a) * s, py = y + Math.sin(a) * s;
            if (k === 0) ctx.moveTo(px, py); else ctx.lineTo(px, py);
          }
          ctx.closePath(); ctx.fill();
        } else if (seed === 4) {
          // Plus sign
          ctx.beginPath();
          ctx.moveTo(x - 5, y); ctx.lineTo(x + 5, y);
          ctx.moveTo(x, y - 5); ctx.lineTo(x, y + 5);
          ctx.stroke();
        } else if (seed === 5) {
          // Horizontal or vertical bar
          ctx.lineCap = "round";
          ctx.beginPath();
          if (r % 2 === 0) { ctx.moveTo(x - 10, y); ctx.lineTo(x + 10, y); }
          else { ctx.moveTo(x, y - 10); ctx.lineTo(x, y + 10); }
          ctx.stroke();
        } else if (seed === 6 && col === 0 && r === rows - 1) {
          // Signature bottom-left sweeping quarter-arc (filter cutoff)
          const arcR = 34;
          const sweep = Math.min(1, d.filter_cutoff / 10000);
          ctx.beginPath();
          ctx.arc(x, y, arcR, -Math.PI / 2, -Math.PI / 2 + (Math.PI / 2) * sweep);
          ctx.stroke();
          ctx.beginPath(); ctx.moveTo(x, y); ctx.lineTo(x + arcR, y); ctx.stroke();
        } else {
          // Crisp small square
          const s = 4 + Math.max(0, wave) * 2;
          ctx.fillRect(x - s / 2, y - s / 2, s, s);
        }
      }
    }

    // Ultra-quiet bottom margin telemetry
    ctx.fillStyle = "rgba(214,245,83,0.68)";
    ctx.font = "500 10.5px 'JetBrains Mono', monospace";
    ctx.fillText(`${d.frequency_mhz.toFixed(1)} MHz  ·  ${d.genre}  ·  ${Math.round(d.bpm)} BPM`, padX, h - 16);
    ctx.textAlign = "right";
    ctx.fillStyle = state.phase === "SAMPLING" ? lime : "rgba(214,245,83,0.45)";
    ctx.fillText(state.phase === "SAMPLING" ? `SLM → ${state.recentField}` : `CUTOFF ${Math.round(d.filter_cutoff)}Hz`, w - padX, h - 16);
    ctx.textAlign = "left";
  }

  /* ═══════════════════════════════════════════════════════════
     5. INTERACTIVE BRANDING RENDERERS (BR-04 & BR-05)
     ═══════════════════════════════════════════════════════════ */

  let brandRisoPhase = 0;
  let brandOptScrambleUntil = 0;

  // BR-04: Risograph Zine (Coral Disc + Cobalt Halftone)
  function drawBrandRiso(now) {
    const c = setupCanvas("brandCanvas-br-04");
    if (!c) return;
    const { ctx, w, h } = c;
    const t = now * 0.001 + brandRisoPhase;

    ctx.fillStyle = "#f4f3ef";
    ctx.fillRect(0, 0, w, h);

    // Oversized fluorescent coral-orange disc with center hole & cutout slot
    const cx = w * 0.44, cy = h * 0.52, r = Math.min(w, h) * 0.34;
    ctx.beginPath();
    ctx.arc(cx, cy, r, 0, Math.PI * 2);
    ctx.fillStyle = "#ff5a3c";
    ctx.fill();
    ctx.beginPath();
    ctx.arc(cx, cy, r * 0.24, 0, Math.PI * 2);
    ctx.fillStyle = "#f4f3ef";
    ctx.fill();
    ctx.fillRect(cx, cy - 5, r + 6, 10);

    // Cobalt-blue halftone frequency block overlapping right
    const bx = w * 0.52, by = h * 0.28, bw = w * 0.36, bh = h * 0.42;
    for (let y = by; y < by + bh; y += 7) {
      for (let x = bx; x < bx + bw; x += 7) {
        const wave = 0.5 + 0.5 * Math.sin(x * 0.06 + y * 0.04 + t * 1.4);
        ctx.fillStyle = "#1b4fd8";
        ctx.beginPath();
        ctx.arc(x, y, 1.1 + wave * 2.1, 0, Math.PI * 2);
        ctx.fill();
      }
    }
    ctx.fillStyle = "#f4f3ef";
    ctx.font = "900 44px 'Inter', sans-serif";
    ctx.fillText("94.2", bx + 10, by + bh * 0.64);

    // Diagonal industrial hatch square (bottom-right)
    const hx = w - 82, hy = h - 78, hs = 54;
    ctx.save();
    ctx.beginPath(); ctx.rect(hx, hy, hs, hs); ctx.clip();
    ctx.strokeStyle = "#2b2d30";
    ctx.lineWidth = 2;
    for (let i = -hs; i < hs * 2; i += 7) {
      ctx.beginPath(); ctx.moveTo(hx + i, hy); ctx.lineTo(hx + i - hs, hy + hs); ctx.stroke();
    }
    ctx.restore();

    // Crisp zine typography & barcode
    ctx.fillStyle = "#1b4fd8";
    ctx.font = "800 14px 'Inter', sans-serif";
    ctx.fillText("NULLFUNK NF-01", 22, 34);
    ctx.fillStyle = "#ff5a3c";
    ctx.font = "700 11px 'JetBrains Mono', monospace";
    ctx.fillText("VOL. 01 // BERLIN", 22, h - 22);

    // Mini coral barcode top-left
    ctx.fillStyle = "#ff5a3c";
    for (let i = 0; i < 12; i++) {
      ctx.fillRect(22 + i * 5, 46, (i % 3 === 0 ? 3 : 1.5), 18);
    }
  }

  // BR-05: Optical Modular Grid & Chartreuse Matrix (arena-27554008 + arena-4305393)
  function drawBrandOptical(now) {
    const c = setupCanvas("brandCanvas-br-05");
    if (!c) return;
    const { ctx, w, h } = c;
    ctx.fillStyle = "#0d0e0d";
    ctx.fillRect(0, 0, w, h);

    const cell = 28;
    // Hairline architectural grid
    ctx.strokeStyle = "rgba(255,255,255,0.12)";
    ctx.lineWidth = 1;
    for (let x = 0; x < w; x += cell) { ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, h); ctx.stroke(); }
    for (let y = 0; y < h; y += cell) { ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(w, y); ctx.stroke(); }

    const glyphs = [
      // N
      ["1001", "1101", "1011", "1001", "1001"],
      // F
      ["111", "100", "110", "100", "100"],
      // 0
      ["111", "101", "101", "101", "111"],
      // 1
      ["01", "11", "01", "01", "11"]
    ];
    const palettes = [
      ["#ff6b9e", "#5cc8ff", "#f5b800"],
      ["#d6f553", "#1b4fd8", "#ff5a3c"],
      ["#5cc8ff", "#111214", "#d6f553"],
      ["#f5b800", "#ff6b9e", "#2ee6d6"]
    ];
    const scrambling = now < brandOptScrambleUntil;
    let colCursor = 1;
    const startRow = 2;

    glyphs.forEach((mat, gIdx) => {
      for (let r = 0; r < mat.length; r++) {
        for (let col = 0; col < mat[r].length; col++) {
          let on = mat[r][col] === "1";
          if (scrambling && ((Math.floor(now / 65) + gIdx * 7 + r * 5 + col * 3) % 3 === 0)) on = !on;
          if (!on) continue;
          const x = (colCursor + col) * cell;
          const y = (startRow + r) * cell;
          const pal = palettes[(gIdx + r + col) % palettes.length];
          const pat = (gIdx + r * 2 + col) % 3;

          if (pat === 0) {
            // Vertical stripes
            for (let s = 0; s < 4; s++) {
              ctx.fillStyle = pal[s % pal.length];
              ctx.fillRect(x + s * (cell / 4), y, cell / 4, cell);
            }
          } else if (pat === 1) {
            // Concentric frame
            ctx.fillStyle = pal[0]; ctx.fillRect(x, y, cell, cell);
            ctx.fillStyle = pal[1]; ctx.fillRect(x + 5, y + 5, cell - 10, cell - 10);
            ctx.fillStyle = pal[2]; ctx.fillRect(x + 10, y + 10, cell - 20, cell - 20);
          } else {
            // Dotted tile
            ctx.fillStyle = pal[0]; ctx.fillRect(x, y, cell, cell);
            ctx.fillStyle = "#0d0e0d";
            for (let dy = 5; dy < cell; dy += 7) {
              for (let dx = 5; dx < cell; dx += 7) {
                ctx.beginPath(); ctx.arc(x + dx, y + dy, 1.5, 0, Math.PI * 2); ctx.fill();
              }
            }
          }
        }
      }
      colCursor += mat[0].length + 1;
    });

    ctx.fillStyle = "#d6f553";
    ctx.font = "600 10.5px 'JetBrains Mono', monospace";
    ctx.fillText("NULLFUNK // OPTICAL MODULAR SYSTEM", cell, h - 18);
  }

  function replayBrand(id) {
    if (id === "br-01") {
      const el = document.getElementById("brandStage-br-01");
      if (!el) return;
      el.classList.add("glitch");
      setTimeout(() => el.classList.remove("glitch"), 420);
    } else if (id === "br-02") {
      const el = document.getElementById("brandStage-br-02");
      if (!el) return;
      el.classList.add("flash");
      setTimeout(() => el.classList.remove("flash"), 320);
    } else if (id === "br-03") {
      const el = document.getElementById("brandStage-br-03");
      if (!el) return;
      el.classList.add("spin");
      setTimeout(() => el.classList.remove("spin"), 520);
    } else if (id === "br-04") {
      brandRisoPhase += 2.4;
    } else if (id === "br-05") {
      brandOptScrambleUntil = performance.now() + 900;
    }
  }

  /* ═══════════════════════════════════════════════════════════
     6. INTERACTIONS, LIGHTBOX & COMBO EXPORTER
     ═══════════════════════════════════════════════════════════ */

  function syncPickedCards() {
    for (const cat of ["device", "scene", "ui", "brand"]) {
      const pickedMap = state.picks[cat] || {};
      document.querySelectorAll(`[data-category="${cat}"]`).forEach(card => {
        const isPicked = Boolean(pickedMap[card.dataset.id]);
        card.classList.toggle("picked", isPicked);
        const btn = card.querySelector(".pick-btn");
        if (btn) btn.textContent = isPicked ? "✓ PICKED" : "PICK DIRECTION";
      });
    }
  }

  function updateComboUI() {
    syncPickedCards();
    const cats = [
      ["device", "Device Models"],
      ["scene", "Scene Compositions"],
      ["ui", "Live AI UIs"],
      ["brand", "Brand Identities"]
    ];
    let total = 0;
    const lines = ["# NULLFUNK NF-01 — Selected Art Directions"];
    for (const [key, title] of cats) {
      const items = Object.values(state.picks[key] || {});
      total += items.length;
      if (items.length === 0) {
        lines.push(`\n## ${title}\n- (none selected)`);
      } else {
        lines.push(`\n## ${title} (${items.length})`);
        items.forEach(label => lines.push(`- ${label}`));
      }
    }
    document.getElementById("comboCount").textContent = String(total);
    document.getElementById("comboOutput").textContent = lines.join("\n");
  }

  function bindEvents() {
    // Mood chips
    document.querySelectorAll(".mood-chip").forEach(btn => {
      btn.addEventListener("click", () => {
        const vibe = btn.dataset.vibe;
        document.getElementById("vibeInput").value = vibe;
        triggerGeneration(vibe);
      });
    });

    // Generate button & Enter key
    document.getElementById("generateBtn").addEventListener("click", () => {
      triggerGeneration(document.getElementById("vibeInput").value);
    });
    document.getElementById("vibeInput").addEventListener("keydown", e => {
      if (e.key === "Enter") triggerGeneration(e.target.value);
    });

    // Auto-DJ toggle
    const autoBtn = document.getElementById("autoDjBtn");
    const vibeList = Object.keys(PRESET_DIRECTIVES);
    let vibeIdx = 1;
    autoBtn.addEventListener("click", () => {
      state.autoDj = !state.autoDj;
      autoBtn.classList.toggle("active", state.autoDj);
      autoBtn.textContent = state.autoDj ? "AUTO-DJ: ON (7s)" : "AUTO-DJ: OFF";
      if (state.autoDj) {
        triggerGeneration(vibeList[vibeIdx++ % vibeList.length]);
        state.autoDjTimer = setInterval(() => {
          const nextVibe = vibeList[vibeIdx++ % vibeList.length];
          document.getElementById("vibeInput").value = nextVibe;
          triggerGeneration(nextVibe);
        }, 7000);
      } else {
        clearInterval(state.autoDjTimer);
      }
    });

    // Scene partner beats & diegetic overlay toggle
    document.querySelectorAll(".partner-pill").forEach(btn => {
      btn.addEventListener("click", () => {
        document.querySelectorAll(".partner-pill").forEach(b => b.classList.remove("active"));
        btn.classList.add("active");
        state.activePartner = btn.dataset.partner;
        renderSceneOverlays();
      });
    });

    const diegeticBtn = document.getElementById("toggleDiegeticBtn");
    diegeticBtn.addEventListener("click", () => {
      state.diegeticOn = !state.diegeticOn;
      diegeticBtn.classList.toggle("active", state.diegeticOn);
      diegeticBtn.textContent = state.diegeticOn ? "SPATIAL OVERLAY: ON" : "SPATIAL OVERLAY: OFF";
      renderSceneOverlays();
    });

    // Delegated clicks: zoom, pick, replay brand, copy hex
    document.addEventListener("click", e => {
      const zoomEl = e.target.closest("[data-zoom]");
      if (zoomEl) {
        document.getElementById("lightboxImg").src = zoomEl.dataset.zoom;
        document.getElementById("lightboxCaption").textContent = zoomEl.dataset.cap || "";
        document.getElementById("lightboxModal").classList.add("open");
        return;
      }

      const pickEl = e.target.closest("[data-pick]");
      if (pickEl) {
        const parts = pickEl.dataset.pick.split(":");
        const cat = parts[0];
        const id = parts[1];
        const label = parts.slice(2).join(":");
        if (!state.picks[cat]) state.picks[cat] = {};
        if (state.picks[cat][id]) {
          delete state.picks[cat][id];
        } else {
          state.picks[cat][id] = label;
        }
        savePicks();
        updateComboUI();
        return;
      }

      const replayEl = e.target.closest("[data-replay-brand]");
      if (replayEl) {
        replayBrand(replayEl.dataset.replayBrand);
        return;
      }

      const swatchEl = e.target.closest("[data-copy-hex]");
      if (swatchEl) {
        const hex = swatchEl.dataset.copyHex;
        navigator.clipboard?.writeText(hex).catch(() => {});
        const orig = swatchEl.innerHTML;
        swatchEl.textContent = `COPIED ${hex}`;
        setTimeout(() => { swatchEl.innerHTML = orig; }, 900);
      }
    });

    // Modals
    document.getElementById("closeLightboxBtn").addEventListener("click", () => {
      document.getElementById("lightboxModal").classList.remove("open");
    });
    document.getElementById("lightboxModal").addEventListener("click", e => {
      if (e.target.id === "lightboxModal") e.target.classList.remove("open");
    });

    document.getElementById("openComboBtn").addEventListener("click", () => {
      updateComboUI();
      document.getElementById("comboModal").classList.add("open");
    });
    document.getElementById("closeComboBtn").addEventListener("click", () => {
      document.getElementById("comboModal").classList.remove("open");
    });
    document.getElementById("comboModal").addEventListener("click", e => {
      if (e.target.id === "comboModal") e.target.classList.remove("open");
    });
    document.getElementById("clearComboBtn").addEventListener("click", () => {
      state.picks = { device: {}, scene: {}, ui: {}, brand: {} };
      savePicks();
      updateComboUI();
    });

    document.getElementById("copyComboBtn").addEventListener("click", () => {
      const txt = document.getElementById("comboOutput").textContent;
      navigator.clipboard?.writeText(txt).catch(() => {});
      const btn = document.getElementById("copyComboBtn");
      btn.textContent = "COPIED TO CLIPBOARD";
      setTimeout(() => { btn.textContent = "COPY DIRECTION BRIEF"; }, 1200);
    });

    document.addEventListener("keydown", e => {
      if (e.key === "Escape") {
        document.getElementById("lightboxModal").classList.remove("open");
        document.getElementById("comboModal").classList.remove("open");
      }
    });
  }

  /* ═══════════════════════════════════════════════════════════
     7. MAIN LOOP
     ═══════════════════════════════════════════════════════════ */

  function tick(now) {
    stepEngine(now);
    drawUi01(now);
    drawUi02(now);
    drawUi03(now);
    drawUi04(now);
    drawUi05(now);
    drawBrandRiso(now);
    drawBrandOptical(now);
    requestAnimationFrame(tick);
  }

  // Init
  renderDevices();
  renderScenes();
  renderUiCards();
  renderBrandCards();
  renderSources();
  bindEvents();
  renderJsonStream(state.streamJsonFull);
  updateSlmHud();
  updateComboUI();
  requestAnimationFrame(tick);
})();
