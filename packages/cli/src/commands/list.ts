import * as fs from 'fs';
import * as path from 'path';

/**
 * Lists particles, artifacts, or scenes found in the project directory.
 */
export async function listCmd(args: string[]): Promise<void> {
  const type = args[0];
  if (!type || !['particles', 'artifacts', 'scenes'].includes(type)) {
    console.error('Usage: particle list <particles|artifacts|scenes>');
    process.exit(1);
  }

  const dir = findProjectDir();
  const ext =
    type === 'particles' ? '.particle.ts' : type === 'artifacts' ? '.artifact.ts' : '.scene.ts';
  const searchDir = type === 'particles' ? 'particles' : type === 'artifacts' ? 'artifacts' : 'scenes';
  const fullPath = path.join(dir, searchDir);

  if (!fs.existsSync(fullPath)) {
    console.log(`No ${searchDir}/ directory found.`);
    return;
  }

  const files = scanDir(fullPath, ext);
  if (files.length === 0) {
    console.log(`No ${type} found.`);
    return;
  }

  console.log(`\n${type} (${files.length}):\n`);
  for (const file of files) {
    const rel = path.relative(fullPath, file);
    const name = rel.replace(ext, '');
    console.log(`  ${name}`);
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
      fs.existsSync(path.join(dir, 'particle.config.ts')) ||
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
