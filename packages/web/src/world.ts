import { Camera } from './camera';
import { ChunkLoader } from './chunk-loader';
import { loadWasm, type ParticleWasmModule } from './wasm';
import type { WorldConfig, CameraMode, RenderStats, DayNightState } from './types';

/**
 * Top-level browser runtime for a Particle world.
 *
 * Usage:
 * ```ts
 * const world = new ParticleWorld({ canvasId: 'my-canvas' });
 * await world.init();
 * world.start();
 * ```
 */
export class ParticleWorld {
  private canvas: HTMLCanvasElement | null = null;
  private camera: Camera;
  private chunkLoader: ChunkLoader;
  private wasm: ParticleWasmModule | null = null;
  private animationFrame: number = 0;
  private running = false;
  private dayTime = 0.25;     // start at sunrise
  private dayDuration = 1440; // seconds per full day cycle

  constructor(config?: Partial<WorldConfig>) {
    this.camera = new Camera('orbit');
    this.chunkLoader = new ChunkLoader();

    if (typeof document !== 'undefined' && config) {
      if (config.canvas) {
        this.canvas = config.canvas;
      } else if (config.canvasId) {
        this.canvas = document.getElementById(config.canvasId) as HTMLCanvasElement;
      }
    }
  }

  /**
   * Loads the WASM module and sets up the renderer on the canvas.
   * Must be awaited before calling {@link start}.
   */
  async init(): Promise<void> {
    this.wasm = await loadWasm();

    if (this.canvas) {
      const width = this.canvas.width || 800;
      const height = this.canvas.height || 600;
      this.wasm.init_renderer(this.canvas.id, width, height);
      this.setupInputHandlers();
    }
  }

  /** Starts the render loop. Safe to call multiple times — idempotent. */
  start(): void {
    if (this.running) return;
    this.running = true;
    this.loop();
  }

  /** Stops the render loop and cancels any pending animation frame. */
  stop(): void {
    this.running = false;
    if (this.animationFrame) {
      cancelAnimationFrame(this.animationFrame);
      this.animationFrame = 0;
    }
  }

  /**
   * Replaces the camera with a new instance in the given mode.
   * @param mode - One of `'orbit'`, `'first-person'`, or `'fly'`
   */
  setCamera(mode: CameraMode): void {
    this.camera = new Camera(mode);
  }

  /** Moves the orbit camera target to world-space coordinates. */
  setCameraTarget(x: number, y: number, z: number): void {
    this.camera.setTarget(x, y, z);
  }

  /** Sets the orbit radius from the target point. */
  setCameraDistance(distance: number): void {
    this.camera.setDistance(distance);
  }

  /**
   * Sets the time of day for the day/night cycle.
   * @param time - Value in [0, 1] where 0 = midnight, 0.25 = sunrise, 0.5 = noon, 0.75 = sunset
   */
  setTimeOfDay(time: number): void {
    this.dayTime = Math.max(0, Math.min(1, time));
  }

  /** Returns the current day/night lighting state derived from {@link dayTime}. */
  getDayNightState(): DayNightState {
    const angle = this.dayTime * Math.PI * 2;
    const sunY = Math.sin(angle);
    const sunX = Math.cos(angle);

    const isDay = sunY > -0.1;
    const intensity = isDay ? Math.max(0, sunY) : 0;

    return {
      time: this.dayTime,
      sunPosition: [sunX, Math.max(0.1, sunY), 0.3],
      ambientColor: isDay ? [0.4, 0.45, 0.6] : [0.05, 0.05, 0.15],
      sunColor: [1.0, 0.95, 0.85],
      sunIntensity: intensity,
    };
  }

  /** Returns render performance statistics from the WASM module. */
  getStats(): RenderStats {
    if (this.wasm) {
      return JSON.parse(this.wasm.get_stats()) as RenderStats;
    }
    return { fps: 0, trianglesInView: 0, chunksLoaded: this.chunkLoader.getLoadedCount(), drawCalls: 0 };
  }

  /** Stops the loop, releases the canvas reference, and nulls the WASM handle. */
  destroy(): void {
    this.stop();
    this.canvas = null;
    this.wasm = null;
  }

  private loop(): void {
    if (!this.running) return;

    // Update chunk streaming based on camera position
    const [cx, , cz] = this.camera.state.position;
    const chunkUpdates = this.chunkLoader.update(cx, cz);

    if (this.wasm) {
      for (const coord of chunkUpdates.load) {
        this.wasm.load_chunk(coord.x, coord.z, new Uint8Array(0));
      }
      for (const coord of chunkUpdates.unload) {
        this.wasm.unload_chunk(coord.x, coord.z);
      }

      const aspect = this.canvas ? this.canvas.width / this.canvas.height : 1;
      this.wasm.render_frame(
        this.camera.getViewMatrix(),
        this.camera.getProjectionMatrix(aspect),
        this.dayTime,
      );
    }

    // Advance day/night cycle (one full rotation per dayDuration seconds at 60 fps)
    this.dayTime = (this.dayTime + 1 / (this.dayDuration * 60)) % 1;

    this.animationFrame = requestAnimationFrame(() => this.loop());
  }

  private setupInputHandlers(): void {
    if (!this.canvas) return;

    let isDragging = false;
    let lastX = 0;
    let lastY = 0;

    this.canvas.addEventListener('mousedown', (e) => {
      isDragging = true;
      lastX = e.clientX;
      lastY = e.clientY;
    });

    this.canvas.addEventListener('mousemove', (e) => {
      if (!isDragging) return;
      const dx = e.clientX - lastX;
      const dy = e.clientY - lastY;
      lastX = e.clientX;
      lastY = e.clientY;
      this.camera.orbit(dx * 0.01, dy * 0.01);
    });

    this.canvas.addEventListener('mouseup', () => {
      isDragging = false;
    });

    this.canvas.addEventListener('mouseleave', () => {
      isDragging = false;
    });

    this.canvas.addEventListener('wheel', (e) => {
      e.preventDefault();
      this.camera.zoom(e.deltaY * 0.01);
    }, { passive: false });
  }
}
