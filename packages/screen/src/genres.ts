/**
 * Canonical 28 v2 genres & FM band stations for NULLFUNK NF-01.
 * Exact 1:1 mirror of `LiveGenre` and `RADIO_STATIONS` in `labs/audio-engine/src/engine/generator.rs`.
 */

export type LiveGenre =
  | 'ambient'
  | 'dark-ambient'
  | 'drone'
  | 'classical'
  | 'neo-classical'
  | 'lofi-hiphop'
  | 'jazz'
  | 'bossa-nova'
  | 'soul-funk'
  | 'reggae-dub'
  | 'downtempo'
  | 'afrobeat'
  | 'berlin-techno'
  | 'minimal-techno'
  | 'dub-techno'
  | 'acid-house'
  | 'house'
  | 'deep-house'
  | 'melodic-techno'
  | 'synthwave'
  | 'vaporwave'
  | 'shoegaze'
  | 'post-rock'
  | 'rock'
  | 'trap'
  | 'dubstep'
  | 'drum-and-bass'
  | 'liquid-dnb';

export type GenreFamily =
  | 'Ambient'
  | 'Classical'
  | 'Groove'
  | 'Club'
  | 'Synth'
  | 'Guitar'
  | 'Bass';

export interface GenreInfo {
  slug: LiveGenre;
  displayName: string;
  defaultBpm: number;
  defaultKey: string;
  defaultSwing: number;
  family: GenreFamily;
  frequencyMhz: number;
  stationName: string;
}

export interface RadioStation {
  frequency_mhz: number;
  genre: LiveGenre;
  name: string;
  default_key: string;
  default_bpm: number;
  display_name: string;
  family: GenreFamily;
}

export const FM_MIN = 87.5;
export const FM_MAX = 108.0;

/** All 28 canonical v2 genres ordered monotonically across the 87.5–108.0 MHz FM dial. */
export const LIVE_GENRES: readonly GenreInfo[] = [
  {
    slug: 'ambient',
    displayName: 'Ambient',
    defaultBpm: 76,
    defaultKey: 'D minor',
    defaultSwing: 0.0,
    family: 'Ambient',
    frequencyMhz: 87.7,
    stationName: 'DRIFTWOOD 88 // ASH AMBIENT',
  },
  {
    slug: 'dark-ambient',
    displayName: 'Dark Ambient',
    defaultBpm: 64,
    defaultKey: 'C phrygian',
    defaultSwing: 0.0,
    family: 'Ambient',
    frequencyMhz: 88.4,
    stationName: 'ABYSSAL 88 // SUBTERRANEAN',
  },
  {
    slug: 'drone',
    displayName: 'Drone',
    defaultBpm: 60,
    defaultKey: 'D minor',
    defaultSwing: 0.0,
    family: 'Ambient',
    frequencyMhz: 89.1,
    stationName: 'MONOLITH 89 // DEEP DRONE',
  },
  {
    slug: 'classical',
    displayName: 'Classical',
    defaultBpm: 96,
    defaultKey: 'C minor',
    defaultSwing: 0.0,
    family: 'Classical',
    frequencyMhz: 89.8,
    stationName: 'CONSERVATORY RUIN // CHAMBER FM',
  },
  {
    slug: 'neo-classical',
    displayName: 'Neo-Classical',
    defaultBpm: 76,
    defaultKey: 'A minor',
    defaultSwing: 0.0,
    family: 'Classical',
    frequencyMhz: 90.5,
    stationName: 'FELT ROOM // NEO-CLASSICAL',
  },
  {
    slug: 'lofi-hiphop',
    displayName: 'Lo-Fi Hip-Hop',
    defaultBpm: 82,
    defaultKey: 'C major',
    defaultSwing: 0.24,
    family: 'Groove',
    frequencyMhz: 91.3,
    stationName: 'RUSTY TAPE // LO-FI SHELTER',
  },
  {
    slug: 'jazz',
    displayName: 'Jazz',
    defaultBpm: 116,
    defaultKey: 'G minor',
    defaultSwing: 0.34,
    family: 'Groove',
    frequencyMhz: 92.0,
    stationName: 'VELVET BUNKER // SMOKE JAZZ',
  },
  {
    slug: 'bossa-nova',
    displayName: 'Bossa Nova',
    defaultBpm: 122,
    defaultKey: 'F major',
    defaultSwing: 0.08,
    family: 'Groove',
    frequencyMhz: 92.7,
    stationName: 'SOLAR VERANDA // BOSSA FM',
  },
  {
    slug: 'soul-funk',
    displayName: 'Soul Funk',
    defaultBpm: 108,
    defaultKey: 'E dorian',
    defaultSwing: 0.16,
    family: 'Groove',
    frequencyMhz: 93.5,
    stationName: 'CHROME GROOVE // SOUL FUNK',
  },
  {
    slug: 'berlin-techno',
    displayName: 'Berlin Techno',
    defaultBpm: 134,
    defaultKey: 'F minor',
    defaultSwing: 0.04,
    family: 'Club',
    frequencyMhz: 94.2,
    stationName: 'BUNKER 04 // BERLIN DUST',
  },
  {
    slug: 'minimal-techno',
    displayName: 'Minimal Techno',
    defaultBpm: 128,
    defaultKey: 'F minor',
    defaultSwing: 0.08,
    family: 'Club',
    frequencyMhz: 95.0,
    stationName: 'GRID 09 // MINIMAL PULSE',
  },
  {
    slug: 'dub-techno',
    displayName: 'Dub Techno',
    defaultBpm: 122,
    defaultKey: 'F minor',
    defaultSwing: 0.14,
    family: 'Club',
    frequencyMhz: 95.7,
    stationName: 'SUB-BASEMENT // DUB ECHO',
  },
  {
    slug: 'reggae-dub',
    displayName: 'Reggae Dub',
    defaultBpm: 76,
    defaultKey: 'G minor',
    defaultSwing: 0.18,
    family: 'Groove',
    frequencyMhz: 96.4,
    stationName: 'KINGSTON RELAY // ROOTS DUB',
  },
  {
    slug: 'acid-house',
    displayName: 'Acid House',
    defaultBpm: 126,
    defaultKey: 'A minor',
    defaultSwing: 0.14,
    family: 'Club',
    frequencyMhz: 97.1,
    stationName: 'ACID REACTOR // 303 SECTOR',
  },
  {
    slug: 'house',
    displayName: 'House',
    defaultBpm: 124,
    defaultKey: 'D minor',
    defaultSwing: 0.14,
    family: 'Club',
    frequencyMhz: 97.8,
    stationName: 'SOLAR ROOFTOP // WAREHOUSE FM',
  },
  {
    slug: 'deep-house',
    displayName: 'Deep House',
    defaultBpm: 121,
    defaultKey: 'D dorian',
    defaultSwing: 0.16,
    family: 'Club',
    frequencyMhz: 98.5,
    stationName: 'VELVET SUB // DEEP HOUSE',
  },
  {
    slug: 'downtempo',
    displayName: 'Downtempo',
    defaultBpm: 90,
    defaultKey: 'A minor',
    defaultSwing: 0.16,
    family: 'Groove',
    frequencyMhz: 99.3,
    stationName: 'ASHFALL 99 // DOWNTEMPO',
  },
  {
    slug: 'melodic-techno',
    displayName: 'Melodic Techno',
    defaultBpm: 125,
    defaultKey: 'E minor',
    defaultSwing: 0.04,
    family: 'Club',
    frequencyMhz: 100.1,
    stationName: 'HORIZON RELAY // MELODIC PULSE',
  },
  {
    slug: 'afrobeat',
    displayName: 'Afrobeat',
    defaultBpm: 116,
    defaultKey: 'G mixolydian',
    defaultSwing: 0.12,
    family: 'Groove',
    frequencyMhz: 100.9,
    stationName: 'LAGOS SIGNAL // AFROBEAT FM',
  },
  {
    slug: 'synthwave',
    displayName: 'Synthwave',
    defaultBpm: 110,
    defaultKey: 'A minor',
    defaultSwing: 0.0,
    family: 'Synth',
    frequencyMhz: 101.7,
    stationName: 'NEON WASTELAND // OUTRUN 84',
  },
  {
    slug: 'vaporwave',
    displayName: 'Vaporwave',
    defaultBpm: 80,
    defaultKey: 'Eb major',
    defaultSwing: 0.06,
    family: 'Synth',
    frequencyMhz: 102.4,
    stationName: 'MALL GHOST // VAPORWAVE 95',
  },
  {
    slug: 'rock',
    displayName: 'Rock',
    defaultBpm: 124,
    defaultKey: 'E minor',
    defaultSwing: 0.0,
    family: 'Guitar',
    frequencyMhz: 103.2,
    stationName: 'IRON BRIDGE // GRIT ROCK',
  },
  {
    slug: 'shoegaze',
    displayName: 'Shoegaze',
    defaultBpm: 122,
    defaultKey: 'D major',
    defaultSwing: 0.0,
    family: 'Guitar',
    frequencyMhz: 103.9,
    stationName: 'STATIC BLOOM // SHOEGAZE',
  },
  {
    slug: 'post-rock',
    displayName: 'Post-Rock',
    defaultBpm: 108,
    defaultKey: 'G major',
    defaultSwing: 0.0,
    family: 'Guitar',
    frequencyMhz: 104.6,
    stationName: 'SKYLINE RUIN // POST-ROCK',
  },
  {
    slug: 'trap',
    displayName: 'Trap',
    defaultBpm: 142,
    defaultKey: 'C minor',
    defaultSwing: 0.0,
    family: 'Bass',
    frequencyMhz: 105.4,
    stationName: 'CONCRETE SUB // 808 TRAP',
  },
  {
    slug: 'dubstep',
    displayName: 'Dubstep',
    defaultBpm: 140,
    defaultKey: 'F minor',
    defaultSwing: 0.0,
    family: 'Bass',
    frequencyMhz: 106.2,
    stationName: 'FAULTLINE // WOBBLE DUB',
  },
  {
    slug: 'drum-and-bass',
    displayName: 'Drum & Bass',
    defaultBpm: 172,
    defaultKey: 'G minor',
    defaultSwing: 0.0,
    family: 'Bass',
    frequencyMhz: 107.0,
    stationName: 'SOLAR FLARE // BREAKCORE DNB',
  },
  {
    slug: 'liquid-dnb',
    displayName: 'Liquid DnB',
    defaultBpm: 174,
    defaultKey: 'F minor',
    defaultSwing: 0.0,
    family: 'Bass',
    frequencyMhz: 107.8,
    stationName: 'RIVERLINE 107 // LIQUID DNB',
  },
] as const;

export const GENRE_BY_SLUG: Record<LiveGenre, GenreInfo> = Object.fromEntries(
  LIVE_GENRES.map((g) => [g.slug, g]),
) as Record<LiveGenre, GenreInfo>;

export const GENRE_BPM: Record<LiveGenre, number> = Object.fromEntries(
  LIVE_GENRES.map((g) => [g.slug, g.defaultBpm]),
) as Record<LiveGenre, number>;

export const RADIO_STATIONS: readonly RadioStation[] = LIVE_GENRES.map((g) => ({
  frequency_mhz: g.frequencyMhz,
  genre: g.slug,
  name: g.stationName,
  default_key: g.defaultKey,
  default_bpm: g.defaultBpm,
  display_name: g.displayName,
  family: g.family,
}));

/** Nearest station and signal strength (0.08..=1.0), matching `station_for_frequency` in Rust. */
export function stationForFrequency(mhz: number): { station: RadioStation; signal: number } {
  const f = Number.isFinite(mhz) ? Math.min(FM_MAX, Math.max(FM_MIN, mhz)) : 94.2;
  let best = RADIO_STATIONS[0];
  let bestDist = Math.abs(f - best.frequency_mhz);
  for (let i = 1; i < RADIO_STATIONS.length; i++) {
    const st = RADIO_STATIONS[i];
    const d = Math.abs(f - st.frequency_mhz);
    if (d < bestDist) {
      best = st;
      bestDist = d;
    }
  }
  // Full lock within 0.06 MHz; drops linearly over 0.30 MHz to 0.08 between stations.
  const signal = Math.min(1, Math.max(0.08, 1 - Math.max(0, bestDist - 0.06) / 0.30));
  return { station: best, signal };
}

/** Look up canonical station info for a given genre slug. */
export function stationForGenre(genre: LiveGenre): RadioStation {
  return RADIO_STATIONS.find((s) => s.genre === genre) ?? RADIO_STATIONS[9];
}

/** Next / previous station from a frequency (for +/− seek buttons). */
export function seekStation(mhz: number, dir: 1 | -1): RadioStation {
  const list = dir > 0 ? RADIO_STATIONS : [...RADIO_STATIONS].reverse();
  const next = list.find((s) =>
    dir > 0 ? s.frequency_mhz > mhz + 0.05 : s.frequency_mhz < mhz - 0.05,
  );
  return next ?? list[0];
}
