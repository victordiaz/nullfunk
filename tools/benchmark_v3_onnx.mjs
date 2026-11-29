#!/usr/bin/env node
/**
 * NULLFUNK NF-01 v3 ONNX Benchmark Suite (`onnx-qwen3-0.6b-v3`, Q4F16).
 *
 * Benchmarks the exact `@huggingface/transformers` pipeline on the same 24-prompt
 * evaluation suite used for v2 GGUF models, validating strict compact v3 JSON,
 * token count, speed (tok/s, p50, p95), zero DSP jargon, BPM authenticity,
 * and explicit constraint adherence (tactical edits + modal scales).
 *
 * Usage:
 *   node tools/benchmark_v3_onnx.mjs [modelId=onnx-qwen3-0.6b-v3] [device=cpu]
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, '..');

const transformersUrl = new URL(
  '../apps/web/node_modules/@huggingface/transformers/dist/transformers.node.mjs',
  import.meta.url
);
const { pipeline, env } = await import(transformersUrl.href);

const MODEL_ID = process.argv[2] || 'onnx-qwen3-0.6b-v3';
const DEVICE = process.argv[3] || 'cpu';
const OUT_PATH = path.resolve(repoRoot, 'distil/benchmark_v3_onnx_results.json');

const DJ_SYSTEM_PROMPT_V3 = `You are NULLFUNK NF-01, an offline post-apocalyptic radio-synth DJ. Given State and Request, output ONLY a single minified JSON object (no markdown, no prose):
{"s":str<=36 callsign,"l":str<=95 evocative in-world radio line (NO DSP/BPM/Hz/filter jargon),"g":genre,"b":int 55-180,"k":key/mode,"e":0-1,"m":0-1,"fm":"lp"|"hp"|"bp"|"nt","fc":80-18000,"fr":0-0.85,"rs":0-1,"tw":0-1,"dm":0-1,"rm":0-1,"tb":1-8,"mr":[optional muted roles]}
Genres: ambient,dark-ambient,drone,classical,neo-classical,lofi-hiphop,jazz,bossa-nova,soul-funk,reggae-dub,downtempo,afrobeat,berlin-techno,minimal-techno,dub-techno,acid-house,house,deep-house,melodic-techno,synthwave,vaporwave,shoegaze,post-rock,rock,trap,dubstep,drum-and-bass,liquid-dnb.
Roles: drums,bass,chords,pad,arp,lead,dub-stab (omit "mr" if none).
Honor exact requested genre, modal key (e.g. D dorian, E phrygian, F lydian), BPM range, and tactical stem mutes (preserve genre on stay/keep edits).`;

const VALID_GENRES = {
  ambient: [55, 95],
  'dark-ambient': [55, 95],
  drone: [55, 85],
  classical: [55, 130],
  'neo-classical': [55, 125],
  'lofi-hiphop': [68, 96],
  jazz: [70, 155],
  'bossa-nova': [95, 145],
  'soul-funk': [88, 126],
  'reggae-dub': [64, 96],
  downtempo: [70, 108],
  afrobeat: [98, 130],
  'berlin-techno': [122, 148],
  'minimal-techno': [118, 136],
  'dub-techno': [110, 130],
  'acid-house': [116, 136],
  house: [115, 132],
  'deep-house': [112, 128],
  'melodic-techno': [116, 134],
  synthwave: [85, 132],
  vaporwave: [60, 105],
  shoegaze: [85, 140],
  'post-rock': [68, 135],
  rock: [95, 160],
  trap: [62, 165],
  dubstep: [128, 150],
  'drum-and-bass': [158, 180],
  'liquid-dnb': [158, 180],
};

const VALID_FM = new Set(['lp', 'hp', 'bp', 'nt', 'low_pass', 'high_pass', 'band_pass', 'notch']);
const VALID_ROLES = new Set(['drums', 'bass', 'chords', 'pad', 'arp', 'lead', 'dub-stab']);
const REQ_V3_KEYS = ['s', 'l', 'g', 'b', 'k', 'e', 'm', 'fm', 'fc', 'fr', 'rs', 'tw', 'dm', 'rm', 'tb'];
const ALLOWED_V3_KEYS = new Set([...REQ_V3_KEYS, 'mr']);
const JARGON_RE =
  /\b(bpm|hz|khz|cutoff|resonance|low[_ -]?pass|high[_ -]?pass|band[_ -]?pass|notch|reverb|delay_mix|tape_wear|radio_static|filter|lfo|oscillator|synth|dsp|sidechain|db)\b/i;

const TEST_CASES = [
  { id: 'syn_salty_green', category: 'synesthetic', state: 'lofi-hiphop | 82 BPM | C major | energy=0.42 | weather=AshRain', request: 'salty green' },
  { id: 'syn_spicy_berlin', category: 'synesthetic', state: 'ambient | 68 BPM | A minor | energy=0.28 | weather=Clear', request: 'spicy berlin' },
  { id: 'syn_fresh_nice', category: 'synesthetic', state: 'dark-ambient | 62 BPM | D minor | energy=0.25 | weather=Dawn', request: 'fresh and nice' },
  { id: 'syn_velvet_rust', category: 'synesthetic', state: 'berlin-techno | 132 BPM | F minor | energy=0.78 | weather=DustWind', request: 'velvet rust' },
  { id: 'syn_foggy_pine', category: 'synesthetic', state: 'house | 122 BPM | G minor | energy=0.66 | weather=AshRain', request: 'foggy pine' },
  { id: 'syn_burnt_honey', category: 'synesthetic', state: 'minimal-techno | 126 BPM | C minor | energy=0.60 | weather=Dusk', request: 'burnt honey' },
  { id: 'emo_3am_insomnia', category: 'emotional', state: 'berlin-techno | 132 BPM | F minor | energy=0.76 | weather=AshRain', request: "It's 3 AM, ash rain on the roof, I can't sleep" },
  { id: 'emo_solar_sprint', category: 'emotional', state: 'lofi-hiphop | 80 BPM | C major | energy=0.35 | weather=IonosphereStorm', request: 'Solar flare just lit up the sky, sprinting back to the hatch!' },
  { id: 'emo_sunlit_courtyard', category: 'emotional', state: 'drone | 60 BPM | E minor | energy=0.20 | weather=Clear', request: 'Remind me of a warm sunlit afternoon before the airwaves died, nylon strings and coffee' },
  { id: 'emo_frozen_tower', category: 'emotional', state: 'house | 124 BPM | A minor | energy=0.70 | weather=DustWind', request: 'Cold dawn over frozen concrete, alone in the watchtower' },
  { id: 'emo_greenhouse_cassette', category: 'emotional', state: 'rock | 118 BPM | E minor | energy=0.72 | weather=AshRain', request: 'Rain hammering the greenhouse glass, nostalgic old cassette memories' },
  { id: 'emo_basement_ritual', category: 'emotional', state: 'jazz | 104 BPM | D minor | energy=0.45 | weather=Clear', request: 'Power grid flickering in the bunker basement, heavy underground ritual' },
  { id: 'tac_drop_drums', category: 'tactical', state: 'dub-techno | 120 BPM | F minor | energy=0.62 | weather=AshRain', request: 'Stay on this station, drop the drums and leave just the haze', expect: { genre_in: ['dub-techno'], muted_contains: ['drums'] } },
  { id: 'tac_darken_wear', category: 'tactical', state: 'lofi-hiphop | 82 BPM | C major | energy=0.40 | weather=Clear', request: 'Keep this vibe, darken the tone and add heavy cassette wear', expect: { genre_in: ['lofi-hiphop'], tape_wear_min: 0.45, filter_cutoff_max: 5000 } },
  { id: 'tac_strip_breakdown', category: 'tactical', state: 'berlin-techno | 134 BPM | F minor | energy=0.80 | weather=DustWind', request: 'Stay on this channel, strip the bass and drums for a tense breakdown', expect: { genre_in: ['berlin-techno'], muted_contains: ['drums', 'bass'] } },
  { id: 'tac_jazz_static', category: 'tactical', state: 'jazz | 108 BPM | D dorian | energy=0.48 | weather=AshRain', request: 'Keep playing jazz here, just add more storm static and room echo', expect: { genre_in: ['jazz'], radio_static_min: 0.25, reverb_mix_min: 0.35 } },
  { id: 'exp_phrygian_acid', category: 'explicit', state: 'ambient | 68 BPM | C major | energy=0.30 | weather=Clear', request: 'Give me dark E phrygian 303 acid from the reactor basement', expect: { genre_in: ['acid-house'], key_contains: 'phrygian' } },
  { id: 'exp_dorian_jazz', category: 'explicit', state: 'berlin-techno | 132 BPM | F minor | energy=0.78 | weather=AshRain', request: 'Smoky late-night D dorian jazz in the shelter', expect: { genre_in: ['jazz'], key_contains: 'dorian' } },
  { id: 'exp_classical_lydian', category: 'explicit', state: 'dubstep | 140 BPM | F minor | energy=0.82 | weather=Clear', request: 'Play a peaceful classical chamber piece in F lydian while the snow settles', expect: { genre_in: ['classical', 'neo-classical'], key_contains: 'lydian' } },
  { id: 'exp_liquid_dnb', category: 'explicit', state: 'downtempo | 90 BPM | A minor | energy=0.40 | weather=DustWind', request: 'Give me rolling 172 BPM liquid drum and bass to outrun the dust wall', expect: { genre_in: ['liquid-dnb', 'drum-and-bass'], bpm_min: 160 } },
  { id: 'shift_dusk_warm', category: 'autodj', state: 'lofi-hiphop | 82 BPM | C major | energy=0.38 | weather=Clear', request: 'AUTO-DJ SHIFT: dusk settling in, drift smoothly into a warmer late-evening groove' },
  { id: 'shift_peak_cool', category: 'autodj', state: 'berlin-techno | 134 BPM | F minor | energy=0.84 | weather=IonosphereStorm', request: 'AUTO-DJ SHIFT: peak hour cooling down, ease smoothly into deeper hypnotic territory' },
  { id: 'shift_dawn_wake', category: 'autodj', state: 'ambient | 66 BPM | Ab major | energy=0.22 | weather=Clear', request: 'AUTO-DJ SHIFT: first light over the ruins, gently wake the dial up with organic motion' },
  { id: 'shift_midnight_haze', category: 'autodj', state: 'synthwave | 110 BPM | A minor | energy=0.68 | weather=AshRain', request: 'AUTO-DJ SHIFT: midnight highway fading out, glide into dreamy nostalgic haze' },
];

function stripFencesAndThink(raw) {
  let s = raw.replace(/<think>[\s\S]*?<\/think>/gi, '').trim();
  if (s.startsWith('```json')) s = s.slice(7);
  else if (s.startsWith('```')) s = s.slice(3);
  if (s.endsWith('```')) s = s.slice(0, -3);
  return s.trim();
}

function validateV3(raw, expect) {
  const res = {
    raw_json_valid: false,
    schema_v3_strict: false,
    no_dsp_jargon: false,
    bpm_authentic: false,
    constraint_pass: expect ? false : null,
    errors: [],
    parsed: null,
  };
  let parsed = null;
  try {
    parsed = JSON.parse(raw.trim());
    res.raw_json_valid = parsed && typeof parsed === 'object' && !Array.isArray(parsed);
  } catch {
    try {
      parsed = JSON.parse(stripFencesAndThink(raw));
      res.errors.push('had_wrapper_or_think');
    } catch (e) {
      res.errors.push(`json_parse_error:${e.message}`);
      return res;
    }
  }
  res.parsed = parsed;
  const keys = Object.keys(parsed);
  for (const k of REQ_V3_KEYS) {
    if (!(k in parsed)) res.errors.push(`missing:${k}`);
  }
  for (const k of keys) {
    if (!ALLOWED_V3_KEYS.has(k)) res.errors.push(`extra:${k}`);
  }
  if (typeof parsed.s !== 'string' || !parsed.s.trim() || parsed.s.length > 64) res.errors.push('bad_s');
  if (typeof parsed.l !== 'string' || !parsed.l.trim() || parsed.l.length > 200) {
    res.errors.push('bad_l');
  } else {
    res.no_dsp_jargon = !JARGON_RE.test(parsed.l);
    if (!res.no_dsp_jargon) res.errors.push('dj_log_jargon');
  }
  if (typeof parsed.g !== 'string' || !(parsed.g in VALID_GENRES)) {
    res.errors.push(`bad_g:${parsed.g}`);
  }
  if (typeof parsed.b !== 'number' || !Number.isInteger(parsed.b) || parsed.b < 55 || parsed.b > 180) {
    res.errors.push(`bad_b:${parsed.b}`);
  } else if (parsed.g in VALID_GENRES) {
    const [lo, hi] = VALID_GENRES[parsed.g];
    res.bpm_authentic = parsed.b >= lo && parsed.b <= hi;
  }
  if (typeof parsed.k !== 'string' || !parsed.k.trim()) res.errors.push('bad_k');
  for (const f of ['e', 'm', 'rs', 'tw', 'dm', 'rm']) {
    if (typeof parsed[f] !== 'number' || parsed[f] < 0 || parsed[f] > 1) res.errors.push(`bad_${f}`);
  }
  if (!VALID_FM.has(parsed.fm)) res.errors.push(`bad_fm:${parsed.fm}`);
  if (typeof parsed.fc !== 'number' || parsed.fc < 80 || parsed.fc > 18000) res.errors.push('bad_fc');
  if (typeof parsed.fr !== 'number' || parsed.fr < 0 || parsed.fr > 0.85) res.errors.push('bad_fr');
  if (typeof parsed.tb !== 'number' || !Number.isInteger(parsed.tb) || parsed.tb < 1 || parsed.tb > 8) res.errors.push('bad_tb');
  if ('mr' in parsed) {
    if (!Array.isArray(parsed.mr) || parsed.mr.some((r) => !VALID_ROLES.has(r))) res.errors.push('bad_mr');
  }

  const structErrs = res.errors.filter((e) => e !== 'dj_log_jargon' && e !== 'had_wrapper_or_think');
  res.schema_v3_strict = res.raw_json_valid && structErrs.length === 0;

  if (expect) {
    let ok = true;
    if (expect.genre_in && !expect.genre_in.includes(parsed.g)) ok = false;
    if (expect.muted_contains) {
      const mr = new Set(parsed.mr || []);
      if (!expect.muted_contains.every((r) => mr.has(r))) ok = false;
    }
    if (expect.tape_wear_min !== undefined && Number(parsed.tw) < expect.tape_wear_min) ok = false;
    if (expect.filter_cutoff_max !== undefined && Number(parsed.fc) > expect.filter_cutoff_max) ok = false;
    if (expect.radio_static_min !== undefined && Number(parsed.rs) < expect.radio_static_min) ok = false;
    if (expect.reverb_mix_min !== undefined && Number(parsed.rm) < expect.reverb_mix_min) ok = false;
    if (expect.key_contains && !String(parsed.k || '').toLowerCase().includes(expect.key_contains)) ok = false;
    if (expect.bpm_min !== undefined && Number(parsed.b) < expect.bpm_min) ok = false;
    res.constraint_pass = ok;
  }
  return res;
}

env.allowRemoteModels = false;
env.allowLocalModels = true;
env.localModelPath = path.resolve(repoRoot, 'distil/models');

console.log(`>>> Loading ${MODEL_ID} (dtype=q4f16, device=${DEVICE})...`);
const tLoad0 = performance.now();
const gen = await pipeline('text-generation', MODEL_ID, { dtype: 'q4f16', device: DEVICE });
const loadMs = Math.round(performance.now() - tLoad0);
console.log(`    Loaded in ${loadMs} ms`);

// Warmup
{
  const wp = gen.tokenizer.apply_chat_template(
    [
      { role: 'system', content: DJ_SYSTEM_PROMPT_V3 },
      { role: 'user', content: 'State: lofi-hiphop | 82 BPM | C major | energy=0.40 | weather=Clear\nRequest: warm tape' },
    ],
    { tokenize: false, add_generation_prompt: true, enable_thinking: false }
  );
  await gen(wp, { max_new_tokens: 160, temperature: 0.35, do_sample: true, return_full_text: false });
}

const runs = [];
for (const tc of TEST_CASES) {
  const userPrompt = `State: ${tc.state}\nRequest: ${tc.request}`;
  const fullPrompt = gen.tokenizer.apply_chat_template(
    [
      { role: 'system', content: DJ_SYSTEM_PROMPT_V3 },
      { role: 'user', content: userPrompt },
    ],
    { tokenize: false, add_generation_prompt: true, enable_thinking: false }
  );
  const t0 = performance.now();
  const out = await gen(fullPrompt, {
    max_new_tokens: 160,
    temperature: 0.35,
    do_sample: true,
    return_full_text: false,
  });
  const wallS = (performance.now() - t0) / 1000;
  const raw = out?.[0]?.generated_text ?? '';
  const tokIds = gen.tokenizer.encode(raw, { add_special_tokens: false });
  const tokCount = tokIds.length;
  const tokPerSec = tokCount / Math.max(wallS, 0.001);
  const val = validateV3(raw, tc.expect);
  runs.push({
    id: tc.id,
    category: tc.category,
    request: tc.request,
    wall_s: Number(wallS.toFixed(3)),
    tokens: tokCount,
    tok_s: Number(tokPerSec.toFixed(1)),
    raw,
    ...val,
  });
  const p = val.parsed || {};
  const tag = val.schema_v3_strict ? 'OK' : 'ERR';
  console.log(
    `  [${tag}] ${tc.id.padEnd(24)} ${wallS.toFixed(2)}s (${tokCount} tok, ${tokPerSec.toFixed(1)} t/s) | ` +
      `${p.g || '?'} ${p.b || '?'}bpm ${p.k || '?'} | cpass=${val.constraint_pass} bpmOK=${val.bpm_authentic}`
  );
}

const walls = runs.map((r) => r.wall_s).sort((a, b) => a - b);
const p50 = walls[Math.floor(walls.length / 2)];
const p95 = walls[Math.min(walls.length - 1, Math.floor(walls.length * 0.95))];
const meanTok = runs.reduce((a, r) => a + r.tokens, 0) / runs.length;
const meanTokS = runs.reduce((a, r) => a + r.tok_s, 0) / runs.length;
const genresHit = [...new Set(runs.map((r) => r.parsed?.g).filter(Boolean))].sort();
const cRuns = runs.filter((r) => r.constraint_pass !== null);

const summary = {
  model: MODEL_ID,
  dtype: 'q4f16',
  device: DEVICE,
  load_ms: loadMs,
  total_cases: runs.length,
  raw_json_valid: runs.filter((r) => r.raw_json_valid).length,
  schema_v3_strict: runs.filter((r) => r.schema_v3_strict).length,
  no_dsp_jargon: runs.filter((r) => r.no_dsp_jargon).length,
  bpm_authentic: runs.filter((r) => r.bpm_authentic).length,
  constraint_pass: cRuns.filter((r) => r.constraint_pass).length,
  constraint_total: cRuns.length,
  unique_genres: genresHit.length,
  genres_hit: genresHit,
  mean_tokens: Number(meanTok.toFixed(1)),
  mean_tok_s: Number(meanTokS.toFixed(1)),
  p50_s: Number(p50.toFixed(2)),
  p95_s: Number(p95.toFixed(2)),
  runs,
};

fs.writeFileSync(OUT_PATH, JSON.stringify(summary, null, 2) + '\n', 'utf-8');
console.log('\n=== SUMMARY ===');
console.log(
  `${MODEL_ID} (${DEVICE}, q4f16) | mean=${summary.mean_tokens} tok | ${summary.mean_tok_s} tok/s | ` +
    `p50=${summary.p50_s}s p95=${summary.p95_s}s | strictV3=${summary.schema_v3_strict}/24 | ` +
    `noJargon=${summary.no_dsp_jargon}/24 | bpmOK=${summary.bpm_authentic}/24 | ` +
    `constraints=${summary.constraint_pass}/${summary.constraint_total} | genres=${summary.unique_genres}`
);
console.log(`Saved full results to ${OUT_PATH}`);
