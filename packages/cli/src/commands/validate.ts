import * as fs from 'fs';
import * as path from 'path';

/**
 * Runs structural validation checks against artifact source files.
 * Full semantic validation requires the native engine.
 */
export async function validateCmd(args: string[]): Promise<void> {
  const artifactName = args[0];

  if (artifactName) {
    console.log(`\nValidating: ${artifactName}`);
  } else {
    console.log('\nValidating all artifacts...');
  }

  const dir = findProjectDir();
  const artifactDir = path.join(dir, 'artifacts');

  if (!fs.existsSync(artifactDir)) {
    console.log('  No artifacts/ directory found.');
    return;
  }

  const files = scanDir(artifactDir, '.artifact.ts');
  const filtered = artifactName
    ? files.filter((f) => path.basename(f).replace('.artifact.ts', '') === artifactName)
    : files;

  if (filtered.length === 0) {
    console.log(artifactName ? `  Artifact '${artifactName}' not found.` : '  No artifacts found.');
    return;
  }

  let passed = 0;
  let failed = 0;

  for (const file of filtered) {
    const name = path.basename(file).replace('.artifact.ts', '');

    try {
      const content = fs.readFileSync(file, 'utf-8');
      const hasDefine = content.includes('defineArtifact') || content.includes('compose');
      const hasExport = content.includes('export');

      if (hasDefine && hasExport) {
        console.log(`  \u2713 ${name} \u2014 valid structure`);
        passed++;
      } else {
        console.log(`  \u2717 ${name} \u2014 missing defineArtifact or export`);
        failed++;
      }
    } catch (err: unknown) {
      const message = err instanceof Error ? err.message : String(err);
      console.log(`  \u2717 ${name} \u2014 ${message}`);
      failed++;
    }
  }

  console.log(`\n  ${passed} passed, ${failed} failed, ${filtered.length} total\n`);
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
