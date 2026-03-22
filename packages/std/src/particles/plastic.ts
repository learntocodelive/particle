import type { ParticleDefinition } from './types';

export const matte: ParticleDefinition = {
  name: 'plastic-matte', color: '#404040', weight: 1200, roughness: 0.8,
  reflectivity: 0.05, transparency: 0, hardness: 0.4,
};

export const glossy: ParticleDefinition = {
  name: 'plastic-glossy', color: '#202020', weight: 1200, roughness: 0.15,
  reflectivity: 0.6, transparency: 0, hardness: 0.45,
};

export const rubber: ParticleDefinition = {
  name: 'plastic-rubber', color: '#1A1A1A', weight: 1100, roughness: 0.95,
  reflectivity: 0.02, transparency: 0, hardness: 0.2,
};

export const plastic = [matte, glossy, rubber];
