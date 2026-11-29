import { Effect } from 'postprocessing';
import * as THREE from 'three';

/**
 * Blender's view transform (AgX, look "None") as a 3D LUT.
 *
 * The LUT is generated in Blender itself: a lattice of scene-linear values,
 * spaced evenly in stops around middle grey, is pushed through Blender's own
 * colour management and read back. Applying it here reproduces the exact
 * tone curve and highlight desaturation of the Cycles renders, which
 * three.js's built-in AgX only approximates.
 */
export interface LutMeta {
  size: number;
  evMin: number;
  evMax: number;
  middleGrey: number;
}

const fragmentShader = /* glsl */ `
  precision highp sampler3D;
  uniform sampler3D lut;
  uniform float lutSize;
  uniform float evMin;
  uniform float evMax;
  uniform float middleGrey;

  vec3 srgbToLinear(vec3 c) {
    return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c));
  }

  void mainImage(const in vec4 inputColor, const in vec2 uv, out vec4 outputColor) {
    vec3 x = max(inputColor.rgb, vec3(1e-10));
    vec3 t = clamp((log2(x / middleGrey) - evMin) / (evMax - evMin), 0.0, 1.0);
    vec3 coord = t * ((lutSize - 1.0) / lutSize) + 0.5 / lutSize;
    vec3 display = texture(lut, coord).rgb;
    // The LUT holds display (sRGB-encoded) values; the composer encodes to
    // sRGB again on output, so hand it linear values.
    outputColor = vec4(srgbToLinear(display), inputColor.a);
  }
`;

export class ViewTransformEffect extends Effect {
  constructor(texture: THREE.Data3DTexture, meta: LutMeta) {
    super('ViewTransformEffect', fragmentShader, {
      uniforms: new Map<string, THREE.Uniform>([
        ['lut', new THREE.Uniform(texture)],
        ['lutSize', new THREE.Uniform(meta.size)],
        ['evMin', new THREE.Uniform(meta.evMin)],
        ['evMax', new THREE.Uniform(meta.evMax)],
        ['middleGrey', new THREE.Uniform(meta.middleGrey)],
      ]),
    });
  }
}

/** Loads the bundled float16 RGB LUT written by the Blender export script. */
export async function loadViewTransform() {
  const [buf, meta] = await Promise.all([
    fetch(`${import.meta.env.BASE_URL}scene/view_transform_lut.bin`).then((r) => r.arrayBuffer()),
    fetch(`${import.meta.env.BASE_URL}scene/view_transform_lut.json`).then((r) => r.json() as Promise<LutMeta>),
  ]);
  const rgb = new Uint16Array(buf);
  const n = meta.size;
  const rgba = new Uint16Array(n * n * n * 4);
  const ONE_HALF = 0x3c00; // 1.0 as float16
  for (let i = 0, j = 0; i < n * n * n; i++) {
    rgba[j++] = rgb[i * 3];
    rgba[j++] = rgb[i * 3 + 1];
    rgba[j++] = rgb[i * 3 + 2];
    rgba[j++] = ONE_HALF;
  }
  const tex = new THREE.Data3DTexture(rgba, n, n, n);
  tex.format = THREE.RGBAFormat;
  tex.type = THREE.HalfFloatType;
  tex.minFilter = THREE.LinearFilter;
  tex.magFilter = THREE.LinearFilter;
  tex.wrapS = tex.wrapT = tex.wrapR = THREE.ClampToEdgeWrapping;
  tex.unpackAlignment = 1;
  tex.needsUpdate = true;
  return new ViewTransformEffect(tex, meta);
}
