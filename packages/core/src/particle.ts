import { getEngine } from './engine';
import type { ParticleDefinition } from './types';

/**
 * Registers a particle material with the engine.
 *
 * @param def - The full particle definition including physical properties.
 */
export function defineParticle(def: ParticleDefinition): void {
  getEngine().registerParticle(
    def.name,
    def.color,
    def.weight,
    def.roughness,
    def.reflectivity,
    def.transparency,
    def.hardness,
  );
}

/**
 * Returns the names of all registered particles.
 */
export function listParticles(): string[] {
  return getEngine().listParticles();
}
