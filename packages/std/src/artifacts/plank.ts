export interface PlankParams {
  material?: string;
  length?: number;
  width?: number;
  thickness?: number;
}

/**
 * Returns a recipe descriptor for a wood plank shape.
 * @param params - Optional dimensions and material override.
 */
export function plankRecipe(params?: PlankParams) {
  const material = params?.material ?? 'wood-oak';
  const length = params?.length ?? 1.0;
  const width = params?.width ?? 0.15;
  const thickness = params?.thickness ?? 0.025;
  return { material, form: 'box' as const, size: [length, thickness, width] as [number, number, number] };
}
