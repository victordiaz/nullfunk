import type { Shot } from './sceneData';

/**
 * Camera presets defined in the viewer (not exported from Blender), e.g. for
 * features that only exist here. Coordinates are three.js space (Y up).
 */
export const extraShots: Shot[] = [
  {
    id: 'presenter',
    label: 'Presenter',
    position: [0.42, 0.93, 0.33],
    target: [0.02, 0.81, -0.07],
    focus: [0.088, 0.83, -0.156],
    lens: 50,
    fstop: 4,
  },
];
