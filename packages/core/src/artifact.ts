import { getEngine } from './engine';
import type { ShapeRef, PlacedShapeRef, ArtifactRef } from './types';

/**
 * Positions a shape in 3D space for inclusion in an artifact composition.
 *
 * @param shapeRef - The shape to place.
 * @param options - Optional position and rotation in 3D space.
 * @returns A placed shape reference suitable for passing to `compose`.
 */
export function place(
  shapeRef: ShapeRef,
  options?: {
    position?: [number, number, number];
    rotation?: [number, number, number];
  },
): PlacedShapeRef {
  return {
    shapeId: shapeRef.id,
    position: options?.position,
    rotation: options?.rotation,
  };
}

/**
 * Assembles a named artifact from a list of placed shapes.
 *
 * @param name - The unique name for this artifact.
 * @param children - Placed shapes that make up the artifact.
 * @returns A reference to the composed artifact.
 */
export function compose(name: string, children: PlacedShapeRef[]): ArtifactRef {
  const placements = children.map(c => ({
    shape_id: c.shapeId,
    position: c.position,
    rotation: c.rotation,
  }));
  getEngine().compose(name, placements);
  return { name };
}

/** Schema for a single parameter accepted by a parameterized artifact. */
export interface ParamSpec {
  type: string;
  default?: unknown;
  unit?: string;
}

/** Full definition for a reusable, parameterized artifact factory. */
export interface ArtifactDefinition {
  name: string;
  category?: string;
  params?: Record<string, ParamSpec>;
  build: (params: Record<string, unknown>) => ArtifactRef;
}

/**
 * Wraps a build function with parameter resolution and default application.
 *
 * @param def - The artifact definition including an optional parameter schema.
 * @returns A factory function that accepts optional overrides and returns an ArtifactRef.
 *
 * @example
 * const makeChair = defineArtifact({
 *   name: 'chair',
 *   params: { legHeight: { type: 'number', default: 0.45, unit: 'm' } },
 *   build: ({ legHeight }) => { ... },
 * });
 * const artifact = makeChair({ legHeight: 0.5 });
 */
export function defineArtifact(
  def: ArtifactDefinition,
): (params?: Record<string, unknown>) => ArtifactRef {
  return (params?: Record<string, unknown>) => {
    const resolvedParams: Record<string, unknown> = {};
    if (def.params) {
      for (const [key, spec] of Object.entries(def.params)) {
        resolvedParams[key] = params?.[key] ?? spec.default;
      }
    }
    return def.build(resolvedParams);
  };
}
