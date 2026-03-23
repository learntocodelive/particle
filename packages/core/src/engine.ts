// NOTE: In production, this imports the napi binary.
// For now, we provide a type-safe wrapper that will bind to the native module.
// The actual import will be: import { ParticleEngine } from '../particle-napi/index.js'
// For development without the native binary compiled, we provide a mock fallback.

// eslint-disable-next-line @typescript-eslint/no-explicit-any
let engineInstance: any = null;

// eslint-disable-next-line @typescript-eslint/no-explicit-any
export function getEngine(): any {
  if (!engineInstance) {
    try {
      // Try to load the native napi module
      // eslint-disable-next-line @typescript-eslint/no-require-imports
      const nativePath = require('path').resolve(__dirname, '../../../crates/particle-napi');
      // eslint-disable-next-line @typescript-eslint/no-require-imports
      const native = require(nativePath);
      engineInstance = new native.ParticleEngine();
    } catch {
      // Fallback: in-memory mock for type-checking and development
      engineInstance = createMockEngine();
    }
  }
  return engineInstance;
}

export function resetEngine(): void {
  engineInstance = null;
}

function createMockEngine() {
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const particles = new Map<string, any>();
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const shapes = new Map<number, any>();
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const artifacts = new Map<string, any>();
  let nextId = 1;

  return {
    registerParticle(
      name: string,
      colorHex: string,
      weight: number,
      roughness: number,
      reflectivity: number,
      transparency: number,
      hardness: number,
    ) {
      particles.set(name, { name, colorHex, weight, roughness, reflectivity, transparency, hardness });
    },
    listParticles() { return Array.from(particles.keys()); },
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    createShape(particleName: string, formType: string, params: any, segments?: number) {
      if (!particles.has(particleName)) throw new Error(`Unknown particle: ${particleName}`);
      const id = nextId++;
      shapes.set(id, { id, particleName, formType, params, segments });
      return id;
    },
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    compose(name: string, placements: any[]) {
      artifacts.set(name, { name, placements });
      return name;
    },
    inspect(name: string) {
      if (!artifacts.has(name)) throw new Error(`Artifact '${name}' not found`);
      return { name, dimensions: { x: 0, y: 0, z: 0 }, weight: 0, child_count: 0, triangle_count: 0, particle_breakdown: {} };
    },
    validate(name: string) {
      if (!artifacts.has(name)) throw new Error(`Artifact '${name}' not found`);
      return { valid: true, errors: [], warnings: [] };
    },
    preview(_name: string, _angle?: string, _width?: number, _height?: number) {
      return Buffer.from([0x89, 0x50, 0x4e, 0x47]); // PNG header stub
    },
    listArtifacts() { return Array.from(artifacts.keys()); },
    paintShape(id: number, color?: string, roughness?: number, reflectivity?: number, transparency?: number) {
      if (!shapes.has(id)) throw new Error(`Shape ${id} not found`);
      const s = shapes.get(id);
      shapes.set(id, { ...s, color, roughness, reflectivity, transparency });
    },
    carve(_targetId: number, _toolId: number) { return nextId++; },
    fuse(_aId: number, _bId: number) { return nextId++; },
    overlap(_aId: number, _bId: number) { return nextId++; },
  };
}
