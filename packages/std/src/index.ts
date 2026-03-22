export * from './particles';
export * from './artifacts';

import { allParticles } from './particles';

/** Engine interface required by {@link registerAll}. */
export interface ParticleEngine {
  registerParticle(
    name: string,
    color: string,
    weight: number,
    roughness: number,
    reflectivity: number,
    transparency: number,
    hardness: number,
  ): void;
}

/**
 * Register all standard particles with the engine.
 * Call this once at startup: `registerAll(engine)`
 *
 * @param engine - Any object exposing `registerParticle`.
 */
export function registerAll(engine: ParticleEngine): void {
  for (const p of allParticles) {
    engine.registerParticle(p.name, p.color, p.weight, p.roughness, p.reflectivity, p.transparency, p.hardness);
  }
}

/** Total count of standard particles bundled in this library. */
export const STANDARD_PARTICLE_COUNT = allParticles.length;
