import React, { useRef, useState } from 'react';
import { HUD_PRESETS, INITIAL_TOPO_STATE, type TopoState } from './types';

interface HardwareControllerProps {
  state: TopoState;
  onChange: (patch: Partial<TopoState>) => void;
  onCyclePreset: () => void;
}

interface RotaryKnobProps {
  label: string;
  value: number;
  defaultValue: number;
  onChange: (val: number) => void;
}

const RotaryKnob: React.FC<RotaryKnobProps> = ({
  label,
  value,
  defaultValue,
  onChange,
}) => {
  const dragRef = useRef<{ startY: number; startVal: number } | null>(null);
  const [active, setActive] = useState(false);

  const angleDeg = -135 + value * 270;

  const handlePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    e.preventDefault();
    e.currentTarget.setPointerCapture(e.pointerId);
    dragRef.current = { startY: e.clientY, startVal: value };
    setActive(true);
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!dragRef.current) return;
    const dy = dragRef.current.startY - e.clientY;
    const next = Math.max(0, Math.min(1, dragRef.current.startVal + dy / 130));
    onChange(next);
  };

  const handlePointerUp = () => {
    dragRef.current = null;
    setActive(false);
  };

  const handleWheel = (e: React.WheelEvent<HTMLDivElement>) => {
    e.preventDefault();
    const delta = -Math.sign(e.deltaY) * 0.035;
    onChange(Math.max(0, Math.min(1, value + delta)));
  };

  return (
    <div className="hw-knob-col">
      <div
        className="hw-led hw-led-blue"
        style={{
          opacity: 0.45 + value * 0.55,
          boxShadow: `0 0 ${6 + value * 8}px rgba(130, 185, 255, ${0.55 + value * 0.45})`,
        }}
      />
      <div
        className={`hw-knob ${active ? 'is-active' : ''}`}
        role="slider"
        tabIndex={0}
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(value * 100)}
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        onPointerCancel={handlePointerUp}
        onWheel={handleWheel}
        onDoubleClick={() => onChange(defaultValue)}
        title={`${label}: ${Math.round(value * 100)}% (drag up/down or double-click to reset)`}
      >
        <div
          className="hw-knob-cap"
          style={{ transform: `rotate(${angleDeg}deg)` }}
        >
          <span className="hw-knob-tick" />
        </div>
      </div>
      <span className="hw-label hw-label-knob">{label}</span>
    </div>
  );
};

interface VerticalFaderProps {
  label: string;
  value: number;
  defaultValue: number;
  ledColor: 'white' | 'purple' | 'cyan' | 'green';
  onChange: (val: number) => void;
}

const VerticalFader: React.FC<VerticalFaderProps> = ({
  label,
  value,
  defaultValue,
  ledColor,
  onChange,
}) => {
  const trackRef = useRef<HTMLDivElement>(null);
  const draggingRef = useRef(false);
  const [active, setActive] = useState(false);

  const updateFromClientY = (clientY: number) => {
    const track = trackRef.current;
    if (!track) return;
    const rect = track.getBoundingClientRect();
    const pad = 10;
    const usable = Math.max(1, rect.height - pad * 2);
    const rel = 1 - (clientY - (rect.top + pad)) / usable;
    onChange(Math.max(0, Math.min(1, rel)));
  };

  const handlePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    e.preventDefault();
    e.currentTarget.setPointerCapture(e.pointerId);
    draggingRef.current = true;
    setActive(true);
    updateFromClientY(e.clientY);
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!draggingRef.current) return;
    updateFromClientY(e.clientY);
  };

  const handlePointerUp = () => {
    draggingRef.current = false;
    setActive(false);
  };

  const handleWheel = (e: React.WheelEvent<HTMLDivElement>) => {
    e.preventDefault();
    const delta = -Math.sign(e.deltaY) * 0.04;
    onChange(Math.max(0, Math.min(1, value + delta)));
  };

  return (
    <div className="hw-fader-col">
      <div
        className={`hw-led hw-led-${ledColor}`}
        style={{ opacity: 0.4 + value * 0.6 }}
      />
      <div className="hw-fader-body">
        <div
          ref={trackRef}
          className={`hw-fader-track ${active ? 'is-active' : ''}`}
          role="slider"
          tabIndex={0}
          aria-label={label}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={Math.round(value * 100)}
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={handlePointerUp}
          onPointerCancel={handlePointerUp}
          onWheel={handleWheel}
          onDoubleClick={() => onChange(defaultValue)}
          title={`${label}: ${Math.round(value * 100)}% (drag or double-click to reset)`}
        >
          <div className="hw-fader-slot" />
          <div
            className="hw-fader-handle"
            style={{ bottom: `calc(${value * 100}% - 10px)` }}
          >
            <span className="hw-fader-line" />
          </div>
        </div>
        <span className="hw-label hw-label-vertical">{label}</span>
      </div>
    </div>
  );
};

export const HardwareController: React.FC<HardwareControllerProps> = ({
  state,
  onChange,
  onCyclePreset,
}) => {
  const [presetFlash, setPresetFlash] = useState(false);
  const activePreset = HUD_PRESETS[state.presetIndex % HUD_PRESETS.length];

  const handlePresetClick = () => {
    onCyclePreset();
    setPresetFlash(true);
    window.setTimeout(() => setPresetFlash(false), 220);
  };

  return (
    <div className="cutting-mat-deck">
      <div className="hw-enclosure">
        {/* 4 corner hex socket screws */}
        <span className="hw-screw hw-screw-tl" aria-hidden="true" />
        <span className="hw-screw hw-screw-tr" aria-hidden="true" />
        <span className="hw-screw hw-screw-bl" aria-hidden="true" />
        <span className="hw-screw hw-screw-br" aria-hidden="true" />

        {/* Row 1: 4 Rotary Knobs */}
        <div className="hw-row hw-knobs-row">
          <RotaryKnob
            label="SUN"
            value={state.sun}
            defaultValue={INITIAL_TOPO_STATE.sun}
            onChange={(sun) => onChange({ sun })}
          />
          <RotaryKnob
            label="LAYER"
            value={state.layer}
            defaultValue={INITIAL_TOPO_STATE.layer}
            onChange={(layer) => onChange({ layer })}
          />
          <RotaryKnob
            label="TILT"
            value={state.tilt}
            defaultValue={INITIAL_TOPO_STATE.tilt}
            onChange={(tilt) => onChange({ tilt })}
          />
          <RotaryKnob
            label="SPIN"
            value={state.spin}
            defaultValue={INITIAL_TOPO_STATE.spin}
            onChange={(spin) => onChange({ spin })}
          />
        </div>

        {/* Row 2: 4 Vertical Faders */}
        <div className="hw-row hw-faders-row">
          <VerticalFader
            label="GEO RES"
            value={state.geoRes}
            defaultValue={INITIAL_TOPO_STATE.geoRes}
            ledColor="white"
            onChange={(geoRes) => onChange({ geoRes })}
          />
          <VerticalFader
            label="SCAN"
            value={state.scan}
            defaultValue={INITIAL_TOPO_STATE.scan}
            ledColor="purple"
            onChange={(scan) => onChange({ scan })}
          />
          <VerticalFader
            label="ALTITUDE"
            value={state.altitude}
            defaultValue={INITIAL_TOPO_STATE.altitude}
            ledColor={state.orthoMode === 'ortho2' ? 'purple' : 'cyan'}
            onChange={(altitude) => onChange({ altitude })}
          />
          <VerticalFader
            label="H2O"
            value={state.h2o}
            defaultValue={INITIAL_TOPO_STATE.h2o}
            ledColor="green"
            onChange={(h2o) => onChange({ h2o })}
          />
        </div>

        {/* Row 3: 4 Backlit Mechanical Push-Buttons */}
        <div className="hw-row hw-buttons-row">
          <div className="hw-btn-col">
            <span className="hw-label hw-label-btn">BOOTUP</span>
            <button
              type="button"
              className={`hw-keycap hw-key-green ${state.bootup ? 'is-on' : ''}`}
              onClick={() => onChange({ bootup: !state.bootup })}
              aria-pressed={state.bootup}
              title="Toggle Holographic HUD Layers (B)"
            >
              <span className="hw-key-led" />
            </button>
          </div>

          <div className="hw-btn-col">
            <span className="hw-label hw-label-btn">ORTHO 1</span>
            <button
              type="button"
              className={`hw-keycap hw-key-cyan ${
                state.orthoMode === 'ortho1' ? 'is-on' : ''
              }`}
              onClick={() =>
                onChange({
                  orthoMode: state.orthoMode === 'ortho1' ? 'persp' : 'ortho1',
                })
              }
              aria-pressed={state.orthoMode === 'ortho1'}
              title="Orthographic 3D Isometric Projection (1)"
            >
              <span className="hw-key-led" />
            </button>
          </div>

          <div className="hw-btn-col">
            <span className="hw-label hw-label-btn">ORTHO 2</span>
            <button
              type="button"
              className={`hw-keycap hw-key-green ${
                state.orthoMode === 'ortho2' ? 'is-on' : ''
              }`}
              onClick={() =>
                onChange({
                  orthoMode: state.orthoMode === 'ortho2' ? 'persp' : 'ortho2',
                })
              }
              aria-pressed={state.orthoMode === 'ortho2'}
              title="Top-Down Orthographic Tactical Map (2)"
            >
              <span className="hw-key-led" />
            </button>
          </div>

          <div className="hw-btn-col">
            <span className="hw-label hw-label-btn">PRESET</span>
            <button
              type="button"
              className={`hw-keycap hw-key-red is-on ${
                presetFlash ? 'is-flashing' : ''
              }`}
              onClick={handlePresetClick}
              title={`Cycle Terrain & HUD Preset — Current: ${activePreset.name} (P)`}
            >
              <span className="hw-key-led" />
            </button>
          </div>
        </div>
      </div>

      {/* Subtle cutting-mat telemetry footer */}
      <div className="hw-mat-caption">
        <span className="hw-preset-badge" style={{ color: activePreset.callout }}>
          ● {activePreset.name}
        </span>
        <span className="hw-hint">
          B: Bootup · 1/2: Ortho · P: Preset · Space: Auto-Spin
        </span>
      </div>
    </div>
  );
};
