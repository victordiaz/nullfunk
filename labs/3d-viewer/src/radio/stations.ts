// Mirror of `RADIO_STATIONS` and `station_for_frequency` in
// src/engine/generator.rs (the NULLFUNK radio generator). Keep in sync.

export type LiveGenre =
  | 'berlin-techno'
  | 'acid-house'
  | 'melodic-techno'
  | 'dub-techno'
  | 'house'
  | 'lofi-hiphop'
  | 'dubstep'
  | 'trap'
  | 'drum-and-bass'
  | 'synthwave'
  | 'rock'
  | 'jazz'
  | 'classical'
  | 'ambient';

export interface RadioStation {
  frequency_mhz: number;
  genre: LiveGenre;
  name: string;
  default_key: string;
}

export const FM_MIN = 87.5;
export const FM_MAX = 108.0;

export const RADIO_STATIONS: RadioStation[] = [
  { frequency_mhz: 88.1, genre: 'ambient', name: 'ASHES AMBIENT', default_key: 'D minor' },
  { frequency_mhz: 89.5, genre: 'classical', name: 'VAULT CHAMBER CLASSICAL', default_key: 'C minor' },
  { frequency_mhz: 90.9, genre: 'lofi-hiphop', name: 'SPREE RAIN LO-FI', default_key: 'C major' },
  { frequency_mhz: 92.3, genre: 'jazz', name: 'RUINS JAZZ', default_key: 'G minor' },
  { frequency_mhz: 93.7, genre: 'dub-techno', name: 'SUBWAY DUB', default_key: 'F minor' },
  { frequency_mhz: 95.1, genre: 'berlin-techno', name: 'BUNKER 04 TECHNO', default_key: 'F minor' },
  { frequency_mhz: 96.5, genre: 'acid-house', name: 'ACID FALLOUT', default_key: 'A minor' },
  { frequency_mhz: 97.9, genre: 'house', name: 'RUST BELT HOUSE', default_key: 'D minor' },
  { frequency_mhz: 99.3, genre: 'melodic-techno', name: 'IRON HORIZON MELODIC', default_key: 'E minor' },
  { frequency_mhz: 100.7, genre: 'synthwave', name: 'NEON WASTELAND', default_key: 'A minor' },
  { frequency_mhz: 102.1, genre: 'rock', name: 'OUTPOST ROCK', default_key: 'E minor' },
  { frequency_mhz: 103.5, genre: 'trap', name: 'FALLOUT 808 TRAP', default_key: 'C minor' },
  { frequency_mhz: 104.9, genre: 'dubstep', name: 'REACTOR DUBSTEP', default_key: 'F minor' },
  { frequency_mhz: 106.7, genre: 'drum-and-bass', name: 'SOLAR DNB', default_key: 'G minor' },
];

/** Nearest station and signal strength, exactly as `station_for_frequency` in Rust. */
export function stationForFrequency(mhz: number): { station: RadioStation; signal: number } {
  const f = Number.isFinite(mhz) ? Math.min(FM_MAX, Math.max(FM_MIN, mhz)) : 95.1;
  let best = RADIO_STATIONS[0];
  let bestDist = Math.abs(f - best.frequency_mhz);
  for (const st of RADIO_STATIONS.slice(1)) {
    const d = Math.abs(f - st.frequency_mhz);
    if (d < bestDist) {
      best = st;
      bestDist = d;
    }
  }
  // Full lock within 0.1 MHz; drops linearly to 0.08 between stations (~0.7 MHz away)
  const signal = Math.min(1, Math.max(0.08, 1 - Math.max(0, bestDist - 0.08) / 0.72));
  return { station: best, signal };
}

/** Next / previous station from a frequency (for the +/− seek buttons). */
export function seekStation(mhz: number, dir: 1 | -1): RadioStation {
  const list = dir > 0 ? RADIO_STATIONS : [...RADIO_STATIONS].reverse();
  const next = list.find((s) => (dir > 0 ? s.frequency_mhz > mhz + 0.05 : s.frequency_mhz < mhz - 0.05));
  return next ?? list[0]; // wrap around the dial
}

/** Typical tempo per genre, used by the mock generator only. */
export const GENRE_BPM: Record<LiveGenre, number> = {
  'berlin-techno': 132,
  'acid-house': 126,
  'melodic-techno': 124,
  'dub-techno': 118,
  house: 124,
  'lofi-hiphop': 82,
  dubstep: 140,
  trap: 140,
  'drum-and-bass': 174,
  synthwave: 100,
  rock: 120,
  jazz: 96,
  classical: 72,
  ambient: 60,
};

/** Station memories on the NF-01's six top keys (Key_1 … Key_6). */
export const PRESETS: number[] = [95.1, 96.5, 93.7, 100.7, 92.3, 88.1];

/** Index of the preset matching a frequency (within 0.05 MHz), or −1. */
export function presetFor(mhz: number): number {
  return PRESETS.findIndex((f) => Math.abs(f - mhz) < 0.05);
}
