import type { ParticleDefinition } from './types';

export const brick: ParticleDefinition = {
  name: 'brick', color: '#CB4154', weight: 1800, roughness: 0.85,
  reflectivity: 0.05, transparency: 0, hardness: 0.7,
};

export const concrete: ParticleDefinition = {
  name: 'concrete', color: '#969696', weight: 2400, roughness: 0.8,
  reflectivity: 0.08, transparency: 0, hardness: 0.8,
};

export const water: ParticleDefinition = {
  name: 'water', color: '#1E90FF', weight: 1000, roughness: 0.05,
  reflectivity: 0.5, transparency: 0.8, hardness: 0.0,
};

export const composite = [brick, concrete, water];
