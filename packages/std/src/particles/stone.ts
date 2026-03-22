import type { ParticleDefinition } from './types';

export const granite: ParticleDefinition = {
  name: 'stone-granite', color: '#808080', weight: 2750, roughness: 0.6,
  reflectivity: 0.15, transparency: 0, hardness: 0.85,
};

export const marble: ParticleDefinition = {
  name: 'stone-marble', color: '#F0EAD6', weight: 2700, roughness: 0.3,
  reflectivity: 0.4, transparency: 0, hardness: 0.75,
};

export const limestone: ParticleDefinition = {
  name: 'stone-limestone', color: '#D3C6AA', weight: 2300, roughness: 0.7,
  reflectivity: 0.1, transparency: 0, hardness: 0.55,
};

export const stone = [granite, marble, limestone];
