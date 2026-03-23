import * as fs from 'fs';
import * as path from 'path';
import { loadRecipe, getParticleApi } from '../recipe-loader';

interface ArtifactInfo {
  dimensions: { x: number; y: number; z: number };
  weight: number;
  triangle_count: number;
  child_count: number;
  particle_breakdown?: Record<string, number>;
}

/**
 * Prints metadata and engine inspection data for a named artifact.
 *
 * Loads the .artifact.ts recipe file, executes it to register the artifact
 * with the engine, then queries the engine for rich metadata.
 */
export async function inspectCmd(args: string[]): Promise<void> {
  const artifactName = args[0];
  if (!artifactName) {
    console.error('Usage: particle inspect <artifact-name>');
    process.exit(1);
  }

  const dir = findProjectDir();
  const artifactFile = findArtifactFile(dir, artifactName);

  if (!artifactFile) {
    console.log(`\nArtifact '${artifactName}' not found in ${path.join(dir, 'artifacts')}/`);
    process.exit(1);
  }

  console.log(`\nArtifact: ${artifactName}`);
  console.log(`  File: ${path.relative(dir, artifactFile)}`);

  const stat = fs.statSync(artifactFile);
  console.log(`  Size: ${stat.size} bytes`);
  console.log(`  Modified: ${stat.mtime.toISOString()}`);

  try {
    // Transpile and execute the recipe to register it with the engine.
    const recipe = await loadRecipe(artifactFile);
    const artifactRef = typeof recipe === 'function' ? recipe() : recipe;

    if (!artifactRef || typeof artifactRef.name !== 'string') {
      console.error('\n  Recipe did not produce a valid artifact (expected { name: string })');
      return;
    }

    const api = getParticleApi();
    const info: ArtifactInfo = api.inspect(artifactRef);

    console.log(
      `\n  Dimensions: ${info.dimensions.x.toFixed(2)} x ${info.dimensions.y.toFixed(2)} x ${info.dimensions.z.toFixed(2)} m`,
    );
    console.log(`  Weight: ${info.weight.toFixed(1)} kg`);
    console.log(`  Triangles: ${info.triangle_count}`);
    console.log(`  Children: ${info.child_count}`);
    if (info.particle_breakdown) {
      console.log(`  Materials:`);
      for (const [mat, pct] of Object.entries(info.particle_breakdown)) {
        console.log(`    ${mat}: ${(pct as number).toFixed(1)}%`);
      }
    }
  } catch (err: unknown) {
    const message = err instanceof Error ? err.message : String(err);
    console.error(`\n  Failed to load recipe: ${message}`);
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
 * Recursively searches for `<name>.artifact.ts` under the artifacts directory.
 */
function findArtifactFile(dir: string, name: string): string | null {
  const artifactDir = path.join(dir, 'artifacts');
  if (!fs.existsSync(artifactDir)) return null;

  const search = (d: string): string | null => {
    const entries = fs.readdirSync(d, { withFileTypes: true });
    for (const entry of entries) {
      const full = path.join(d, entry.name);
      if (entry.isDirectory()) {
        const found = search(full);
        if (found) return found;
      } else if (entry.name === `${name}.artifact.ts`) {
        return full;
      }
    }
    return null;
  };

  return search(artifactDir);
}
