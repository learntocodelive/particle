import type { ParticleDefinition } from './types';

export const oak: ParticleDefinition = {
  name: 'wood-oak', color: '#8B6914', weight: 750, roughness: 0.7,
  reflectivity: 0.08, transparency: 0, hardness: 0.5,
};

export const pine: ParticleDefinition = {
  name: 'wood-pine', color: '#DEB887', weight: 510, roughness: 0.75,
  reflectivity: 0.06, transparency: 0, hardness: 0.35,
};

export const birch: ParticleDefinition = {
  name: 'wood-birch', color: '#F5DEB3', weight: 670, roughness: 0.65,
  reflectivity: 0.1, transparency: 0, hardness: 0.45,
};

export const wood = [oak, pine, birch];
