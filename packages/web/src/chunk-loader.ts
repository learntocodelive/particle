import type { ChunkCoord, LoadedChunk } from './types';

export class ChunkLoader {
  private loadedChunks: Map<string, LoadedChunk> = new Map();
  private loadRadius: number;
  private chunkSize: number;

  constructor(chunkSize = 100, loadRadius = 500) {
    this.chunkSize = chunkSize;
    this.loadRadius = loadRadius;
  }

  private key(coord: ChunkCoord): string {
    return `${coord.x},${coord.z}`;
  }

  /**
   * Computes which chunks should be loaded or unloaded given the current
   * camera position. Mutates internal state and returns delta sets.
   *
   * @param cameraX - World-space X position of the camera
   * @param cameraZ - World-space Z position of the camera
   */
  update(cameraX: number, cameraZ: number): { load: ChunkCoord[]; unload: ChunkCoord[] } {
    const centerChunkX = Math.floor(cameraX / this.chunkSize);
    const centerChunkZ = Math.floor(cameraZ / this.chunkSize);
    const radiusInChunks = Math.ceil(this.loadRadius / this.chunkSize);

    const needed = new Set<string>();
    const toLoad: ChunkCoord[] = [];

    for (let dx = -radiusInChunks; dx <= radiusInChunks; dx++) {
      for (let dz = -radiusInChunks; dz <= radiusInChunks; dz++) {
        const dist = Math.sqrt(dx * dx + dz * dz) * this.chunkSize;
        if (dist <= this.loadRadius) {
          const coord = { x: centerChunkX + dx, z: centerChunkZ + dz };
          const k = this.key(coord);
          needed.add(k);
          if (!this.loadedChunks.has(k)) {
            toLoad.push(coord);
          }
        }
      }
    }

    const toUnload: ChunkCoord[] = [];
    for (const [k, chunk] of this.loadedChunks) {
      if (!needed.has(k)) {
        toUnload.push(chunk.coord);
        this.loadedChunks.delete(k);
      }
    }

    for (const coord of toLoad) {
      this.loadedChunks.set(this.key(coord), {
        coord,
        meshData: null,
        textureData: null,
        lod: 0,
      });
    }

    return { load: toLoad, unload: toUnload };
  }

  /** Returns the number of currently loaded chunks. */
  getLoadedCount(): number {
    return this.loadedChunks.size;
  }
}
