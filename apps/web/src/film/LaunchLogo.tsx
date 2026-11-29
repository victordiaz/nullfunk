import type { CSSProperties } from 'react';
import { LOGO_STROKES, LOGO_VIEWBOX } from './logoStrokes';

/**
 * The NULLFUNK V0 stroke logo, "plot & hold": the strokes draw in once, letter by
 * letter like a pen plotter, and stay; NF-01 then eases to the accent colour.
 * Re-mount (change `key`) to replay.
 */
export function LaunchLogo({ className = '', delayMs = 200 }: { className?: string; delayMs?: number }) {
  return (
    <svg className={`launch-logo ${className}`} viewBox={LOGO_VIEWBOX} role="img" aria-label="NULLFUNK NF-01">
      {LOGO_STROKES.map((s, i) => (
        <path
          key={i}
          d={s.d}
          className={s.row === 2 ? 'nf' : undefined}
          style={{ '--len': s.len, '--i': i, '--start': `${delayMs}ms` } as CSSProperties}
        />
      ))}
    </svg>
  );
}
