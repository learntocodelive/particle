import type { ParticleDefinition } from './types';

export const clear: ParticleDefinition = {
  name: 'glass-clear', color: '#E8F4F8', weight: 2500, roughness: 0.05,
  reflectivity: 0.5, transparency: 0.9, hardness: 0.65,
};

export const frosted: ParticleDefinition = {
  name: 'glass-frosted', color: '#E0E8E8', weight: 2500, roughness: 0.4,
  reflectivity: 0.3, transparency: 0.6, hardness: 0.65,
};

export const tinted: ParticleDefinition = {
  name: 'glass-tinted', color: '#4A6670', weight: 2500, roughness: 0.08,
  reflectivity: 0.45, transparency: 0.7, hardness: 0.65,
};

export const glass = [clear, frosted, tinted];
