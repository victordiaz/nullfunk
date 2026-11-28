import { useEffect, useRef } from 'react';
import { lineAt, tour, useTourActive, useTourMuted, useTourPaused, useTourStarted, type MusicCue } from '../tour';

const asset = (p: string) => `${import.meta.env.BASE_URL}${p}`;

/**
 * Syncs Chatterbox narration clips (Victor & Imanol), commercial SFX,
 * and the pre-generated NF-01 Rust demo audio track to the tour clock.
 */
export function TourAudio() {
  const active = useTourActive();
  const started = useTourStarted();
  const paused = useTourPaused();
  const muted = useTourMuted();

  const voiceRef = useRef<HTMLAudioElement | null>(null);
  const sfxRef = useRef<HTMLAudioElement | null>(null);
  const musicRef = useRef<HTMLAudioElement | null>(null);
  const lastIndex = useRef<number>(-1);
  const musicTarget = useRef<number>(0);

  // Create persistent looping music bed element once
  useEffect(() => {
    const music = new Audio(asset('audio/demo-track.mp3'));
    music.loop = true;
    music.volume = 0;
    music.preload = 'auto';
    musicRef.current = music;
    return () => {
      music.pause();
      voiceRef.current?.pause();
      sfxRef.current?.pause();
    };
  }, []);

  // Mute / pause sync
  useEffect(() => {
    const m = muted || !active || !started;
    if (voiceRef.current) voiceRef.current.muted = m;
    if (sfxRef.current) sfxRef.current.muted = m;
    if (musicRef.current) musicRef.current.muted = m;

    if (!active || !started || paused) {
      voiceRef.current?.pause();
      sfxRef.current?.pause();
      musicRef.current?.pause();
      if (!active || !started) lastIndex.current = -1;
    } else {
      voiceRef.current?.play().catch(() => undefined);
      if (musicTarget.current > 0.01) {
        musicRef.current?.play().catch(() => undefined);
      }
    }
  }, [active, started, paused, muted]);

  // Poll tour clock to trigger narration lines, SFX cues, and smooth music ducking
  useEffect(() => {
    if (!active || !started) return;
    let raf = 0;

    const targetForCue = (cue?: MusicCue) => {
      if (cue === 'bed') return 0.22;
      if (cue === 'swell') return 0.36;
      return 0;
    };

    const tick = () => {
      const { index, line, local } = lineAt(tour.now);

      if (index !== lastIndex.current) {
        lastIndex.current = index;

        // Stop previous voice clip
        if (voiceRef.current) {
          voiceRef.current.pause();
          voiceRef.current = null;
        }
        // Start new Chatterbox voice clip
        if (line.audio) {
          const v = new Audio(asset(line.audio));
          v.muted = tour.muted;
          v.volume = 0.96;
          if (local > 0.25 && local < line.secs - 0.5) {
            v.currentTime = local;
          }
          voiceRef.current = v;
          if (!tour.paused) v.play().catch(() => undefined);
        }

        // Trigger one-shot SFX cue
        if (line.sfx && local < 1.2) {
          if (sfxRef.current) {
            sfxRef.current.pause();
          }
          const s = new Audio(asset(line.sfx));
          s.muted = tour.muted;
          s.volume = line.id === 'intro' || line.id === 'outro' ? 0.55 : 0.42;
          sfxRef.current = s;
          if (!tour.paused) s.play().catch(() => undefined);
        }
      }

      // Smoothly ramp the pre-generated NF-01 music bed
      const desired = targetForCue(line.music);
      musicTarget.current = desired;
      const music = musicRef.current;
      if (music && !tour.paused) {
        if (desired > 0.01 && music.paused) {
          music.play().catch(() => undefined);
        }
        const cur = music.volume;
        const next = cur + (desired - cur) * 0.04;
        music.volume = Math.max(0, Math.min(1, next));
        if (desired === 0 && next < 0.008 && !music.paused) {
          music.pause();
          music.currentTime = 0;
        }
      }

      raf = requestAnimationFrame(tick);
    };

    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [active, started]);

  return null;
}
