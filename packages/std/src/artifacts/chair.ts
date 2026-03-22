export interface ChairParams {
  material?: string;
  seatSize?: number;
  seatHeight?: number;
  backHeight?: number;
  legRadius?: number;
}

/**
 * Returns a recipe descriptor for a basic four-legged chair.
 * @param params - Optional dimensions and material override.
 */
export function chairRecipe(params?: ChairParams) {
  const material = params?.material ?? 'wood-oak';
  const seatSize = params?.seatSize ?? 0.45;
  const seatHeight = params?.seatHeight ?? 0.45;
  const backHeight = params?.backHeight ?? 0.5;
  const legRadius = params?.legRadius ?? 0.02;
  return {
    material,
    form: 'compound' as const,
    parts: {
      seat: { form: 'box' as const, size: [seatSize, 0.03, seatSize] as [number, number, number] },
      back: { form: 'box' as const, size: [seatSize, backHeight, 0.03] as [number, number, number] },
      legFrontLeft:  { form: 'cylinder' as const, radius: legRadius, height: seatHeight },
      legFrontRight: { form: 'cylinder' as const, radius: legRadius, height: seatHeight },
      legBackLeft:   { form: 'cylinder' as const, radius: legRadius, height: seatHeight },
      legBackRight:  { form: 'cylinder' as const, radius: legRadius, height: seatHeight },
    },
  };
}
