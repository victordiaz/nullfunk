import { useEffect, useState } from 'react';
import { lineAt, SPEAKERS, tour, useTourStarted } from '../tour';

/**
 * Minimal cinema subtitle bar synced to the Chatterbox voiceover.
 */
export function Narration() {
  const started = useTourStarted();
  const [index, setIndex] = useState(-1);
  const [progress, setProgress] = useState(0);

  useEffect(() => {
    let raf = 0;
    const tick = () => {
      const { index: i, line, local } = lineAt(tour.now);
      setIndex((prev) => (prev === i ? prev : i));
      setProgress(local / line.secs);
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, []);

  if (!started || index < 0) return null;
  const { line } = lineAt(tour.now);
  if (!line.text || line.speaker === 'none') return null;

  return (
    <div className="narration" aria-live="polite">
      <div className="narration-line" key={index}>
        <span className={`narration-speaker speaker-${line.speaker}`}>{SPEAKERS[line.speaker]}</span>
        <p>{line.text}</p>
        <div className="narration-progress" style={{ transform: `scaleX(${progress})` }} />
      </div>
    </div>
  );
}
