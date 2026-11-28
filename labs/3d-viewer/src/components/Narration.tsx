import { useEffect, useState } from 'react';
import { lineAt, SPEAKERS, tour } from '../tour';

/**
 * Subtitle overlay for the narrated tour: speaker + line, in sync with the tour clock
 * (advanced in the canvas by CameraRig; polled here once per animation frame).
 */
export function Narration() {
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

  if (index < 0) return null;
  const { line } = lineAt(tour.now);
  return (
    <div className="narration" aria-live="polite">
      {/* keyed on the line, so each one fades in */}
      <div className="narration-line" key={index}>
        <span className={`narration-speaker speaker-${line.speaker}`}>{SPEAKERS[line.speaker]}</span>
        <p>{line.text}</p>
        <div className="narration-progress" style={{ transform: `scaleX(${progress})` }} />
      </div>
    </div>
  );
}
