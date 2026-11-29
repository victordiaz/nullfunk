import { useEffect, useRef } from 'react';
import { radio } from '@nullfunk/screen';
import { wasmAudio } from '../audio/wasmAudioEngine';
import {
  DEMO_PRESET_1,
  DEMO_PRESET_2,
  DEMO_PRESET_2_PROMPT_SECS,
  lineAt,
  registerAudioUnlocker,
  tour,
  useTourActive,
  useTourMuted,
  useTourPaused,
  useTourStarted,
  type MusicCue,
} from './tour';

const asset = (p: string) => `${import.meta.env.BASE_URL}${p}`;

// 1-sample silent PCM WAV used to unlock persistent <audio> elements inside a user click gesture (Safari)
const SILENT_WAV =
  'data:audio/wav;base64,UklGRiQAAABXQVZFZm10IBAAAAABAAEAQB8AAEAfAAABAAgAZGF0YQAAAAA=';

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
  const voiceSrcRef = useRef<string>('');
  const voiceHasClip = useRef<boolean>(false);
  const sfxHasClip = useRef<boolean>(false);
  const lastIndex = useRef<number>(-1);
  const lastSeekSeq = useRef<number>(-1);
  const lastDemoStep = useRef<string>('');
  const musicTarget = useRef<number>(0);

  // Create persistent audio elements once and register synchronous Safari unlock
  useEffect(() => {
    const voice = new Audio();
    voice.preload = 'auto';
    voice.volume = 0.96;

    const sfx = new Audio();
    sfx.preload = 'auto';

    const music = new Audio(asset('audio/demo-track.mp3'));
    music.loop = true;
    music.volume = 0;
    music.preload = 'auto';

    voiceRef.current = voice;
    sfxRef.current = sfx;
    musicRef.current = music;

    registerAudioUnlocker(() => {
      const entries: [HTMLAudioElement, () => boolean][] = [
        [voice, () => voiceHasClip.current],
        [sfx, () => sfxHasClip.current],
        [music, () => musicTarget.current > 0.01],
      ];
      for (const [el, isActive] of entries) {
        if (!el.getAttribute('src')) el.src = SILENT_WAV;
        const unlockSrc = el.src;
        el.muted = true;
        const p = el.play();
        if (p) {
          p.then(() => {
            if (el.src === unlockSrc && !isActive()) {
              el.pause();
              el.currentTime = 0;
            }
            el.muted = tour.muted;
          }).catch(() => {
            el.muted = tour.muted;
          });
        }
      }
    });

    return () => {
      registerAudioUnlocker(null);
      voice.pause();
      sfx.pause();
      music.pause();
    };
  }, []);

  // Mute / pause sync
  useEffect(() => {
    const m = muted || !active || !started;
    const voice = voiceRef.current;
    const sfx = sfxRef.current;
    const music = musicRef.current;

    if (voice) voice.muted = m;
    if (sfx) sfx.muted = m;
    if (music) music.muted = m;

    if (!active || !started || paused) {
      voice?.pause();
      sfx?.pause();
      music?.pause();
      if (!active || !started) {
        lastIndex.current = -1;
        lastSeekSeq.current = -1;
        lastDemoStep.current = '';
        voiceHasClip.current = false;
        sfxHasClip.current = false;
      } else if (paused) {
        wasmAudio.setMuted(true);
      }
    } else {
      if (voice && voiceHasClip.current && !voice.ended) {
        voice.play().catch(() => undefined);
      }
      if (sfx && sfxHasClip.current && !sfx.ended && sfx.currentTime > 0) {
        sfx.play().catch(() => undefined);
      }
      if (music && musicTarget.current > 0.01) {
        music.play().catch(() => undefined);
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
      const beatChanged = index !== lastIndex.current;
      const seekChanged = tour.seekSeq !== lastSeekSeq.current;

      if (beatChanged || seekChanged) {
        lastIndex.current = index;
        lastSeekSeq.current = tour.seekSeq;
        const syncSeq = tour.seekSeq;

        const voice = voiceRef.current;
        const sfx = sfxRef.current;

        // Stop any active SFX unconditionally so old effects never survive timeline jumps
        if (sfx) {
          sfx.pause();
          sfx.currentTime = 0;
          sfxHasClip.current = false;
        }

        // Sync or start Chatterbox voice clip on persistent voice element
        if (voice) {
          voice.pause();
          voiceHasClip.current = false;

          if (line.audio && local < line.secs - 0.5) {
            const url = asset(line.audio);
            const seekPos = local > 0.25 ? local : 0;

            const startVoiceAt = () => {
              if (lastIndex.current !== index || lastSeekSeq.current !== syncSeq) return;
              const dur = Number.isFinite(voice.duration) ? voice.duration : line.secs;
              if (seekPos >= dur - 0.1) return;
              voice.currentTime = seekPos;
              voice.muted = tour.muted;
              voice.volume = 0.96;
              voiceHasClip.current = true;
              if (!tour.paused) voice.play().catch(() => undefined);
            };

            if (voiceSrcRef.current !== url) {
              voiceSrcRef.current = url;
              voice.src = url;
              voice.addEventListener('loadedmetadata', startVoiceAt, { once: true });
              voice.load();
            } else if (voice.readyState >= 1) {
              startVoiceAt();
            } else {
              voice.addEventListener('loadedmetadata', startVoiceAt, { once: true });
            }
          }
        }

        // Trigger one-shot SFX cue on persistent sfx element
        if (sfx && line.sfx && local < 1.2) {
          sfx.src = asset(line.sfx);
          sfx.currentTime = 0;
          sfx.muted = tour.muted;
          sfx.volume = line.id === 'intro' || line.id === 'outro' ? 0.55 : 0.42;
          sfxHasClip.current = true;
          if (!tour.paused) sfx.play().catch(() => undefined);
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

      // Live Rust WASM synth cues during dedicated offline demo windows (zero live LLM required)
      const isLiveSynthWindow =
        !tour.paused &&
        !tour.muted &&
        (line.demoCue === 'dial-sweep' || line.demoCue === 'apply-preset-1' || line.demoCue === 'apply-preset-2');
      wasmAudio.setMuted(!isLiveSynthWindow);

      if (line.demoCue === 'dial-sweep') {
        const sub = local < 2.0 ? 'dial-0' : local < 4.0 ? 'dial-1' : 'dial-2';
        if (lastDemoStep.current !== sub) {
          lastDemoStep.current = sub;
          if (sub === 'dial-0') {
            radio.selectGenre('berlin-techno');
            radio.setLayout('Wireframe');
          } else if (sub === 'dial-1') {
            radio.selectGenre('acid-house');
            radio.setLayout('Spectrum');
          } else {
            radio.selectGenre('jazz');
          }
        }
      } else if (line.demoCue === 'prompt-preset-1') {
        if (lastDemoStep.current !== 'prompt-preset-1') {
          lastDemoStep.current = 'prompt-preset-1';
          radio.setModelActivity({
            phase: 'thinking',
            backend: 'OFFLINE DEMO PRESET',
            modelName: 'Qwen3-0.6B v3 (Pair 01)',
            detail: `Prompt: "${DEMO_PRESET_1.input}"`,
          });
        }
      } else if (line.demoCue === 'apply-preset-1') {
        if (lastDemoStep.current !== 'apply-preset-1') {
          lastDemoStep.current = 'apply-preset-1';
          wasmAudio.applyDirectiveJson(JSON.stringify(DEMO_PRESET_1.directive));
          radio.setLayout('OP-1 Rig');
          radio.setModelActivity({
            phase: 'ready',
            backend: 'OFFLINE DEMO PRESET',
            modelName: 'Qwen3-0.6B v3 (Pair 01)',
            detail: `Active: ${DEMO_PRESET_1.directive.station_name} · ${DEMO_PRESET_1.directive.key}`,
          });
        }
      } else if (line.demoCue === 'apply-preset-2') {
        const sub = local < DEMO_PRESET_2_PROMPT_SECS ? 'prompt-preset-2' : 'apply-preset-2';
        if (lastDemoStep.current !== sub) {
          lastDemoStep.current = sub;
          if (sub === 'prompt-preset-2') {
            radio.setModelActivity({
              phase: 'thinking',
              backend: 'OFFLINE DEMO PRESET',
              modelName: 'Qwen3-0.6B v3 (Pair 02)',
              detail: `Prompt: "${DEMO_PRESET_2.input}"`,
            });
          } else {
            wasmAudio.applyDirectiveJson(JSON.stringify(DEMO_PRESET_2.directive));
            radio.setLayout('Spectrum');
            radio.setModelActivity({
              phase: 'ready',
              backend: 'OFFLINE DEMO PRESET',
              modelName: 'Qwen3-0.6B v3 (Pair 02)',
              detail: `Active: ${DEMO_PRESET_2.directive.station_name} · ${DEMO_PRESET_2.directive.key}`,
            });
          }
        }
      } else if (lastDemoStep.current !== '') {
        lastDemoStep.current = '';
      }

      raf = requestAnimationFrame(tick);
    };

    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [active, started]);

  return null;
}
