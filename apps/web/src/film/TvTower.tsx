/**
 * Hairline drawing of the top of the Berlin TV tower (Fernsehturm): antenna with a
 * blinking aircraft light (the accent), the sphere with its window band, and the shaft
 * fading out downward into the kicker text.
 */
export function TvTower({ className = '' }: { className?: string }) {
  return (
    <svg className={`tv-tower ${className}`} viewBox="0 0 120 210" aria-hidden="true">
      <defs>
        <linearGradient id="tv-fade" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0.55" stopColor="#fff" stopOpacity="1" />
          <stop offset="1" stopColor="#fff" stopOpacity="0" />
        </linearGradient>
        <mask id="tv-mask">
          <rect width="120" height="210" fill="url(#tv-fade)" />
        </mask>
      </defs>
      <g mask="url(#tv-mask)" className="tv-ink">
        {/* antenna: thin needle on a stepped mast */}
        <line x1="60" y1="6" x2="60" y2="46" />
        <path d="M58.6 46 H61.4 V62 H58.6 Z" />
        <path d="M57.4 62 H62.6 V74 H57.4 Z" />
        <line x1="56" y1="74" x2="64" y2="74" />
        {/* sphere */}
        <circle cx="60" cy="104" r="28" />
        {/* window band + latitude lines */}
        <path d="M33.2 98 Q60 104.5 86.8 98" />
        <path d="M32.6 104 Q60 110.5 87.4 104" />
        <path d="M37 88 Q60 92.5 83 88" className="faint" />
        <path d="M37 120 Q60 124.5 83 120" className="faint" />
        {/* meridians */}
        <path d="M60 76 Q46 104 60 132" className="faint" />
        <path d="M60 76 Q74 104 60 132" className="faint" />
        {/* neck + shaft */}
        <path d="M55 131 L54 140 M65 131 L66 140" />
        <line x1="52" y1="140" x2="68" y2="140" />
        <path d="M54 140 L49 210 M66 140 L71 210" />
        <path d="M57.5 140 L55.5 210 M62.5 140 L64.5 210" className="faint" />
      </g>
      <circle className="tv-light" cx="60" cy="5" r="2.2" />
    </svg>
  );
}
