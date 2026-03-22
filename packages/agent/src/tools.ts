// @ts-nocheck — MCP SDK's deep generics cause tsc OOM; runtime is unaffected
import { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { z } from 'zod';

/** Engine state persists across tool calls within a session. */
let engine: Engine | null = null;

interface Particle {
  name: string;
  color: string;
  weight: number;
}

interface Shape {
  id: number;
  particle: string;
  form: string;
}

interface Artifact {
  name: string;
  placements: Placement[];
}

interface Placement {
  shape_id: number;
  position?: [number, number, number];
  rotation?: [number, number, number];
}

interface InspectResult {
  name: string;
  dimensions: { x: number; y: number; z: number };
  weight: number;
  child_count: number;
  triangle_count: number;
  particle_breakdown: Record<string, number>;
}

interface ValidateResult {
  valid: boolean;
  errors: string[];
  warnings: string[];
}

interface Engine {
  registerParticle(name: string, color: string, weight: number, roughness: number, reflectivity: number, transparency: number, hardness: number): void;
  listParticles(): string[];
  createShape(particle: string, form: string, params: Record<string, unknown>, segments?: number): number;
  compose(name: string, placements: Placement[]): string;
  inspect(name: string): InspectResult;
  validate(name: string): ValidateResult;
  preview(name: string, angle?: string, w?: number, h?: number): Buffer | Uint8Array;
  listArtifacts(): string[];
  paintShape(id: number, color?: string, roughness?: number, reflectivity?: number, transparency?: number): void;
  carve(a: number, b: number): number;
  fuse(a: number, b: number): number;
  overlap(a: number, b: number): number;
}

/**
 * Returns the native engine if available, otherwise falls back to a mock
 * implementation suitable for development and testing.
 */
function getEngine(): Engine {
  if (!engine) {
    try {
      // eslint-disable-next-line @typescript-eslint/no-var-requires
      const native = require('../../crates/particle-napi') as { ParticleEngine: new () => Engine };
      engine = new native.ParticleEngine();
    } catch {
      engine = createMockEngine();
    }
  }
  return engine;
}

/** In-memory mock engine used when the native Rust module is unavailable. */
function createMockEngine(): Engine {
  const particles = new Map<string, Particle>();
  const shapes = new Map<number, Shape>();
  const artifacts = new Map<string, Artifact>();
  let nextId = 1;

  return {
    registerParticle(name, color, weight) {
      particles.set(name, { name, color, weight });
    },
    listParticles() {
      return Array.from(particles.keys());
    },
    createShape(particle, form) {
      const id = nextId++;
      shapes.set(id, { id, particle, form });
      return id;
    },
    compose(name, placements) {
      artifacts.set(name, { name, placements });
      return name;
    },
    inspect(name) {
      return {
        name,
        dimensions: { x: 0, y: 0, z: 0 },
        weight: 0,
        child_count: 0,
        triangle_count: 0,
        particle_breakdown: {},
      };
    },
    validate(_name) {
      return { valid: true, errors: [], warnings: [] };
    },
    preview(_name, _angle, _w, _h) {
      // Minimal valid 1x1 PNG
      return Buffer.from(
        'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==',
        'base64'
      );
    },
    listArtifacts() {
      return Array.from(artifacts.keys());
    },
    paintShape(_id, _color, _roughness, _reflectivity, _transparency) {
      // No-op in mock
    },
    carve(_a, _b) {
      return nextId++;
    },
    fuse(_a, _b) {
      return nextId++;
    },
    overlap(_a, _b) {
      return nextId++;
    },
  };
}

/**
 * Register all Particle framework tools on the given MCP server instance.
 *
 * @param server - The McpServer to register tools on.
 */
export function registerTools(server: McpServer): void {
  // ── list_particles ────────────────────────────────────────────────────────
  server.tool(
    'list_particles',
    'List all available particle (material) definitions',
    {},
    async () => {
      const particles = getEngine().listParticles();
      return {
        content: [{ type: 'text', text: JSON.stringify({ particles }, null, 2) }],
      };
    }
  );

  // ── create_shape ──────────────────────────────────────────────────────────
  server.tool(
    'create_shape',
    'Create a geometric shape from a particle material',
    {
      particle: z.string().describe('Material name (e.g., "wood", "metal")'),
      form: z
        .enum(['box', 'cylinder', 'sphere', 'cone', 'torus', 'wedge', 'plane'])
        .describe('Geometric form type'),
      params: z
        .record(z.unknown())
        .describe(
          'Form parameters (e.g., {"size": [1,1,1]} for box, {"radius": 0.5, "height": 1.0} for cylinder)'
        ),
      segments: z
        .number()
        .optional()
        .describe('Smoothness for curved forms (default: 16)'),
    },
    async ({ particle, form, params, segments }) => {
      const id = getEngine().createShape(
        particle,
        form,
        params as Record<string, unknown>,
        segments
      );
      return {
        content: [
          { type: 'text', text: JSON.stringify({ shape_id: id, particle, form }) },
        ],
      };
    }
  );

  // ── paint ─────────────────────────────────────────────────────────────────
  server.tool(
    'paint',
    'Apply material override to a shape',
    {
      shape_id: z.number().describe('Shape ID to paint'),
      color: z.string().optional().describe('Hex color (e.g., "#FF0000")'),
      roughness: z.number().optional().describe('Surface roughness 0-1'),
      reflectivity: z.number().optional().describe('Reflectivity 0-1'),
      transparency: z.number().optional().describe('Transparency 0-1'),
    },
    async ({ shape_id, color, roughness, reflectivity, transparency }) => {
      getEngine().paintShape(shape_id, color, roughness, reflectivity, transparency);
      return {
        content: [{ type: 'text', text: JSON.stringify({ painted: shape_id }) }],
      };
    }
  );

  // ── carve ─────────────────────────────────────────────────────────────────
  server.tool(
    'carve',
    'CSG subtract — remove tool shape volume from target shape',
    {
      target_id: z.number().describe('Shape ID to carve from'),
      tool_id: z.number().describe('Shape ID to subtract'),
    },
    async ({ target_id, tool_id }) => {
      const id = getEngine().carve(target_id, tool_id);
      return {
        content: [{ type: 'text', text: JSON.stringify({ result_shape_id: id }) }],
      };
    }
  );

  // ── fuse ──────────────────────────────────────────────────────────────────
  server.tool(
    'fuse',
    'CSG union — combine two shapes into one',
    {
      shape_a_id: z.number().describe('First shape ID'),
      shape_b_id: z.number().describe('Second shape ID'),
    },
    async ({ shape_a_id, shape_b_id }) => {
      const id = getEngine().fuse(shape_a_id, shape_b_id);
      return {
        content: [{ type: 'text', text: JSON.stringify({ result_shape_id: id }) }],
      };
    }
  );

  // ── place ─────────────────────────────────────────────────────────────────
  server.tool(
    'place',
    'Position a shape in 3D space and return a placement descriptor',
    {
      shape_id: z.number().describe('Shape ID to position'),
      position: z
        .tuple([z.number(), z.number(), z.number()])
        .optional()
        .describe('[x, y, z] in meters'),
      rotation: z
        .tuple([z.number(), z.number(), z.number()])
        .optional()
        .describe('[rx, ry, rz] in degrees'),
    },
    async ({ shape_id, position, rotation }) => {
      const descriptor: Placement = { shape_id, position, rotation };
      return {
        content: [
          { type: 'text', text: JSON.stringify({ placement: descriptor }) },
        ],
      };
    }
  );

  // ── compose ───────────────────────────────────────────────────────────────
  server.tool(
    'compose',
    'Combine placed shapes into a named artifact',
    {
      name: z.string().describe('Artifact name'),
      placements: z
        .array(
          z.object({
            shape_id: z.number().describe('Shape ID'),
            position: z
              .tuple([z.number(), z.number(), z.number()])
              .optional()
              .describe('[x, y, z] in meters'),
            rotation: z
              .tuple([z.number(), z.number(), z.number()])
              .optional()
              .describe('[rx, ry, rz] in degrees'),
          })
        )
        .describe('Array of shape placements'),
    },
    async ({ name, placements }) => {
      getEngine().compose(name, placements);
      return {
        content: [
          {
            type: 'text',
            text: JSON.stringify({ artifact: name, children: placements.length }),
          },
        ],
      };
    }
  );

  // ── inspect ───────────────────────────────────────────────────────────────
  server.tool(
    'inspect',
    'Get artifact metadata — dimensions, weight, materials, triangle count',
    {
      artifact_name: z.string().describe('Name of the artifact to inspect'),
    },
    async ({ artifact_name }) => {
      const info = getEngine().inspect(artifact_name);
      return {
        content: [{ type: 'text', text: JSON.stringify(info, null, 2) }],
      };
    }
  );

  // ── validate ──────────────────────────────────────────────────────────────
  server.tool(
    'validate',
    'Check artifact for physics violations — overlaps, floating objects',
    {
      artifact_name: z.string().describe('Name of the artifact to validate'),
    },
    async ({ artifact_name }) => {
      const result = getEngine().validate(artifact_name);
      return {
        content: [{ type: 'text', text: JSON.stringify(result, null, 2) }],
      };
    }
  );

  // ── preview ───────────────────────────────────────────────────────────────
  server.tool(
    'preview',
    'Render artifact preview as PNG image',
    {
      artifact_name: z.string().describe('Artifact to render'),
      angle: z
        .enum(['front', 'back', 'left', 'right', 'top', 'bottom', 'perspective'])
        .optional()
        .describe('Camera angle (default: perspective)'),
      width: z.number().optional().describe('Image width in pixels (default: 512)'),
      height: z.number().optional().describe('Image height in pixels (default: 512)'),
    },
    async ({ artifact_name, angle, width, height }) => {
      const png = getEngine().preview(artifact_name, angle, width, height);
      const base64 = Buffer.from(png).toString('base64');
      return {
        content: [{ type: 'image', data: base64, mimeType: 'image/png' }],
      };
    }
  );

  // ── preview_all ───────────────────────────────────────────────────────────
  server.tool(
    'preview_all',
    'Render artifact from all 6 standard angles plus perspective',
    {
      artifact_name: z.string().describe('Artifact to render'),
      width: z
        .number()
        .optional()
        .describe('Image width per angle (default: 256)'),
      height: z
        .number()
        .optional()
        .describe('Image height per angle (default: 256)'),
    },
    async ({ artifact_name, width, height }) => {
      const angles = [
        'front',
        'back',
        'left',
        'right',
        'top',
        'bottom',
        'perspective',
      ] as const;

      const results = angles.map((angle) => {
        const png = getEngine().preview(
          artifact_name,
          angle,
          width ?? 256,
          height ?? 256
        );
        return { angle, data: Buffer.from(png).toString('base64') };
      });

      return {
        content: results.map((r) => ({
          type: 'image' as const,
          data: r.data,
          mimeType: 'image/png' as const,
        })),
      };
    }
  );

  // ── list_artifacts ────────────────────────────────────────────────────────
  server.tool(
    'list_artifacts',
    'List all created artifacts',
    {},
    async () => {
      const artifacts = getEngine().listArtifacts();
      return {
        content: [{ type: 'text', text: JSON.stringify({ artifacts }, null, 2) }],
      };
    }
  );
}
