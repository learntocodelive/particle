import type { ParticleDefinition } from './types';

export const cotton: ParticleDefinition = {
  name: 'fabric-cotton', color: '#F5F5DC', weight: 300, roughness: 0.9,
  reflectivity: 0.03, transparency: 0, hardness: 0.1,
};

export const leather: ParticleDefinition = {
  name: 'fabric-leather', color: '#8B4513', weight: 850, roughness: 0.6,
  reflectivity: 0.15, transparency: 0, hardness: 0.3,
};

export const silk: ParticleDefinition = {
  name: 'fabric-silk', color: '#FFFFF0', weight: 200, roughness: 0.2,
  reflectivity: 0.4, transparency: 0.05, hardness: 0.05,
};

export const fabric = [cotton, leather, silk];
