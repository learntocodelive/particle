import { getEngine } from './engine';
import type { FormType, FormParams, ShapeRef, PaintOptions } from './types';

/**
 * Creates a new shape from a registered particle and a geometric form.
 *
 * @param particleName - The name of the registered particle material.
 * @param options - The form type, optional segment count, and form-specific parameters.
 * @returns A reference to the created shape.
 */
export function shape(
  particleName: string,
  options: { form: FormType; segments?: number } & FormParams,
): ShapeRef {
  const { form, segments, ...params } = options;
  const id = getEngine().createShape(particleName, form, params, segments);
  return { id, particleName, form };
}

/**
 * Applies paint (material overrides) to an existing shape.
 *
 * @param shapeRef - The shape to paint.
 * @param options - One or more visual property overrides.
 * @returns The same shape reference (mutations are applied in place on the engine side).
 */
export function paint(shapeRef: ShapeRef, options: PaintOptions): ShapeRef {
  getEngine().paintShape(
    shapeRef.id,
    options.color,
    options.roughness,
    options.reflectivity,
    options.transparency,
  );
  return shapeRef;
}

/**
 * Subtracts the tool shape from the target shape (boolean difference).
 *
 * @param target - The shape to cut into.
 * @param tool - The shape used as the cutting tool.
 * @returns A new shape reference for the resulting geometry.
 */
export function carve(target: ShapeRef, tool: ShapeRef): ShapeRef {
  const id = getEngine().carve(target.id, tool.id);
  return { id, particleName: target.particleName, form: target.form };
}

/**
 * Merges two shapes into one (boolean union).
 *
 * @param a - First shape.
 * @param b - Second shape.
 * @returns A new shape reference for the fused geometry.
 */
export function fuse(a: ShapeRef, b: ShapeRef): ShapeRef {
  const id = getEngine().fuse(a.id, b.id);
  return { id, particleName: a.particleName, form: a.form };
}

/**
 * Returns the intersection of two shapes (boolean intersection).
 *
 * @param a - First shape.
 * @param b - Second shape.
 * @returns A new shape reference containing only the overlapping volume.
 */
export function overlap(a: ShapeRef, b: ShapeRef): ShapeRef {
  const id = getEngine().overlap(a.id, b.id);
  return { id, particleName: a.particleName, form: a.form };
}
