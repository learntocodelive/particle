export interface PipeParams {
  material?: string;
  radius?: number;
  height?: number;
}

/**
 * Returns a recipe descriptor for a cylindrical pipe or tube.
 * @param params - Optional radius, height, and material override.
 */
export function pipeRecipe(params?: PipeParams) {
  const material = params?.material ?? 'metal-steel';
  const radius = params?.radius ?? 0.025;
  const height = params?.height ?? 1.0;
  return { material, form: 'cylinder' as const, radius, height };
}
