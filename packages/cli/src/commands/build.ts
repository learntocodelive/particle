import * as fs from 'fs';
import * as path from 'path';

interface BuildManifest {
  version: string;
  buildTime: string;
  particles: string[];
  artifacts: string[];
}

/**
 * Runs the particle build pipeline, scanning project sources and writing a
 * build manifest. Full mesh compilation requires the native engine.
 */
export async function build(_args: string[]): Promise<void> {
  const dir = findProjectDir();
  console.log('\nParticle Build Pipeline');
  console.log('======================\n');

  const particleDir = path.join(dir, 'particles');
  const artifactDir = path.join(dir, 'artifacts');
  const buildDir = path.join(dir, 'build');

  const particles = fs.existsSync(particleDir) ? scanDir(particleDir, '.particle.ts') : [];
  const artifacts = fs.existsSync(artifactDir) ? scanDir(artifactDir, '.artifact.ts') : [];

  console.log(`  Particles: ${particles.length}`);
  console.log(`  Artifacts: ${artifacts.length}`);

  if (artifacts.length === 0) {
    console.log('\n  No artifacts to build.');
    return;
  }

  // Ensure output directories exist.
  fs.mkdirSync(path.join(buildDir, 'chunks'), { recursive: true });
  fs.mkdirSync(path.join(buildDir, 'assets'), { recursive: true });

  console.log(`\n  Building ${artifacts.length} artifact(s)...`);
  for (const file of artifacts) {
    const name = path.basename(file).replace('.artifact.ts', '');
    console.log(`    \u2192 ${name}`);
  }

  const manifest: BuildManifest = {
    version: '0.1.0',
    buildTime: new Date().toISOString(),
    particles: particles.map((f) => path.basename(f).replace('.particle.ts', '')),
    artifacts: artifacts.map((f) => path.basename(f).replace('.artifact.ts', '')),
  };

  fs.writeFileSync(path.join(buildDir, 'manifest.json'), JSON.stringify(manifest, null, 2));
  console.log(`\n  Build manifest written to build/manifest.json`);
  console.log('  (Full mesh compilation requires native module — cargo build -p particle-napi)\n');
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
 * Recursively scans a directory for files matching the given extension.
 */
function scanDir(dir: string, ext: string): string[] {
  const results: string[] = [];
  if (!fs.existsSync(dir)) return results;
  const entries = fs.readdirSync(dir, { withFileTypes: true });
  for (const entry of entries) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      results.push(...scanDir(full, ext));
    } else if (entry.name.endsWith(ext)) {
      results.push(full);
    }
  }
  return results;
}
