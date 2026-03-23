import * as fs from 'fs';
import * as path from 'path';
import { loadRecipe, getParticleApi } from '../recipe-loader';

/**
 * Renders artifact preview images to PNG.
 *
 * Loads the .artifact.ts recipe file, executes it via the recipe loader to
 * build the artifact in the engine, then calls preview() for each angle.
 */
export async function preview(args: string[]): Promise<void> {
  const artifactName = args[0];
  if (!artifactName) {
    console.error(
      'Usage: particle preview <artifact-name> [--angles all] [--width N] [--height N] [--out DIR]',
    );
    process.exit(1);
  }

  const allAngles = args.includes('--angles') && args[args.indexOf('--angles') + 1] === 'all';
  const widthIdx = args.indexOf('--width');
  const heightIdx = args.indexOf('--height');
  const outIdx = args.indexOf('--out');
  const width = widthIdx >= 0 ? parseInt(args[widthIdx + 1], 10) : 512;
  const height = heightIdx >= 0 ? parseInt(args[heightIdx + 1], 10) : 512;
  const outDir = outIdx >= 0 ? args[outIdx + 1] : '.';

  const angles = allAngles
    ? ['front', 'back', 'left', 'right', 'top', 'bottom', 'perspective']
    : ['perspective'];

  const dir = findProjectDir();

  // Locate the .artifact.ts file for the requested artifact.
  const artifactFile = findArtifactFile(dir, artifactName);
  if (!artifactFile) {
    console.error(`Artifact '${artifactName}' not found in ${path.join(dir, 'artifacts')}/`);
    process.exit(1);
  }

  console.log(`Loading: ${path.relative(dir, artifactFile)}`);

  try {
    // Transpile and execute the recipe; this registers the artifact with the engine.
    const recipe = await loadRecipe(artifactFile);

    // defineArtifact returns a factory function; call it with defaults to obtain the ref.
    const artifactRef = typeof recipe === 'function' ? recipe() : recipe;

    if (!artifactRef || typeof artifactRef.name !== 'string') {
      console.error('Recipe did not produce a valid artifact (expected { name: string })');
      process.exit(1);
    }

    const api = getParticleApi();

    console.log(`Rendering: ${artifactRef.name} (${width}x${height})`);
    console.log(`Angles: ${angles.join(', ')}`);

    fs.mkdirSync(outDir, { recursive: true });

    for (const angle of angles) {
      try {
        const snapshot = api.preview(artifactRef, { angle, width, height });
        if (snapshot.png.length > 0) {
          const filename = `${artifactName}_${angle}.png`;
          const filepath = path.join(outDir, filename);
          fs.writeFileSync(filepath, snapshot.png);
          console.log(`  Saved: ${filepath}`);
        } else {
          console.log(
            `  ${angle}: empty render (engine may not support GPU rendering in this environment)`,
          );
        }
      } catch (err: unknown) {
        const message = err instanceof Error ? err.message : String(err);
        console.log(`  ${angle}: render failed — ${message}`);
      }
    }

    console.log('\nDone!');
  } catch (err: unknown) {
    const message = err instanceof Error ? err.message : String(err);
    console.error(`Failed to load recipe: ${message}`);
    process.exit(1);
  }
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
