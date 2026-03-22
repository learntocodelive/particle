import type { ParticleDefinition } from './types';

export const steel: ParticleDefinition = {
  name: 'metal-steel', color: '#708090', weight: 7800, roughness: 0.3,
  reflectivity: 0.7, transparency: 0, hardness: 0.9,
};

export const aluminum: ParticleDefinition = {
  name: 'metal-aluminum', color: '#C0C0C0', weight: 2700, roughness: 0.25,
  reflectivity: 0.8, transparency: 0, hardness: 0.6,
};

export const copper: ParticleDefinition = {
  name: 'metal-copper', color: '#B87333', weight: 8960, roughness: 0.35,
  reflectivity: 0.65, transparency: 0, hardness: 0.7,
};

export const gold: ParticleDefinition = {
  name: 'metal-gold', color: '#FFD700', weight: 19300, roughness: 0.15,
  reflectivity: 0.95, transparency: 0, hardness: 0.4,
};

export const metal = [steel, aluminum, copper, gold];
