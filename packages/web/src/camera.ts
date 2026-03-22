import type { CameraState, CameraMode } from './types';

export class Camera {
  state: CameraState;
  mode: CameraMode;

  private orbitDistance: number;
  private orbitTheta: number;  // horizontal angle
  private orbitPhi: number;    // vertical angle

  constructor(mode: CameraMode = 'orbit') {
    this.mode = mode;
    this.orbitDistance = 10;
    this.orbitTheta = 0;
    this.orbitPhi = Math.PI / 4;
    this.state = {
      position: [0, 5, 10],
      target: [0, 0, 0],
      up: [0, 1, 0],
      fov: 60,
      near: 0.1,
      far: 10000,
    };
    this.updateOrbitPosition();
  }

  setTarget(x: number, y: number, z: number): void {
    this.state.target = [x, y, z];
    this.updateOrbitPosition();
  }

  setDistance(distance: number): void {
    this.orbitDistance = Math.max(0.1, distance);
    this.updateOrbitPosition();
  }

  orbit(deltaTheta: number, deltaPhi: number): void {
    this.orbitTheta += deltaTheta;
    this.orbitPhi = Math.max(0.1, Math.min(Math.PI - 0.1, this.orbitPhi + deltaPhi));
    this.updateOrbitPosition();
  }

  zoom(delta: number): void {
    this.orbitDistance = Math.max(0.1, this.orbitDistance + delta);
    this.updateOrbitPosition();
  }

  private updateOrbitPosition(): void {
    const [tx, ty, tz] = this.state.target;
    const x = tx + this.orbitDistance * Math.sin(this.orbitPhi) * Math.cos(this.orbitTheta);
    const y = ty + this.orbitDistance * Math.cos(this.orbitPhi);
    const z = tz + this.orbitDistance * Math.sin(this.orbitPhi) * Math.sin(this.orbitTheta);
    this.state.position = [x, y, z];
  }

  /**
   * Returns the view matrix as a column-major Float32Array.
   * Placeholder — returns identity matrix until full lookAt implementation is wired.
   */
  getViewMatrix(): Float32Array {
    return new Float32Array([
      1, 0, 0, 0,
      0, 1, 0, 0,
      0, 0, 1, 0,
      0, 0, 0, 1,
    ]);
  }

  /**
   * Returns the projection matrix as a column-major Float32Array.
   * Placeholder — returns identity matrix until full perspective projection is wired.
   * @param aspect - Viewport width / height ratio
   */
  getProjectionMatrix(_aspect: number): Float32Array {
    return new Float32Array([
      1, 0, 0, 0,
      0, 1, 0, 0,
      0, 0, 1, 0,
      0, 0, 0, 1,
    ]);
  }
}
