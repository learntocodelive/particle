import * as fs from 'fs';
import * as path from 'path';
import * as http from 'http';

/**
 * Starts a local development server with filesystem watching for hot-reload
 * notifications. Serves a minimal status UI and a JSON status API.
 */
export async function dev(args: string[]): Promise<void> {
  const portIdx = args.indexOf('--port');
  const port = portIdx >= 0 ? parseInt(args[portIdx + 1], 10) : 3000;

  const dir = findProjectDir();
  console.log(`\nParticle Dev Server`);
  console.log(`  Project: ${dir}`);
  console.log(`  Port: ${port}`);

  // Watch all source directories that exist.
  const watchDirs = ['particles', 'artifacts', 'scenes']
    .map((d) => path.join(dir, d))
    .filter((d) => fs.existsSync(d));

  for (const watchDir of watchDirs) {
    fs.watch(watchDir, { recursive: true }, (_event, filename) => {
      if (filename && (filename.endsWith('.ts') || filename.endsWith('.json'))) {
        const time = new Date().toLocaleTimeString();
        console.log(`  [${time}] Changed: ${filename}`);
      }
    });
  }

  const projectName = path.basename(dir);

  const server = http.createServer((req, res) => {
    if (req.url === '/') {
      res.writeHead(200, { 'Content-Type': 'text/html' });
      res.end(`<!DOCTYPE html>
<html><head><title>Particle Dev Server</title></head>
<body style="font-family: monospace; background: #111; color: #eee; padding: 2em;">
<h1>Particle Dev Server</h1>
<p>Project: ${projectName}</p>
<p>Watching for changes...</p>
</body></html>`);
    } else if (req.url === '/api/status') {
      res.writeHead(200, { 'Content-Type': 'application/json' });
      const particles = fs.existsSync(path.join(dir, 'particles'))
        ? scanDir(path.join(dir, 'particles'), '.particle.ts')
        : [];
      const artifacts = fs.existsSync(path.join(dir, 'artifacts'))
        ? scanDir(path.join(dir, 'artifacts'), '.artifact.ts')
        : [];
      res.end(JSON.stringify({ particles: particles.length, artifacts: artifacts.length }));
    } else {
      res.writeHead(404);
      res.end('Not found');
    }
  });

  server.listen(port, () => {
    console.log(`\n  http://localhost:${port}`);
    console.log(`  Watching for changes...\n`);
  });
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
