export type Color = string; // hex string like "#FF8800"

export type FormType = 'box' | 'cylinder' | 'sphere' | 'cone' | 'torus' | 'wedge' | 'plane';

export interface BoxParams { size: [number, number, number] }
export interface CylinderParams { radius: number; height: number }
export interface SphereParams { radius: number }
export interface ConeParams { radius: number; height: number }
export interface TorusParams { radius: number; inner_radius: number }
export interface WedgeParams { size: [number, number, number] }
export interface PlaneParams { width?: number; height?: number }

export type FormParams = BoxParams | CylinderParams | SphereParams | ConeParams | TorusParams | WedgeParams | PlaneParams;

export interface ParticleDefinition {
  name: string;
  color: Color;
  texture?: string;
  weight: number;       // kg/m³
  roughness: number;    // 0-1
  reflectivity: number; // 0-1
  transparency: number; // 0-1
  hardness: number;     // 0-1
}

export interface ShapeRef {
  id: number;
  particleName: string;
  form: FormType;
}

export interface PlacedShapeRef {
  shapeId: number;
  position?: [number, number, number];
  rotation?: [number, number, number];
}

export interface ArtifactRef {
  name: string;
}

export interface ArtifactInfo {
  name: string;
  dimensions: { x: number; y: number; z: number };
  weight: number;
  childCount: number;
  triangleCount: number;
  particleBreakdown: Record<string, number>;
}

export interface ValidationResult {
  valid: boolean;
  errors: string[];
  warnings: string[];
}

export interface PaintOptions {
  color?: Color;
  roughness?: number;
  reflectivity?: number;
  transparency?: number;
}

export type CameraAngle = 'front' | 'back' | 'left' | 'right' | 'top' | 'bottom' | 'perspective';

export interface PreviewOptions {
  angle?: CameraAngle;
  width?: number;
  height?: number;
}

export interface ImageSnapshot {
  png: Buffer;
  width: number;
  height: number;
}
