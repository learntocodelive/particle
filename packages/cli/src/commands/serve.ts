import * as fs from 'fs';
import * as path from 'path';
import * as http from 'http';

const MIME_TYPES: Record<string, string> = {
  '.html': 'text/html',
  '.js': 'application/javascript',
  '.json': 'application/json',
  '.png': 'image/png',
  '.wasm': 'application/wasm',
  '.css': 'text/css',
};

/**
 * Serves the production build directory over HTTP.
 * Run `particle build` first to generate the build/ output.
 */
export async function serve(args: string[]): Promise<void> {
  const portIdx = args.indexOf('--port');
  const port = portIdx >= 0 ? parseInt(args[portIdx + 1], 10) : 8080;

  const dir = findProjectDir();
  const buildDir = path.join(dir, 'build');

  if (!fs.existsSync(buildDir)) {
    console.error('No build/ directory found. Run `particle build` first.');
    process.exit(1);
  }

  const server = http.createServer((req, res) => {
    const urlPath = req.url ?? '/';
    let filePath = path.join(buildDir, urlPath === '/' ? 'index.html' : urlPath);

    // Prevent directory traversal outside the build directory.
    if (!filePath.startsWith(buildDir)) {
      res.writeHead(403);
      res.end('Forbidden');
      return;
    }

    // Fall back to manifest when index.html is absent.
    if (!fs.existsSync(filePath) && urlPath === '/') {
      filePath = path.join(buildDir, 'manifest.json');
    }

    if (!fs.existsSync(filePath)) {
      res.writeHead(404);
      res.end('Not found');
      return;
    }

    const ext = path.extname(filePath);
    const mime = MIME_TYPES[ext] ?? 'application/octet-stream';

    try {
      const data = fs.readFileSync(filePath);
      res.writeHead(200, { 'Content-Type': mime });
      res.end(data);
    } catch {
      res.writeHead(500);
      res.end('Internal server error');
    }
  });

  server.listen(port, () => {
    console.log(`\nServing production build from: ${buildDir}`);
    console.log(`  http://localhost:${port}\n`);
  });
}

/**
 * Walks up the directory tree looking for a particle project root with a build
 * output or config file.
 */
function findProjectDir(): string {
  let dir = process.cwd();
  for (let i = 0; i < 10; i++) {
    if (
      fs.existsSync(path.join(dir, 'build')) ||
      fs.existsSync(path.join(dir, 'world.config.ts'))
    ) {
      return dir;
    }
    const parent = path.dirname(dir);
    if (parent === dir) break;
    dir = parent;
  }
  return process.cwd();
}
