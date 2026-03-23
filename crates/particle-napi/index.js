const { existsSync } = require('fs');
const { join } = require('path');

// Platform-specific binary names, in order of preference.
const platformBinaries = [
  `particle-napi.${process.platform}-${process.arch}.node`,
  'particle-napi.node',
  'particle_napi.node',
];

let nativeModule;

// Try platform-specific binaries co-located with this file.
for (const name of platformBinaries) {
  const p = join(__dirname, name);
  if (existsSync(p)) {
    nativeModule = require(p);
    break;
  }
}

// Fall back to loading from the cargo target directory (development).
if (!nativeModule) {
  const devPaths = [
    join(__dirname, '../../target/release/libparticle_napi.dylib'),
    join(__dirname, '../../target/release/libparticle_napi.so'),
    join(__dirname, '../../target/release/particle_napi.dll'),
    join(__dirname, '../../target/debug/libparticle_napi.dylib'),
    join(__dirname, '../../target/debug/libparticle_napi.so'),
    join(__dirname, '../../target/debug/particle_napi.dll'),
  ];

  for (const candidate of devPaths) {
    if (existsSync(candidate)) {
      // Node.js requires native addons to have a .node extension.
      // Symlink the dylib/so/dll to a .node file beside this loader.
      const symlinkPath = join(__dirname, 'particle-napi.node');
      if (!existsSync(symlinkPath)) {
        try {
          require('fs').symlinkSync(candidate, symlinkPath);
        } catch {
          // If symlinking fails (permissions, Windows, etc.), copy instead.
          require('fs').copyFileSync(candidate, symlinkPath);
        }
      }
      nativeModule = require(symlinkPath);
      break;
    }
  }
}

if (!nativeModule) {
  throw new Error(
    'Failed to load particle-napi native module. ' +
    'Run `cargo build --release -p particle-napi` first.'
  );
}

module.exports = nativeModule;
