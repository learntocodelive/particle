/** Mirrors the exports expected from the particle-wasm Rust crate. */
export interface ParticleWasmModule {
  // These will be exported from the particle-wasm Rust crate
  init_renderer(canvas_id: string, width: number, height: number): void;
  render_frame(view_matrix: Float32Array, projection_matrix: Float32Array, time: number): void;
  load_chunk(x: number, z: number, data: Uint8Array): void;
  unload_chunk(x: number, z: number): void;
  resize(width: number, height: number): void;
  /** Returns a JSON-encoded {@link RenderStats} object. */
  get_stats(): string;
}

let wasmModule: ParticleWasmModule | null = null;

/**
 * Loads the particle WASM module from `wasmUrl` (default `/particle.wasm`).
 * Returns a cached instance on subsequent calls.
 *
 * Until the WASM binary is compiled via `cargo build -p particle-wasm
 * --target wasm32-unknown-unknown`, this returns a no-op placeholder so the
 * full API surface remains usable.
 *
 * @param wasmUrl - Optional override for the WASM binary URL
 */
export async function loadWasm(wasmUrl?: string): Promise<ParticleWasmModule> {
  if (wasmModule) return wasmModule;

  const _url = wasmUrl ?? '/particle.wasm';

  try {
    // When the WASM module is built, it will be loaded here:
    // const module = await import(_url);
    // wasmModule = module as ParticleWasmModule;
    throw new Error('WASM module not yet built — use particle build:wasm first');
  } catch (e) {
    console.warn('Particle WASM module not available. Run the demo at packages/web/demo/index.html for WebGPU rendering.');
    console.warn('To build WASM: cargo build -p particle-wasm --target wasm32-unknown-unknown');

    // Return a no-op placeholder so the API surface works
    wasmModule = {
      init_renderer(_id: string, _w: number, _h: number) {},
      render_frame(_v: Float32Array, _p: Float32Array, _t: number) {},
      load_chunk(_x: number, _z: number, _d: Uint8Array) {},
      unload_chunk(_x: number, _z: number) {},
      resize(_w: number, _h: number) {},
      get_stats() {
        return JSON.stringify({ fps: 0, trianglesInView: 0, chunksLoaded: 0, drawCalls: 0 });
      },
    };
    return wasmModule;
  }
}
