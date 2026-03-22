export interface TableParams {
  material?: string;
  length?: number;
  width?: number;
  height?: number;
  legRadius?: number;
}

/**
 * Returns a recipe descriptor for a basic rectangular table.
 * @param params - Optional dimensions and material override.
 */
export function tableRecipe(params?: TableParams) {
  const material = params?.material ?? 'wood-oak';
  const length = params?.length ?? 1.2;
  const width = params?.width ?? 0.6;
  const height = params?.height ?? 0.75;
  const legRadius = params?.legRadius ?? 0.025;
  return {
    material,
    form: 'compound' as const,
    parts: {
      top: { form: 'box' as const, size: [length, 0.04, width] as [number, number, number] },
      legFrontLeft:  { form: 'cylinder' as const, radius: legRadius, height: height - 0.04 },
      legFrontRight: { form: 'cylinder' as const, radius: legRadius, height: height - 0.04 },
      legBackLeft:   { form: 'cylinder' as const, radius: legRadius, height: height - 0.04 },
      legBackRight:  { form: 'cylinder' as const, radius: legRadius, height: height - 0.04 },
    },
  };
}
