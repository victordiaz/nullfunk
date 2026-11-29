import type { ModelActivity, Palette, RadioSnapshot } from './types';

export type HeroVisualMode = 'chassis' | 'holo' | 'radar' | 'tuner';

export const HERO_VISUAL_MODES: ReadonlyArray<{ id: HeroVisualMode; label: string }> = [
  { id: 'chassis', label: 'NF-01 CHASSIS' },
  { id: 'holo', label: 'HOLO TERRAIN' },
  { id: 'radar', label: 'RADAR ORBIT' },
  { id: 'tuner', label: 'FM TUNER' },
];

export const HERO_W = 960;
export const HERO_H = 420;

function hexToRgba(hex: string | undefined, alpha: number): string {
  const safe = typeof hex === 'string' && hex.length > 0 ? hex : '#ffb02e';
  const clean = safe.replace('#', '');
  const full =
    clean.length === 3
      ? clean
          .split('')
          .map((c) => c + c)
          .join('')
      : clean;
  const n = parseInt(full, 16);
  if (Number.isNaN(n)) return `rgba(255, 176, 46, ${alpha})`;
  const r = (n >> 16) & 255;
  const g = (n >> 8) & 255;
  const b = n & 255;
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

function drawScrew(ctx: CanvasRenderingContext2D, x: number, y: number, r = 6): void {
  ctx.save();
  ctx.beginPath();
  ctx.arc(x, y, r, 0, Math.PI * 2);
  ctx.fillStyle = '#1b1f26';
  ctx.fill();
  ctx.strokeStyle = '#363c46';
  ctx.lineWidth = 1.2;
  ctx.stroke();

  ctx.beginPath();
  ctx.moveTo(x - r * 0.55, y - r * 0.35);
  ctx.lineTo(x + r * 0.55, y + r * 0.35);
  ctx.strokeStyle = '#0c0e12';
  ctx.lineWidth = 1.6;
  ctx.stroke();
  ctx.restore();
}

function drawKnob(
  ctx: CanvasRenderingContext2D,
  cx: number,
  cy: number,
  r: number,
  value: number,
  label: string,
  accent: string,
): void {
  const v = Math.max(0, Math.min(1, value));
  const startA = Math.PI * 0.75;
  const endA = Math.PI * 2.25;
  const valA = startA + (endA - startA) * v;

  ctx.save();
  ctx.beginPath();
  ctx.arc(cx, cy, r + 9, startA, endA);
  ctx.strokeStyle = 'rgba(255,255,255,0.10)';
  ctx.lineWidth = 3;
  ctx.lineCap = 'round';
  ctx.stroke();

  ctx.beginPath();
  ctx.arc(cx, cy, r + 9, startA, valA);
  ctx.strokeStyle = accent;
  ctx.shadowColor = accent;
  ctx.shadowBlur = 10;
  ctx.lineWidth = 3;
  ctx.lineCap = 'round';
  ctx.stroke();
  ctx.shadowBlur = 0;

  const grad = ctx.createLinearGradient(cx - r, cy - r, cx + r, cy + r);
  grad.addColorStop(0, '#2d323b');
  grad.addColorStop(0.5, '#1b1f26');
  grad.addColorStop(1, '#101217');
  ctx.beginPath();
  ctx.arc(cx, cy, r, 0, Math.PI * 2);
  ctx.fillStyle = grad;
  ctx.fill();
  ctx.strokeStyle = '#404754';
  ctx.lineWidth = 1.4;
  ctx.stroke();

  ctx.beginPath();
  ctx.arc(cx, cy, r * 0.72, 0, Math.PI * 2);
  ctx.strokeStyle = 'rgba(255,255,255,0.06)';
  ctx.lineWidth = 1;
  ctx.stroke();

  const px1 = cx + Math.cos(valA) * (r * 0.28);
  const py1 = cy + Math.sin(valA) * (r * 0.28);
  const px2 = cx + Math.cos(valA) * (r * 0.85);
  const py2 = cy + Math.sin(valA) * (r * 0.85);
  ctx.beginPath();
  ctx.moveTo(px1, py1);
  ctx.lineTo(px2, py2);
  ctx.strokeStyle = accent;
  ctx.lineWidth = 2.6;
  ctx.lineCap = 'round';
  ctx.stroke();

  ctx.fillStyle = '#9aa3b0';
  ctx.font = '700 11px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.textAlign = 'center';
  ctx.fillText(label, cx, cy + r + 26);
  ctx.restore();
}

function getBeatPulse(snap: RadioSnapshot, playing: boolean, timeSec: number): number {
  const bpm = Math.max(55, Math.min(180, snap.bpm ?? 124));
  const phase = (timeSec * (bpm / 60)) % 1;
  const raw = Math.pow(1 - phase, 3);
  const level = Math.max(snap.meter_l ?? 0, snap.meter_r ?? 0);
  return playing ? Math.min(1, raw * 0.65 + level * 0.75) : 0.22 + 0.1 * Math.sin(timeSec * 2.2);
}

function getWaveSample(snap: RadioSnapshot, t: number, timeSec: number): number {
  const wf = snap.scope_wave;
  if (wf && wf.length > 0) {
    const idx = Math.max(0, Math.min(wf.length - 1, Math.floor(t * (wf.length - 1))));
    return wf[idx] ?? 0;
  }
  return Math.sin(t * Math.PI * 6 + timeSec * 4) * 0.28;
}

function getSpectrumBand(snap: RadioSnapshot, normIdx: number, timeSec: number): number {
  const wf = snap.scope_wave;
  if (wf && wf.length > 4) {
    const idx = Math.floor(normIdx * (wf.length - 1));
    const a = Math.abs(wf[idx] ?? 0);
    const b = Math.abs(wf[(idx + 3) % wf.length] ?? 0);
    return Math.min(1, (a + b) * 0.85 + 0.12 * snap.energy);
  }
  return 0.18 + 0.25 * Math.abs(Math.sin(timeSec * 3.2 + normIdx * 9));
}

function drawChassis(
  ctx: CanvasRenderingContext2D,
  snap: RadioSnapshot,
  playing: boolean,
  timeSec: number,
  pal: Palette,
  activity: ModelActivity,
): void {
  const accent = pal.main;
  const accent2 = pal.accentA;
  const pulse = getBeatPulse(snap, playing, timeSec);

  const bg = ctx.createLinearGradient(0, 0, HERO_W, HERO_H);
  bg.addColorStop(0, '#181b21');
  bg.addColorStop(0.5, '#12151a');
  bg.addColorStop(1, '#0d0f13');
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, HERO_W, HERO_H);

  ctx.strokeStyle = 'rgba(255,255,255,0.018)';
  ctx.lineWidth = 1;
  for (let y = 4; y < HERO_H; y += 4) {
    ctx.beginPath();
    ctx.moveTo(0, y);
    ctx.lineTo(HERO_W, y);
    ctx.stroke();
  }

  ctx.strokeStyle = '#2d323c';
  ctx.lineWidth = 2;
  ctx.strokeRect(12, 12, HERO_W - 24, HERO_H - 24);
  drawScrew(ctx, 28, 28);
  drawScrew(ctx, HERO_W - 28, 28);
  drawScrew(ctx, 28, HERO_H - 28);
  drawScrew(ctx, HERO_W - 28, HERO_H - 28);

  ctx.fillStyle = '#d4d8df';
  ctx.font = '700 14px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.textAlign = 'left';
  ctx.fillText('NULLFUNK  NF-01  //  AUTONOMOUS FIELD RADIO', 50, 34);

  const leds: Array<{ label: string; on: boolean; color: string }> = [
    { label: 'PWR', on: true, color: '#45ff80' },
    { label: 'AIR', on: playing, color: accent },
    {
      label: 'AI',
      on: activity.phase === 'thinking' || activity.phase === 'generating' || activity.phase === 'ready',
      color: activity.phase === 'thinking' ? '#ff5c28' : accent,
    },
  ];
  leds.forEach((led, idx) => {
    const lx = HERO_W - 220 + idx * 62;
    const ly = 29;
    ctx.beginPath();
    ctx.arc(lx, ly, 4.2, 0, Math.PI * 2);
    ctx.fillStyle = led.on ? led.color : '#262a33';
    if (led.on) {
      ctx.shadowColor = led.color;
      ctx.shadowBlur = 10;
    }
    ctx.fill();
    ctx.shadowBlur = 0;
    ctx.fillStyle = '#8b94a0';
    ctx.font = '700 10px ui-monospace, SFMono-Regular, Menlo, monospace';
    ctx.fillText(led.label, lx + 9, ly + 3.5);
  });

  // ── Left: Perforated Speaker Grille with Acoustic Pulse ──
  const spCx = 160;
  const spCy = 220;
  const spR = 112;

  const spGlow = ctx.createRadialGradient(spCx, spCy, 10, spCx, spCy, spR + 18);
  spGlow.addColorStop(0, hexToRgba(accent, 0.24 + pulse * 0.30));
  spGlow.addColorStop(0.65, hexToRgba(accent, 0.06 + pulse * 0.09));
  spGlow.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = spGlow;
  ctx.beginPath();
  ctx.arc(spCx, spCy, spR + 18, 0, Math.PI * 2);
  ctx.fill();

  ctx.beginPath();
  ctx.arc(spCx, spCy, spR, 0, Math.PI * 2);
  ctx.fillStyle = '#090b0e';
  ctx.fill();
  ctx.strokeStyle = '#303642';
  ctx.lineWidth = 2;
  ctx.stroke();

  const step = 15;
  for (let gx = -spR + 16; gx <= spR - 16; gx += step) {
    for (let gy = -spR + 16; gy <= spR - 16; gy += step) {
      const dist = Math.hypot(gx, gy);
      if (dist <= spR - 14) {
        const ringWave = Math.sin(dist * 0.085 - timeSec * (playing ? 7 : 2.5));
        const holeR = 3.1 + Math.max(0, ringWave) * pulse * 1.15;
        ctx.beginPath();
        ctx.arc(spCx + gx, spCy + gy, holeR, 0, Math.PI * 2);
        const lit = dist < spR * (0.4 + pulse * 0.5) && ringWave > 0.2;
        ctx.fillStyle = lit ? hexToRgba(accent, 0.55 + pulse * 0.35) : '#1a1e25';
        ctx.fill();
      }
    }
  }

  ctx.beginPath();
  ctx.arc(spCx, spCy, 34 + pulse * 12, 0, Math.PI * 2);
  ctx.strokeStyle = hexToRgba(accent, 0.42 + pulse * 0.45);
  ctx.lineWidth = 1.6;
  ctx.stroke();

  // ── Center: Recessed Glass Oscilloscope + Station Telemetry ──
  const winX = 304;
  const winY = 66;
  const winW = 408;
  const winH = 302;

  ctx.fillStyle = '#050709';
  ctx.fillRect(winX, winY, winW, winH);
  ctx.strokeStyle = hexToRgba(accent, 0.48);
  ctx.lineWidth = 1.5;
  ctx.strokeRect(winX, winY, winW, winH);

  ctx.strokeStyle = hexToRgba(accent, 0.09);
  ctx.lineWidth = 1;
  for (let x = winX + 34; x < winX + winW; x += 34) {
    ctx.beginPath();
    ctx.moveTo(x, winY);
    ctx.lineTo(x, winY + winH);
    ctx.stroke();
  }
  for (let y = winY + 34; y < winY + winH; y += 34) {
    ctx.beginPath();
    ctx.moveTo(winX, y);
    ctx.lineTo(winX + winW, y);
    ctx.stroke();
  }

  ctx.fillStyle = accent;
  ctx.font = '700 22px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.textAlign = 'left';
  ctx.fillText((snap.station_name || 'NULLFUNK NF-01').slice(0, 26), winX + 16, winY + 34);

  ctx.fillStyle = '#a8b0bc';
  ctx.font = '700 12px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.fillText(
    `${snap.frequency_mhz.toFixed(1)} MHz  ·  ${snap.current_genre.replace(/-/g, ' ').toUpperCase()}  ·  ${Math.round(snap.bpm ?? 124)} BPM  ·  ${snap.current_key}`,
    winX + 16,
    winY + 56,
  );

  const waveY = winY + 138;
  const waveAmp = 48;
  ctx.save();
  ctx.beginPath();
  const pts = 64;
  for (let i = 0; i < pts; i++) {
    const t = i / (pts - 1);
    const x = winX + 14 + t * (winW - 28);
    const sample = getWaveSample(snap, t, timeSec);
    const y = waveY - sample * waveAmp * (0.7 + snap.energy * 0.6);
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  }
  ctx.strokeStyle = accent;
  ctx.shadowColor = accent;
  ctx.shadowBlur = 12;
  ctx.lineWidth = 2.4;
  ctx.stroke();
  ctx.restore();

  const bars = 32;
  const barW = (winW - 36) / bars;
  for (let i = 0; i < bars; i++) {
    const val = getSpectrumBand(snap, i / bars, timeSec);
    const bh = Math.max(3, Math.min(54, val * 58));
    const bx = winX + 18 + i * barW;
    const by = winY + 252 - bh;
    ctx.fillStyle = i % 4 === 0 ? hexToRgba(accent2, 0.5 + val * 0.5) : hexToRgba(accent, 0.35 + val * 0.65);
    ctx.fillRect(bx, by, Math.max(2, barW - 3), bh);
  }

  ctx.fillStyle = 'rgba(255,255,255,0.05)';
  ctx.fillRect(winX + 10, winY + winH - 36, winW - 20, 26);
  ctx.fillStyle = '#dfe3e8';
  ctx.font = '11px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.fillText(`> ${(snap.dj_log || 'The airwaves are dead. The radio plays on.').slice(0, 54)}`, winX + 16, winY + winH - 19);

  // ── Right: Rotary Encoders + Stereo LED VU Ladder ──
  const cutoffNorm = Math.max(
    0,
    Math.min(1, Math.log(Math.max(80, snap.filter_cutoff ?? 4200) / 80) / Math.log(18000 / 80)),
  );
  drawKnob(ctx, 792, 134, 34, snap.energy, 'ENERGY', accent);
  drawKnob(ctx, 792, 278, 34, cutoffNorm, 'CUTOFF', accent);

  const vuX = 876;
  const vuY = 82;
  const segs = 18;
  const segH = 11;
  const segGap = 4;
  const lvls = [snap.meter_l ?? 0.3, snap.meter_r ?? 0.28];
  lvls.forEach((lvl, ch) => {
    const activeCount = Math.round(Math.min(1, lvl * 1.15) * segs);
    for (let s = 0; s < segs; s++) {
      const sy = vuY + (segs - 1 - s) * (segH + segGap);
      const isLit = s < activeCount;
      const segColor = s >= segs - 3 ? '#ff3b30' : s >= segs - 6 ? '#ffb02e' : accent;
      ctx.fillStyle = isLit ? segColor : '#1b1f26';
      ctx.fillRect(vuX + ch * 22, sy, 16, segH);
    }
  });
  ctx.fillStyle = '#8b94a0';
  ctx.font = '700 10px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.textAlign = 'center';
  ctx.fillText('L   R', vuX + 19, vuY + segs * (segH + segGap) + 14);
}

function drawHoloTerrain(
  ctx: CanvasRenderingContext2D,
  snap: RadioSnapshot,
  playing: boolean,
  timeSec: number,
  pal: Palette,
): void {
  const accent = pal.main;
  const pulse = getBeatPulse(snap, playing, timeSec);

  const sky = ctx.createLinearGradient(0, 0, 0, HERO_H);
  sky.addColorStop(0, '#040609');
  sky.addColorStop(0.55, hexToRgba(accent, 0.16));
  sky.addColorStop(1, '#07090d');
  ctx.fillStyle = sky;
  ctx.fillRect(0, 0, HERO_W, HERO_H);

  const horizonY = HERO_H * 0.44;
  const sunR = 54 + pulse * 14;
  const sunGlow = ctx.createRadialGradient(HERO_W / 2, horizonY, 8, HERO_W / 2, horizonY, sunR * 2.2);
  sunGlow.addColorStop(0, hexToRgba(accent, 0.72));
  sunGlow.addColorStop(0.45, hexToRgba(accent, 0.24));
  sunGlow.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = sunGlow;
  ctx.beginPath();
  ctx.arc(HERO_W / 2, horizonY, sunR * 2.2, 0, Math.PI * 2);
  ctx.fill();

  ctx.beginPath();
  ctx.arc(HERO_W / 2, horizonY, sunR, Math.PI, Math.PI * 2);
  ctx.strokeStyle = accent;
  ctx.lineWidth = 2;
  ctx.stroke();

  const rows = 18;
  const cols = 38;
  const speed = playing ? ((snap.bpm ?? 124) / 120) * 1.4 : 0.45;

  for (let r = 0; r < rows; r++) {
    const depth = (r + ((timeSec * speed) % 1)) / rows;
    const yBase = horizonY + Math.pow(depth, 1.85) * (HERO_H - horizonY + 14);
    const spread = 0.25 + depth * 1.15;
    const alpha = 0.16 + depth * 0.80;

    ctx.beginPath();
    for (let c = 0; c <= cols; c++) {
      const u = c / cols - 0.5;
      const x = HERO_W / 2 + u * HERO_W * spread;
      const specVal = getSpectrumBand(snap, Math.min(1, Math.abs(u) * 2), timeSec);
      const ridge =
        Math.sin(u * 14 + r * 0.55 + timeSec * 1.6) * 16 +
        Math.cos(u * 26 - timeSec * 2.2) * 9;
      const valley = Math.min(1, Math.abs(u) * 3.2);
      const lift = (ridge * 0.6 + specVal * 62 * (0.45 + snap.energy * 0.8)) * depth * valley;
      const y = yBase - lift;
      if (c === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.strokeStyle = hexToRgba(accent, alpha);
    ctx.lineWidth = 0.9 + depth * 1.4;
    ctx.stroke();
  }

  ctx.fillStyle = accent;
  ctx.font = '700 18px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.textAlign = 'left';
  ctx.fillText(snap.station_name || 'NULLFUNK NF-01', 24, 38);
  ctx.fillStyle = '#c4cbd6';
  ctx.font = '12px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.fillText(
    `${snap.frequency_mhz.toFixed(1)} MHz · ${snap.current_genre.toUpperCase()} · ${Math.round(snap.bpm ?? 124)} BPM`,
    24,
    58,
  );
}

function drawRadarOrbit(
  ctx: CanvasRenderingContext2D,
  snap: RadioSnapshot,
  playing: boolean,
  timeSec: number,
  pal: Palette,
): void {
  const accent = pal.main;
  const pulse = getBeatPulse(snap, playing, timeSec);
  const cx = HERO_W / 2;
  const cy = HERO_H / 2;

  ctx.fillStyle = '#06080b';
  ctx.fillRect(0, 0, HERO_W, HERO_H);

  for (let i = 1; i <= 4; i++) {
    ctx.beginPath();
    ctx.arc(cx, cy, i * 44, 0, Math.PI * 2);
    ctx.strokeStyle = hexToRgba(accent, i === 2 ? 0.34 : 0.15);
    ctx.lineWidth = 1.2;
    ctx.stroke();
  }

  ctx.strokeStyle = hexToRgba(accent, 0.12);
  ctx.beginPath();
  ctx.moveTo(cx - 210, cy);
  ctx.lineTo(cx + 210, cy);
  ctx.moveTo(cx, cy - 190);
  ctx.lineTo(cx, cy + 190);
  ctx.stroke();

  const sweepAngle = (timeSec * (playing ? 1.8 : 0.7)) % (Math.PI * 2);
  ctx.save();
  ctx.translate(cx, cy);
  ctx.rotate(sweepAngle);
  const beam = ctx.createLinearGradient(0, 0, 176, 0);
  beam.addColorStop(0, hexToRgba(accent, 0.02));
  beam.addColorStop(1, hexToRgba(accent, 0.58));
  ctx.beginPath();
  ctx.moveTo(0, 0);
  ctx.arc(0, 0, 176, -0.28, 0);
  ctx.closePath();
  ctx.fillStyle = beam;
  ctx.fill();
  ctx.restore();

  const bars = 64;
  const baseR = 88 + pulse * 10;
  for (let i = 0; i < bars; i++) {
    const a = (i / bars) * Math.PI * 2 - Math.PI / 2;
    const v = getSpectrumBand(snap, i / bars, timeSec);
    const len = 10 + v * 78 * (0.65 + snap.energy * 0.6);
    ctx.beginPath();
    ctx.moveTo(cx + Math.cos(a) * baseR, cy + Math.sin(a) * baseR);
    ctx.lineTo(cx + Math.cos(a) * (baseR + len), cy + Math.sin(a) * (baseR + len));
    ctx.strokeStyle = hexToRgba(accent, 0.35 + v * 0.65);
    ctx.lineWidth = 3;
    ctx.lineCap = 'round';
    ctx.stroke();
  }

  ctx.fillStyle = '#090b0f';
  ctx.beginPath();
  ctx.arc(cx, cy, 62, 0, Math.PI * 2);
  ctx.fill();
  ctx.strokeStyle = accent;
  ctx.lineWidth = 2;
  ctx.stroke();

  ctx.fillStyle = accent;
  ctx.font = '700 24px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.textAlign = 'center';
  ctx.fillText(`${snap.frequency_mhz.toFixed(1)}`, cx, cy + 4);
  ctx.fillStyle = '#9aa3b0';
  ctx.font = '700 10px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.fillText('MHz // LOCK', cx, cy + 22);

  ctx.textAlign = 'left';
  ctx.fillStyle = accent;
  ctx.font = '700 15px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.fillText(snap.station_name || 'NULLFUNK NF-01', 24, 36);
  ctx.fillStyle = '#9aa3b0';
  ctx.font = '11px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.fillText(`${snap.current_genre.toUpperCase()} · ${Math.round(snap.bpm ?? 124)} BPM · ${snap.current_key}`, 24, 56);
}

function drawFmTuner(
  ctx: CanvasRenderingContext2D,
  snap: RadioSnapshot,
  playing: boolean,
  timeSec: number,
  pal: Palette,
): void {
  const accent = pal.main;
  const pulse = getBeatPulse(snap, playing, timeSec);

  ctx.fillStyle = '#080a0d';
  ctx.fillRect(0, 0, HERO_W, HERO_H);

  const dx = 42;
  const dy = 72;
  const dw = HERO_W - 84;
  const dh = 220;

  const glass = ctx.createLinearGradient(dx, dy, dx, dy + dh);
  glass.addColorStop(0, '#0d1117');
  glass.addColorStop(0.5, hexToRgba(accent, 0.10));
  glass.addColorStop(1, '#07090c');
  ctx.fillStyle = glass;
  ctx.fillRect(dx, dy, dw, dh);
  ctx.strokeStyle = '#313742';
  ctx.lineWidth = 2;
  ctx.strokeRect(dx, dy, dw, dh);

  const minF = 87.5;
  const maxF = 108.0;
  const padX = 36;
  const spanW = dw - padX * 2;
  for (let f = 88; f <= 108; f += 0.5) {
    const t = (f - minF) / (maxF - minF);
    const x = dx + padX + t * spanW;
    const isMajor = Math.abs(f - Math.round(f)) < 0.01 && Math.round(f) % 2 === 0;
    const tickH = isMajor ? 32 : 16;
    ctx.beginPath();
    ctx.moveTo(x, dy + 82);
    ctx.lineTo(x, dy + 82 + tickH);
    ctx.strokeStyle = isMajor ? '#d8dde6' : '#555d6b';
    ctx.lineWidth = isMajor ? 2 : 1;
    ctx.stroke();

    if (isMajor) {
      ctx.fillStyle = '#b7c0cc';
      ctx.font = '700 13px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.textAlign = 'center';
      ctx.fillText(String(f), x, dy + 66);
    }
  }

  const freq = Math.max(minF, Math.min(maxF, snap.frequency_mhz || 94.2));
  const needleX = dx + padX + ((freq - minF) / (maxF - minF)) * spanW;
  ctx.save();
  ctx.beginPath();
  ctx.moveTo(needleX, dy + 16);
  ctx.lineTo(needleX, dy + dh - 16);
  ctx.strokeStyle = accent;
  ctx.shadowColor = accent;
  ctx.shadowBlur = 16;
  ctx.lineWidth = 3.5;
  ctx.stroke();
  ctx.restore();

  ctx.beginPath();
  for (let i = 0; i < 96; i++) {
    const t = i / 95;
    const x = dx + 18 + t * (dw - 36);
    const s = getWaveSample(snap, t, timeSec);
    const y = dy + dh - 44 - s * 28;
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  }
  ctx.strokeStyle = hexToRgba(accent, 0.72);
  ctx.lineWidth = 1.8;
  ctx.stroke();

  ctx.fillStyle = accent;
  ctx.font = '700 22px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.textAlign = 'left';
  ctx.fillText(`${freq.toFixed(1)} MHz  //  ${snap.station_name || 'NULLFUNK NF-01'}`, 44, 48);

  ctx.fillStyle = '#c0c7d1';
  ctx.font = '12px ui-monospace, SFMono-Regular, Menlo, monospace';
  ctx.fillText(
    `GENRE: ${snap.current_genre.toUpperCase()}   ·   BPM: ${Math.round(snap.bpm ?? 124)}   ·   SIGNAL: ${Math.round((1 - snap.radio_static) * 100)}%   ·   STEREO ${pulse > 0.35 ? 'LOCKED' : 'STANDBY'}`,
    44,
    336,
  );
  ctx.fillStyle = '#8b94a0';
  ctx.fillText(`> ${(snap.dj_log || 'The airwaves are dead. The radio plays on.').slice(0, 84)}`, 44, 366);
}

export function drawHeroVisual(
  ctx: CanvasRenderingContext2D,
  mode: HeroVisualMode,
  snap: RadioSnapshot,
  playing: boolean,
  timeSec: number,
  pal: Palette,
  activity: ModelActivity,
): void {
  ctx.clearRect(0, 0, HERO_W, HERO_H);
  if (mode === 'chassis') {
    drawChassis(ctx, snap, playing, timeSec, pal, activity);
  } else if (mode === 'holo') {
    drawHoloTerrain(ctx, snap, playing, timeSec, pal);
  } else if (mode === 'radar') {
    drawRadarOrbit(ctx, snap, playing, timeSec, pal);
  } else {
    drawFmTuner(ctx, snap, playing, timeSec, pal);
  }

  ctx.fillStyle = 'rgba(0,0,0,0.10)';
  for (let y = 0; y < HERO_H; y += 4) {
    ctx.fillRect(0, y, HERO_W, 1);
  }
}
