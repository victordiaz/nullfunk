import React, { useCallback, useEffect, useState } from 'react';
import {
  HUD_PRESETS,
  INITIAL_TOPO_STATE,
  type TopoState,
} from './types';
import { TopoScene } from './TopoScene';
import { HardwareController } from './HardwareController';
import './topo.css';

interface TopoAppProps {
  onBackToStudio?: () => void;
}

export const TopoApp: React.FC<TopoAppProps> = ({ onBackToStudio }) => {
  const [state, setState] = useState<TopoState>(INITIAL_TOPO_STATE);
  const [zoom, setZoom] = useState(1);
  const [autoSpin, setAutoSpin] = useState(false);
  const [layout, setLayout] = useState<'vertical' | 'split'>(() =>
    typeof window !== 'undefined' && window.innerWidth >= 960
      ? 'split'
      : 'vertical'
  );

  const patchState = useCallback((patch: Partial<TopoState>) => {
    setState((prev) => ({ ...prev, ...patch }));
  }, []);

  const cyclePreset = useCallback(() => {
    setState((prev) => ({
      ...prev,
      presetIndex: (prev.presetIndex + 1) % HUD_PRESETS.length,
    }));
  }, []);

  const handleDragOrbit = useCallback((deltaSpin: number, deltaTilt: number) => {
    setState((prev) => {
      if (prev.orthoMode === 'ortho2') return prev;
      const nextSpin = ((prev.spin + deltaSpin) % 1 + 1) % 1;
      const nextTilt = Math.max(0, Math.min(1, prev.tilt + deltaTilt));
      return { ...prev, spin: nextSpin, tilt: nextTilt };
    });
  }, []);

  // Optional gentle auto-spin when toggled with Space
  useEffect(() => {
    if (!autoSpin) return;
    let raf = 0;
    let last = performance.now();
    const tick = (now: number) => {
      raf = requestAnimationFrame(tick);
      const dt = (now - last) * 0.001;
      last = now;
      setState((prev) => {
        if (prev.orthoMode === 'ortho2') return prev;
        return { ...prev, spin: (prev.spin + dt * 0.055) % 1 };
      });
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [autoSpin]);

  // Keyboard shortcuts for quick tactile control
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (
        e.target instanceof HTMLInputElement ||
        e.target instanceof HTMLTextAreaElement
      ) {
        return;
      }
      const key = e.key.toLowerCase();
      if (key === 'b') {
        setState((prev) => ({ ...prev, bootup: !prev.bootup }));
      } else if (key === '1') {
        setState((prev) => ({
          ...prev,
          orthoMode: prev.orthoMode === 'ortho1' ? 'persp' : 'ortho1',
        }));
      } else if (key === '2') {
        setState((prev) => ({
          ...prev,
          orthoMode: prev.orthoMode === 'ortho2' ? 'persp' : 'ortho2',
        }));
      } else if (key === 'p') {
        cyclePreset();
      } else if (key === ' ') {
        e.preventDefault();
        setAutoSpin((v) => !v);
      } else if (key === '+' || key === '=') {
        setZoom((z) => Math.min(2.4, z * 1.15));
      } else if (key === '-' || key === '_') {
        setZoom((z) => Math.max(0.45, z / 1.15));
      } else if (key === '0') {
        setZoom(1);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [cyclePreset]);

  return (
    <div className={`topo-root topo-layout-${layout}`}>
      {/* Minimal unobtrusive top-left / top-right floating chrome */}
      <div className="topo-chrome">
        <div className="topo-chrome-left">
          {onBackToStudio && (
            <button
              type="button"
              className="topo-pill-btn"
              onClick={onBackToStudio}
            >
              ← Studio
            </button>
          )}
          <span className="topo-brand-tag">TOPO // HOLO-DECK</span>
        </div>

        <div className="topo-chrome-right">
          <div className="topo-zoom-group" aria-label="Zoom controls">
            <button
              type="button"
              className="topo-pill-btn topo-zoom-btn"
              onClick={() => setZoom((z) => Math.max(0.45, z / 1.18))}
              title="Zoom Out (-)"
            >
              −
            </button>
            <button
              type="button"
              className="topo-pill-btn topo-zoom-readout"
              onClick={() => setZoom(1)}
              title="Reset Zoom (0)"
            >
              {Math.round(zoom * 100)}%
            </button>
            <button
              type="button"
              className="topo-pill-btn topo-zoom-btn"
              onClick={() => setZoom((z) => Math.min(2.4, z * 1.18))}
              title="Zoom In (+)"
            >
              +
            </button>
          </div>
          <button
            type="button"
            className={`topo-pill-btn ${autoSpin ? 'is-active' : ''}`}
            onClick={() => setAutoSpin((v) => !v)}
          >
            {autoSpin ? '● Auto-Spin' : '○ Auto-Spin'}
          </button>
          <button
            type="button"
            className="topo-pill-btn"
            onClick={() =>
              setLayout((l) => (l === 'vertical' ? 'split' : 'vertical'))
            }
          >
            {layout === 'vertical' ? 'Split View' : 'Stack View'}
          </button>
        </div>
      </div>

      {/* Top / Left: Pure Black 3D Holographic Terrain Stage */}
      <div className="topo-stage">
        <TopoScene
          state={state}
          zoom={zoom}
          onDragOrbit={handleDragOrbit}
          onZoomChange={setZoom}
        />
      </div>

      {/* Bottom / Right: Matte-Black Hardware Controller on Cutting Mat */}
      <div className="topo-deck-wrap">
        <HardwareController
          state={state}
          onChange={patchState}
          onCyclePreset={cyclePreset}
        />
      </div>
    </div>
  );
};
