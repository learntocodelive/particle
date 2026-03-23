import * as fs from 'fs';
import * as path from 'path';
import * as esbuild from 'esbuild';

/**
 * Load and execute a TypeScript recipe file, returning its default export.
 *
 * The recipe is transpiled to JS via esbuild, then evaluated in a function
 * scope. Imports of `@particle/core` are intercepted and resolved to the
 * real native engine (or a mock when the native binary is not available).
 */
export async function loadRecipe(filePath: string): Promise<any> {
  const absPath = path.resolve(filePath);
  if (!fs.existsSync(absPath)) {
    throw new Error(`Recipe file not found: ${absPath}`);
  }

  const source = fs.readFileSync(absPath, 'utf-8');

  // Transpile TypeScript to CommonJS JS via esbuild.
  const result = await esbuild.transform(source, {
    loader: 'ts',
    format: 'cjs',
    target: 'es2020',
  });

  const code = result.code;

  // Execute in a function scope that injects require/module/exports.
  // eslint-disable-next-line @typescript-eslint/no-implied-eval
  const fn = new Function('require', 'exports', 'module', '__filename', '__dirname', code);
  const moduleObj: { exports: any } = { exports: {} };

  // Custom require that intercepts @particle/core.
  const customRequire = (id: string): any => {
    if (id === '@particle/core') {
      return getParticleApi();
    }
    // eslint-disable-next-line @typescript-eslint/no-require-imports
    return require(id);
  };

  fn(customRequire, moduleObj.exports, moduleObj, absPath, path.dirname(absPath));

  return moduleObj.exports.default ?? moduleObj.exports;
}

/**
 * Build and return the @particle/core API surface, backed by the real native
 * engine when available, or a lightweight in-memory mock otherwise.
 */
export function getParticleApi(): ParticleApi {
  let engine: NativeEngine;

  try {
    const nativePath = path.resolve(__dirname, '../../../crates/particle-napi');
    // eslint-disable-next-line @typescript-eslint/no-require-imports
    const native = require(nativePath) as { ParticleEngine: new () => NativeEngine };
    engine = new native.ParticleEngine();
  } catch {
    engine = createMockEngine();
  }

  return {
    defineParticle(def: ParticleDef): void {
      engine.registerParticle(
        def.name,
        def.color,
        def.weight,
        def.roughness,
        def.reflectivity,
        def.transparency,
        def.hardness,
      );
    },

    listParticles(): string[] {
      return engine.listParticles();
    },

    shape(particleName: string, options: ShapeOptions): ShapeRef {
      const { form, segments, ...params } = options;
      const id = engine.createShape(particleName, form, params, segments);
      return { id, particleName, form };
    },

    paint(shapeRef: ShapeRef, options: PaintOptions): ShapeRef {
      engine.paintShape(
        shapeRef.id,
        options.color,
        options.roughness,
        options.reflectivity,
        options.transparency,
      );
      return shapeRef;
    },

    place(shapeRef: ShapeRef, options?: PlaceOptions): Placement {
      return {
        shape_id: shapeRef.id,
        position: options?.position,
        rotation: options?.rotation,
      };
    },

    compose(name: string, children: Placement[]): ArtifactRef {
      engine.compose(name, children);
      return { name };
    },

    defineArtifact(def: ArtifactDef): (params?: Record<string, unknown>) => ArtifactRef {
      return (params?: Record<string, unknown>): ArtifactRef => {
        const resolvedParams: Record<string, unknown> = {};
        if (def.params) {
          for (const [key, spec] of Object.entries(def.params) as [string, ParamSpec][]) {
            resolvedParams[key] = params?.[key] ?? spec.default;
          }
        }
        return def.build(resolvedParams);
      };
    },

    inspect(artifact: ArtifactRef): ArtifactInfo {
      return engine.inspect(artifact.name);
    },

    validate(artifact: ArtifactRef): ValidationResult {
      return engine.validate(artifact.name);
    },

    preview(artifact: ArtifactRef, options?: PreviewOptions): PreviewResult {
      const png = engine.preview(
        artifact.name,
        options?.angle ?? 'perspective',
        options?.width ?? 512,
        options?.height ?? 512,
      );
      return { png, width: options?.width ?? 512, height: options?.height ?? 512 };
    },

    _engine: engine,
  };
}

// ---------------------------------------------------------------------------
// Internal types
// ---------------------------------------------------------------------------

interface NativeEngine {
  registerParticle(
    name: string,
    color: string,
    weight: number,
    roughness: number,
    reflectivity: number,
    transparency: number,
    hardness: number,
  ): void;
  listParticles(): string[];
  createShape(
    particleName: string,
    form: string,
    params: Record<string, unknown>,
    segments?: number,
  ): number;
  paintShape(
    id: number,
    color: string,
    roughness: number,
    reflectivity: number,
    transparency: number,
  ): void;
  compose(name: string, placements: Placement[]): string;
  inspect(name: string): ArtifactInfo;
  validate(name: string): ValidationResult;
  preview(name: string, angle: string, width: number, height: number): Buffer;
  listArtifacts(): string[];
  carve(a: number, b: number): number;
  fuse(a: number, b: number): number;
  overlap(a: number, b: number): number;
}

interface ParticleDef {
  name: string;
  color: string;
  weight: number;
  roughness: number;
  reflectivity: number;
  transparency: number;
  hardness: number;
}

interface ShapeOptions {
  form: string;
  segments?: number;
  [key: string]: unknown;
}

interface ShapeRef {
  id: number;
  particleName: string;
  form: string;
}

interface PaintOptions {
  color: string;
  roughness: number;
  reflectivity: number;
  transparency: number;
}

interface PlaceOptions {
  position?: [number, number, number];
  rotation?: [number, number, number];
}

interface Placement {
  shape_id: number;
  position?: [number, number, number];
  rotation?: [number, number, number];
}

interface ArtifactRef {
  name: string;
}

interface ArtifactInfo {
  dimensions: { x: number; y: number; z: number };
  weight: number;
  triangle_count: number;
  child_count: number;
  particle_breakdown?: Record<string, number>;
}

interface ValidationResult {
  valid: boolean;
  errors: string[];
  warnings: string[];
}

interface PreviewOptions {
  angle?: string;
  width?: number;
  height?: number;
}

interface PreviewResult {
  png: Buffer;
  width: number;
  height: number;
}

interface ParamSpec {
  default: unknown;
}

interface ArtifactDef {
  params?: Record<string, ParamSpec>;
  build: (params: Record<string, unknown>) => ArtifactRef;
}

interface ParticleApi {
  defineParticle(def: ParticleDef): void;
  listParticles(): string[];
  shape(particleName: string, options: ShapeOptions): ShapeRef;
  paint(shapeRef: ShapeRef, options: PaintOptions): ShapeRef;
  place(shapeRef: ShapeRef, options?: PlaceOptions): Placement;
  compose(name: string, children: Placement[]): ArtifactRef;
  defineArtifact(def: ArtifactDef): (params?: Record<string, unknown>) => ArtifactRef;
  inspect(artifact: ArtifactRef): ArtifactInfo;
  validate(artifact: ArtifactRef): ValidationResult;
  preview(artifact: ArtifactRef, options?: PreviewOptions): PreviewResult;
  _engine: NativeEngine;
}

// ---------------------------------------------------------------------------
// Mock engine (used when the native binary is not available)
// ---------------------------------------------------------------------------

function createMockEngine(): NativeEngine {
  const particles = new Map<string, { name: string }>();
  const shapes = new Map<number, { id: number }>();
  const artifacts = new Map<string, { name: string; placements: Placement[] }>();
  let nextId = 1;

  return {
    registerParticle(name: string): void {
      particles.set(name, { name });
    },
    listParticles(): string[] {
      return Array.from(particles.keys());
    },
    createShape(_p: string, _f: string, _params: Record<string, unknown>, _s?: number): number {
      const id = nextId++;
      shapes.set(id, { id });
      return id;
    },
    paintShape(): void {
      // no-op in mock
    },
    compose(name: string, placements: Placement[]): string {
      artifacts.set(name, { name, placements });
      return name;
    },
    inspect(name: string): ArtifactInfo {
      return {
        name,
        dimensions: { x: 0, y: 0, z: 0 },
        weight: 0,
        child_count: 0,
        triangle_count: 0,
        particle_breakdown: {},
      } as ArtifactInfo & { name: string };
    },
    validate(_name: string): ValidationResult {
      return { valid: true, errors: [], warnings: [] };
    },
    preview(_name: string, _angle?: string, _w?: number, _h?: number): Buffer {
      return Buffer.alloc(0);
    },
    listArtifacts(): string[] {
      return Array.from(artifacts.keys());
    },
    carve(_a: number, _b: number): number {
      return nextId++;
    },
    fuse(_a: number, _b: number): number {
      return nextId++;
    },
    overlap(_a: number, _b: number): number {
      return nextId++;
    },
  };
}
