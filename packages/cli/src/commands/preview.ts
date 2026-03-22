import * as fs from 'fs';
import * as path from 'path';

/**
 * Renders artifact preview images to PNG.
 * Falls back gracefully when the native engine is not available.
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

  console.log(`Rendering preview: ${artifactName}`);
  console.log(`  Size: ${width}x${height}`);
  console.log(`  Angles: ${angles.join(', ')}`);

  try {
    const engine = loadEngine();
    if (!engine) {
      console.log('\n  Native engine not available. Build with: cargo build -p particle-napi');
      console.log('  Preview will be available after building the native module.');
      return;
    }

    const e = engine as { preview: (name: string, angle: string, w: number, h: number) => Buffer };
    for (const angle of angles) {
      const png: Buffer = e.preview(artifactName, angle, width, height);
      const filename = `${artifactName}_${angle}.png`;
      const filepath = path.join(outDir, filename);
      fs.writeFileSync(filepath, png);
      console.log(`  Saved: ${filepath}`);
    }
    console.log('\nDone!');
  } catch (err: unknown) {
    const message = err instanceof Error ? err.message : String(err);
    console.error(`  Preview failed: ${message}`);
  }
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
