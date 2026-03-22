import * as fs from 'fs';
import * as path from 'path';

interface ArtifactInfo {
  dimensions: { x: number; y: number; z: number };
  weight: number;
  triangle_count: number;
  child_count: number;
  particle_breakdown?: Record<string, number>;
}

/**
 * Prints metadata and engine inspection data for a named artifact.
 */
export async function inspectCmd(args: string[]): Promise<void> {
  const artifactName = args[0];
  if (!artifactName) {
    console.error('Usage: particle inspect <artifact-name>');
    process.exit(1);
  }

  const dir = findProjectDir();
  const artifactDir = path.join(dir, 'artifacts');
  const files = scanForArtifact(artifactDir, artifactName);

  if (files.length > 0) {
    console.log(`\nArtifact: ${artifactName}`);
    console.log(`  File: ${path.relative(dir, files[0])}`);

    const stat = fs.statSync(files[0]);
    console.log(`  Size: ${stat.size} bytes`);
    console.log(`  Modified: ${stat.mtime.toISOString()}`);
  } else {
    console.log(`\nArtifact '${artifactName}' not found in ${artifactDir}`);
  }

  // Attempt engine-level inspection for rich metadata.
  try {
    const engine = loadEngine();
    if (engine) {
      const info = (engine as { inspect: (name: string) => ArtifactInfo }).inspect(artifactName);
      console.log(
        `\n  Dimensions: ${info.dimensions.x.toFixed(2)} x ${info.dimensions.y.toFixed(2)} x ${info.dimensions.z.toFixed(2)} m`,
      );
      console.log(`  Weight: ${info.weight.toFixed(1)} kg`);
      console.log(`  Triangles: ${info.triangle_count}`);
      console.log(`  Children: ${info.child_count}`);
      if (info.particle_breakdown) {
        console.log(`  Materials:`);
        for (const [mat, pct] of Object.entries(info.particle_breakdown)) {
          console.log(`    ${mat}: ${pct.toFixed(1)}%`);
        }
      }
    }
  } catch {
    console.log(
      '\n  (Engine inspection requires native module — build with cargo build -p particle-napi)',
    );
  }
  console.log();
}

/**
 * Walks up the directory tree looking for a particle project root.
 */
function findProjectDir(): string {
  let dir = process.cwd();
  for (let i = 0; i < 10; i++) {
    if (
      fs.existsSync(path.join(dir, 'world.config.ts')) ||
      fs.existsSync(path.join(dir, 'particles'))
    ) {
      return dir;
    }
    const parent = path.dirname(dir);
    if (parent === dir) break;
    dir = parent;
  }
  return process.cwd();
}

/**
 * Recursively searches for a specific artifact file by name.
 */
function scanForArtifact(dir: string, name: string): string[] {
  if (!fs.existsSync(dir)) return [];
  const results: string[] = [];
  const entries = fs.readdirSync(dir, { withFileTypes: true });
  for (const entry of entries) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      results.push(...scanForArtifact(full, name));
    } else if (entry.name === `${name}.artifact.ts`) {
      results.push(full);
    }
  }
  return results;
}

/**
 * Attempts to load the native particle engine.
 * Returns null if the native module has not been built yet.
 */
function loadEngine(): unknown {
  try {
    // eslint-disable-next-line @typescript-eslint/no-require-imports
    const native = require('../../../crates/particle-napi') as {
      ParticleEngine: new () => unknown;
    };
    return new native.ParticleEngine();
  } catch {
    return null;
  }
}
