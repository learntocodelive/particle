import * as fs from 'fs';
import * as path from 'path';

export async function init(args: string[]): Promise<void> {
  const name = args[0];
  if (!name) {
    console.error('Usage: particle init <project-name>');
    process.exit(1);
  }

  const dir = path.resolve(name);
  if (fs.existsSync(dir)) {
    console.error(`Directory '${name}' already exists`);
    process.exit(1);
  }

  fs.mkdirSync(dir, { recursive: true });
  fs.mkdirSync(path.join(dir, 'particles'));
  fs.mkdirSync(path.join(dir, 'textures'));
  fs.mkdirSync(path.join(dir, 'artifacts'));
  fs.mkdirSync(path.join(dir, 'scenes'));

  // package.json
  fs.writeFileSync(
    path.join(dir, 'package.json'),
    JSON.stringify(
      {
        name,
        version: '0.1.0',
        private: true,
        dependencies: { '@particle/core': '^0.1.0', '@particle/std': '^0.1.0' },
      },
      null,
      2,
    ),
  );

  // world.config.ts
  fs.writeFileSync(
    path.join(dir, 'world.config.ts'),
    `import { defineWorld } from '@particle/core';

export default defineWorld({
  name: '${name}',
  globe: {
    radius: 6_371_000,
    landCover: 'grass',
    landArea: { center: { lat: 0, lng: 0 }, radius: 5000 },
  },
  sun: { color: '#FFF5E1', intensity: 1.0, dayDuration: 1440, startTime: 0.25 },
  sky: { type: 'atmospheric', turbidity: 2 },
  gravity: 9.81,
  chunks: { size: 100, loadRadius: 500, lodLevels: 3 },
  coordinates: 'latlong',
});
`,
  );

  // Sample particle
  fs.writeFileSync(
    path.join(dir, 'particles', 'wood.particle.ts'),
    `import { defineParticle } from '@particle/core';

export default defineParticle({
  name: 'wood',
  color: '#8B6914',
  weight: 600,
  roughness: 0.7,
  reflectivity: 0.1,
  transparency: 0,
  hardness: 0.4,
});
`,
  );

  // Sample artifact
  fs.writeFileSync(
    path.join(dir, 'artifacts', 'bench.artifact.ts'),
    `import { defineArtifact, shape, place, compose } from '@particle/core';

export default defineArtifact({
  name: 'bench',
  category: 'furniture',
  params: {
    material: { type: 'particle', default: 'wood' },
    width: { type: 'number', default: 1.2, unit: 'm' },
  },
  build({ material, width }) {
    const seat = shape(material, { form: 'box', size: [width, 0.04, 0.35] });
    const leg = shape(material, { form: 'cylinder', radius: 0.025, height: 0.41 });

    return compose('bench', [
      place(seat, { position: [0, 0.45, 0] }),
      place(leg, { position: [-width/2 + 0.08, 0.205, -0.12] }),
      place(leg, { position: [width/2 - 0.08, 0.205, -0.12] }),
      place(leg, { position: [-width/2 + 0.08, 0.205, 0.12] }),
      place(leg, { position: [width/2 - 0.08, 0.205, 0.12] }),
    ]);
  },
});
`,
  );

  console.log(`Created particle world project: ${name}/`);
  console.log(`  particles/wood.particle.ts`);
  console.log(`  artifacts/bench.artifact.ts`);
  console.log(`  world.config.ts`);
  console.log(`\nNext: cd ${name} && npm install`);
}
