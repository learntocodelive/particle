export interface BrickParams {
  material?: string;
  length?: number;
  width?: number;
  height?: number;
}

/**
 * Returns a recipe descriptor for a standard brick shape.
 * Default dimensions follow the UK standard brick (215 x 102.5 x 65 mm).
 * @param params - Optional dimensions and material override.
 */
export function brickRecipe(params?: BrickParams) {
  const material = params?.material ?? 'brick';
  const length = params?.length ?? 0.215;
  const width = params?.width ?? 0.1025;
  const height = params?.height ?? 0.065;
  return { material, form: 'box' as const, size: [length, height, width] as [number, number, number] };
}
