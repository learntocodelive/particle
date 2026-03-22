import { getEngine } from './engine';
import type { ArtifactRef, ArtifactInfo, ValidationResult, PreviewOptions, ImageSnapshot } from './types';

/**
 * Returns physical and structural metadata for a composed artifact.
 *
 * @param artifact - A reference to the artifact to inspect.
 * @returns Dimensions, weight, triangle count, and per-particle breakdown.
 */
export function inspect(artifact: ArtifactRef): ArtifactInfo {
  const raw = getEngine().inspect(artifact.name);
  return {
    name: raw.name,
    dimensions: raw.dimensions,
    weight: raw.weight,
    childCount: raw.child_count,
    triangleCount: raw.triangle_count,
    particleBreakdown: raw.particle_breakdown,
  };
}

/**
 * Validates an artifact for structural correctness.
 *
 * @param artifact - A reference to the artifact to validate.
 * @returns A result object containing a validity flag, errors, and warnings.
 */
export function validate(artifact: ArtifactRef): ValidationResult {
  const raw = getEngine().validate(artifact.name);
  return {
    valid: raw.valid,
    errors: raw.errors,
    warnings: raw.warnings,
  };
}

/**
 * Renders a PNG preview of an artifact from a given camera angle.
 *
 * @param artifact - A reference to the artifact to render.
 * @param options - Optional camera angle and output dimensions (default 512x512).
 * @returns An image snapshot containing the PNG buffer and its dimensions.
 */
export function preview(artifact: ArtifactRef, options?: PreviewOptions): ImageSnapshot {
  const width = options?.width ?? 512;
  const height = options?.height ?? 512;
  const png = getEngine().preview(artifact.name, options?.angle, width, height);
  return { png, width, height };
}

/**
 * Renders PNG previews from all six cardinal angles plus perspective.
 *
 * @param artifact - A reference to the artifact to render.
 * @param width - Output image width in pixels (default 512).
 * @param height - Output image height in pixels (default 512).
 * @returns A map of angle name to image snapshot.
 */
export function previewAll(
  artifact: ArtifactRef,
  width = 512,
  height = 512,
): Record<string, ImageSnapshot> {
  const angles = ['front', 'back', 'left', 'right', 'top', 'bottom'] as const;
  const result: Record<string, ImageSnapshot> = {};
  for (const angle of angles) {
    result[angle] = preview(artifact, { angle, width, height });
  }
  return result;
}
