export interface WorldConfig {
  canvasId?: string;
  canvas?: HTMLCanvasElement;
  width?: number;
  height?: number;
  antialias?: boolean;
}

export interface ChunkCoord {
  x: number;
  z: number;
}

export interface LoadedChunk {
  coord: ChunkCoord;
  meshData: ArrayBuffer | null;
  textureData: ArrayBuffer | null;
  lod: number;
}

export interface CameraState {
  position: [number, number, number];
  target: [number, number, number];
  up: [number, number, number];
  fov: number;
  near: number;
  far: number;
}

export type CameraMode = 'orbit' | 'first-person' | 'fly';

export interface DayNightState {
  time: number;        // 0-1, fraction of day
  sunPosition: [number, number, number];
  ambientColor: [number, number, number];
  sunColor: [number, number, number];
  sunIntensity: number;
}

export interface RenderStats {
  fps: number;
  trianglesInView: number;
  chunksLoaded: number;
  drawCalls: number;
}
