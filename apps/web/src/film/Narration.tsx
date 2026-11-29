import { useEffect, useMemo, useState } from 'react';
import manifest from '../../public/audio/narration/manifest.json';
import { lineAt, NARRATION, SPEAKERS, tour, useTourStarted } from './tour';

/** Spoken length of each narration clip (seconds), from the Chatterbox manifest. */
const CLIP_SECS: Record<string, number> = Object.fromEntries(
  (manifest as { id: string; duration: number }[]).map((c) => [c.id, c.duration]),
);

const LEAD_IN = 0.12; // the voice starts a beat after the line
const TAIL = 0.25; // and trails off before the clip ends

interface Word {
  text: string;
  start: number;
}

/**
 * Estimated word onsets: the clip's spoken time is shared out by word length,
 * with small extra pauses after commas / dashes and longer ones after sentence ends.
 */
function timeWords(text: string, secs: number): Word[] {
  const words = text.split(/\s+/).filter(Boolean);
  const weight = (w: string) => {
    let k = Math.max(2, w.replace(/[^\p{L}\p{N}]/gu, '').length) + 1.5;
    if (/[,;:—–]$/.test(w) || w === '—') k += 3;
    if (/[.!?]$/.test(w)) k += 5;
    return k;
  };
  const weights = words.map(weight);
  const total = weights.reduce((a, b) => a + b, 0);
  const span = Math.max(0.5, secs - LEAD_IN - TAIL);
  let t = LEAD_IN;
  return words.map((w, i) => {
    const word = { text: w, start: t };
    t += (weights[i] / total) * span;
    return word;
  });
}

/**
 * Flat cinema subtitles over a soft bottom gradient. Words light up as they are
 * spoken: said words are bright, the current word carries the accent, upcoming
 * words stay dim.
 */
export function Narration() {
  const started = useTourStarted();
  const [state, setState] = useState({ index: -1, local: 0 });

  useEffect(() => {
    let raf = 0;
    const tick = () => {
      const { index, local } = lineAt(tour.now);
      setState((prev) => (prev.index === index && Math.abs(prev.local - local) < 0.03 ? prev : { index, local }));
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, []);

  const line = state.index >= 0 ? NARRATION[state.index] : null;
  const words = useMemo(
    () => (line?.text ? timeWords(line.text, CLIP_SECS[line.id] ?? line.secs * 0.9) : []),
    [line],
  );

  if (!started || !line || !line.text || line.speaker === 'none') return null;
  const now = state.local;
  let current = -1;
  for (let i = 0; i < words.length && words[i].start <= now; i++) current = i;

  return (
    <div className="narration" aria-live="polite">
      <div className="narration-line" key={state.index}>
        <span className={`narration-speaker speaker-${line.speaker}`}>{SPEAKERS[line.speaker]}</span>
        <p>
          {words.map((w, i) => (
            <span key={i} className={i < current ? 'w said' : i === current ? 'w now' : 'w'}>
              {w.text}{' '}
            </span>
          ))}
        </p>
      </div>
    </div>
  );
}
