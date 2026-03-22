import type { ParticleDefinition } from './types';

export const fine: ParticleDefinition = {
  name: 'sand-fine', color: '#F4E4C1', weight: 1600, roughness: 0.9,
  reflectivity: 0.05, transparency: 0, hardness: 0.2,
};

export const coarse: ParticleDefinition = {
  name: 'sand-coarse', color: '#D2B48C', weight: 1700, roughness: 0.95,
  reflectivity: 0.04, transparency: 0, hardness: 0.25,
};

export const wet: ParticleDefinition = {
  name: 'sand-wet', color: '#A0845C', weight: 1900, roughness: 0.6,
  reflectivity: 0.1, transparency: 0, hardness: 0.15,
};

export const sand = [fine, coarse, wet];
