# Particle Framework

> A particle-up 3D world-building framework where everything is composed from base materials, designed for agentic systems to author, sculpt, preview, and compile 3D worlds for web rendering.

---

## 1. Core Philosophy

- **Everything is particles.** Every object in the world traces back to base material particles. A brick is sand. A table is wood. A house is bricks (which are sand) + wood + metal.
- **Logical composition, visual material.** Particles define material properties (color, weight, texture, reflectivity, transparency). When composed into artifacts, properties are inherited — but rendered as a single mesh, not individual grains.
- **Agent-first.** The API is designed for LLM agents: small composable operations, static image feedback, validation responses, and parameterizable templates.
- **Two-phase lifecycle.** Development = particle recipes (expressive, composable). Production = compiled meshes (optimized, single-draw).

---

## 2. Architecture Overview

### System Layers

```
┌─────────────────────────────────────────────────────────┐
│              TYPESCRIPT SURFACE LAYER                    │
│                                                         │
│  Artifact recipes (.artifact.ts)                        │
│  Particle definitions (.particle.ts)                    │
│  Scene definitions (.scene.ts)                          │
│  World config (world.config.ts)                         │
│  MCP tool server (agent interface)                      │
│  CLI wrapper (particle dev/build/preview)               │
│                    │                                    │
│              napi-rs bindings                           │
│                    │                                    │
├─────────────────────────────────────────────────────────┤
│              RUST ENGINE CORE                           │
│                                                         │
│  ┌──────────┐   ┌───────────┐   ┌────────────────────┐  │
│  │ Particles│──▶│ Artifacts │──▶│   World / Scenes   │  │
│  │ (materials│  │ (composed │   │ (placed on globe,  │  │
│  │  + props) │  │  objects)  │   │  chunk-loaded)     │  │
│  └──────────┘   └───────────┘   └────────────────────┘  │
│       │              │                    │              │
│       ▼              ▼                    ▼              │
│  ┌─────────────────────────────────────────────────┐    │
│  │              BUILD / COMPILE PIPELINE            │    │
│  │  recipe → mesh bake → texture bake → validate   │    │
│  │  → collision simplify → chunk package            │    │
│  └─────────────────────────────────────────────────┘    │
│       │                                                 │
│       ├── CSG Engine (csgrs + Manifold C FFI)           │
│       ├── Mesh Ops (smesh + custom sculpting)           │
│       ├── Physics (rapier3d / parry3d)                  │
│       ├── Headless Preview (wgpu → PNG)                 │
│       ├── UV Unwrapping (xatlas C FFI)                  │
│       ├── Texture Baking (wgpu compute shaders)         │
│       └── Mesh Optimization (meshoptimizer C FFI)       │
│                          │                              │
│         ┌────────────────┴────────────────┐             │
│    napi-rs (native)              wasm-bindgen           │
│    for local dev/CLI             for browser            │
│                                                         │
├─────────────────────────────────────────────────────────┤
│              WEB RENDERER (same Rust, compiled to WASM) │
│                                                         │
│  wgpu → WebGPU (~85% browsers) / WebGL2 fallback       │
│  chunk loader → scene graph → PBR lighting →            │
│  shadows → day/night → camera → interaction             │
└─────────────────────────────────────────────────────────┘
```

### Why This Architecture

The Rust core compiles to **two targets** from a single codebase:
- **Native** (via napi-rs) — for local dev CLI, headless preview, build pipeline
- **WASM** (via wasm-bindgen) — for the browser renderer

TypeScript is the **surface layer only** — artifact recipes, MCP tools, CLI UX. Agents write TypeScript; the heavy computation happens in Rust. This mirrors how SWC, Rspack, and oxc work in production.

---

## 3. Particles (Base Materials)

A particle defines a material — its visual and physical properties. Particles are the atomic building blocks. They are not individual 3D objects; they are material definitions that artifacts reference.

### Properties

| Property       | Type          | Description                                         |
|----------------|---------------|-----------------------------------------------------|
| `name`         | `string`      | Unique identifier (e.g., `"wood"`, `"metal"`)       |
| `color`        | `Color`       | Base color (hex, RGB, or named)                     |
| `texture`      | `TextureRef?` | Optional texture map (grain, roughness pattern)     |
| `weight`       | `number`      | Density in kg/m³ (wood ~600, metal ~7800, sand ~1600)|
| `roughness`    | `number`      | 0 (mirror smooth) to 1 (fully rough)               |
| `reflectivity` | `number`      | 0 (matte) to 1 (perfect mirror)                    |
| `transparency` | `number`      | 0 (opaque) to 1 (fully transparent)                |
| `emissive`     | `Color?`      | Self-illumination color (for screens, lights, etc.) |
| `hardness`     | `number`      | 0 (soft/clay) to 1 (diamond). Affects carve behavior|

### Definition Format (TypeScript)

```typescript
// particles/wood.particle.ts
import { defineParticle } from '@particle/core';

export default defineParticle({
  name: 'wood',
  color: '#8B6914',
  texture: 'grain-oak',       // references a texture from the texture registry
  weight: 600,                // kg/m³
  roughness: 0.7,
  reflectivity: 0.1,
  transparency: 0,
  hardness: 0.4,
});
```

### Built-in Particles

The framework ships with a standard library of common materials:

- **wood** — oak, pine, birch variants
- **metal** — steel, aluminum, copper, gold
- **sand** — fine, coarse, wet
- **stone** — granite, marble, limestone
- **glass** — clear, frosted, tinted
- **plastic** — matte, glossy, rubber
- **fabric** — cotton, leather, silk
- **brick** — (composed from sand particle, included as a convenience)
- **concrete** — (composed from sand + stone)
- **water** — (transparency: 0.8, special render handling)

---

## 4. Artifacts (Composed Objects)

An artifact is a 3D object built from particles through a recipe of operations: shape, sculpt, paint, and compose.

### Operations Vocabulary

#### 4.1 Shape — Create a geometric form from a material

```typescript
shape(particle: string, options: {
  form: 'box' | 'cylinder' | 'sphere' | 'cone' | 'wedge' | 'torus' | 'plane';
  size?: [x: number, y: number, z: number];     // meters (box, plane)
  radius?: number;                                // meters (sphere, cylinder, cone, torus)
  height?: number;                                // meters (cylinder, cone)
  innerRadius?: number;                           // meters (torus)
  segments?: number;                              // smoothness for curved forms
}): Shape
```

All dimensions are in **meters**. Sub-meter precision uses decimals: `0.05` = 5cm, `0.005` = 5mm.

#### 4.2 Sculpt — Modify geometry via boolean/deformation operations

```typescript
// Boolean operations — subtract, intersect, union
carve(target: Shape, subtraction: {
  form: FormType;
  size/radius/height: ...;
  position: [x, y, z];          // relative to target center
  rotation?: [rx, ry, rz];      // degrees
}): Shape

union(a: Shape, b: Shape): Shape
intersect(a: Shape, b: Shape): Shape

// Deformation operations
round(target: Shape, options: {
  edges: 'all' | EdgeSelector;  // which edges to round
  radius: number;               // rounding radius in meters
}): Shape

bevel(target: Shape, options: {
  edges: 'all' | EdgeSelector;
  width: number;
  angle?: number;               // default 45°
}): Shape

smooth(target: Shape, options: {
  iterations?: number;          // subdivision smoothing passes
  factor?: number;              // 0-1, smoothing intensity
}): Shape

extrude(profile: Shape2D, options: {
  depth: number;
  direction?: [x, y, z];
}): Shape

taper(target: Shape, options: {
  axis: 'x' | 'y' | 'z';
  factor: number;               // 0-1, how much to narrow
  end: 'top' | 'bottom' | 'both';
}): Shape
```

#### 4.3 Paint — Override material properties on regions

```typescript
paint(target: Shape, options: {
  color?: Color;
  texture?: TextureRef;
  roughness?: number;
  reflectivity?: number;
  transparency?: number;
  emissive?: Color;
  region?: Region;              // if omitted, applies to entire shape
}): Shape

// Region selectors
region: {
  type: 'face';                 // specific face (top, bottom, front, back, left, right)
  face: FaceSelector;
} | {
  type: 'area';                 // rectangular area on a face
  face: FaceSelector;
  bounds: [x1, y1, x2, y2];    // normalized 0-1 coordinates on the face
} | {
  type: 'sphere';              // spherical region
  center: [x, y, z];
  radius: number;
}
```

#### 4.4 Place — Position a shape within a composition

```typescript
place(shape: Shape, options: {
  position: [x, y, z];          // meters, relative to parent center
  rotation?: [rx, ry, rz];      // degrees around each axis
  scale?: number | [sx, sy, sz]; // uniform or per-axis scale
  parent?: Shape;               // attach to another shape
}): PlacedShape
```

#### 4.5 Compose — Combine placed shapes into an artifact

```typescript
compose(name: string, children: PlacedShape[]): Artifact
```

### Artifact Definition (TypeScript)

```typescript
// artifacts/bench.artifact.ts
import { defineArtifact, shape, place, compose, round } from '@particle/core';

export default defineArtifact({
  name: 'bench',
  category: 'furniture',
  params: {
    material: { type: 'particle', default: 'wood' },
    width: { type: 'number', default: 1.2, unit: 'm' },
    height: { type: 'number', default: 0.45, unit: 'm' },
  },
  build({ material, width, height }) {
    // Seat
    const seat = round(
      shape(material, { form: 'box', size: [width, 0.04, 0.35] }),
      { edges: 'all', radius: 0.005 }
    );

    // Legs
    const leg = round(
      shape(material, { form: 'cylinder', radius: 0.025, height: height - 0.04 }),
      { edges: 'all', radius: 0.003 }
    );

    const legInset = 0.08;
    return compose('bench', [
      place(seat, { position: [0, height, 0] }),
      place(leg, { position: [-width/2 + legInset, (height - 0.04) / 2, -0.12] }),
      place(leg, { position: [width/2 - legInset, (height - 0.04) / 2, -0.12] }),
      place(leg, { position: [-width/2 + legInset, (height - 0.04) / 2, 0.12] }),
      place(leg, { position: [width/2 - legInset, (height - 0.04) / 2, 0.12] }),
    ]);
  },
});
```

### Parameterized Artifacts

Artifacts support parameters so agents can stamp out variations:

```typescript
import bench from './artifacts/bench.artifact';

const woodBench = bench({ material: 'wood', width: 1.5 });
const metalBench = bench({ material: 'metal', width: 1.0, height: 0.5 });
```

### Artifact Composition (Artifacts from Artifacts)

Artifacts can compose other artifacts, enabling hierarchical building:

```typescript
// artifacts/park-seating.artifact.ts
import { defineArtifact, place, compose } from '@particle/core';
import bench from './bench.artifact';
import table from './table.artifact';

export default defineArtifact({
  name: 'park-seating',
  category: 'furniture-set',
  build() {
    return compose('park-seating', [
      place(bench({ width: 1.5 }), { position: [0, 0, -0.8] }),
      place(table({}),              { position: [0, 0, 0] }),
      place(bench({ width: 1.5 }), { position: [0, 0, 0.8], rotation: [0, 180, 0] }),
    ]);
  },
});
```

---

## 5. World Configuration

### world.config.ts

```typescript
import { defineWorld } from '@particle/core';

export default defineWorld({
  name: 'my-world',

  // Globe
  globe: {
    radius: 6_371_000,           // meters (Earth-sized, but configurable)
    landCover: 'grass',          // default ground particle/texture
    landArea: {                  // active playable region
      center: { lat: 0, lng: 0 },
      radius: 5000,              // meters from center — 5km playable area
    },
  },

  // Sun & Lighting
  sun: {
    color: '#FFF5E1',
    intensity: 1.0,
    dayDuration: 1440,           // seconds for a full day cycle (24 min = 1 day)
    startTime: 0.25,             // 0-1, fraction of day (0.25 = 6:00 AM / sunrise)
  },

  // Ambient
  sky: {
    type: 'atmospheric',         // atmospheric scattering simulation
    turbidity: 2,
  },

  // Physics
  gravity: 9.81,                 // m/s² (Earth standard)

  // Rendering
  chunks: {
    size: 100,                   // meters per chunk side
    loadRadius: 500,             // meters — how far to load around camera
    lodLevels: 3,                // levels of detail for distant chunks
  },

  // Coordinate system
  coordinates: 'latlong',        // lat/lng/height — flat-local assumption for placement
});
```

### Coordinate System

The world uses **latitude, longitude, and height** for global positioning:

```typescript
type WorldPosition = {
  lat: number;      // degrees latitude
  lng: number;      // degrees longitude
  height: number;   // meters above ground (0 = ground level)
};
```

When placing artifacts, agents work in **local flat coordinates** (meters, x/y/z) relative to a scene anchor point. The framework handles curvature mapping internally.

**Object size restriction:** No single artifact can exceed 1/1000th of the globe's circumference in any dimension (~40m for Earth-sized, scales with globe radius).

---

## 6. Scenes (Placing Artifacts in the World)

A scene places artifacts at world coordinates:

```typescript
// scenes/village.scene.ts
import { defineScene } from '@particle/core';
import house from '../artifacts/house.artifact';
import bench from '../artifacts/bench.artifact';
import streetLamp from '../artifacts/street-lamp.artifact';

export default defineScene({
  name: 'village',
  anchor: { lat: 40.7128, lng: -74.0060 },   // scene origin in world coordinates

  // Within a scene, positions are in local meters relative to anchor
  placements: [
    { artifact: house({}), position: [0, 0, 0], rotation: [0, 0, 0] },
    { artifact: house({}), position: [20, 0, 0], rotation: [0, 45, 0] },
    { artifact: bench({ material: 'wood' }), position: [10, 0, 5] },
    { artifact: streetLamp({}), position: [10, 0, -2] },
  ],

  // Scene-level lighting (in addition to sun)
  lights: [
    // Street lamp's actual light source
    { type: 'point', position: [10, 3.5, -2], color: '#FFE4B5', intensity: 0.8, radius: 15 },
  ],
});
```

---

## 7. Lighting System

### Global Lighting (from world config)

- **Sun** — directional light that moves with the day/night cycle. Casts shadows.
- **Sky ambient** — atmospheric scattering provides ambient fill light. Changes color with time of day.
- **Moonlight** — subtle directional light during night (automatic).

### Scene / Artifact Lighting (configurable)

Agents can place light sources for interiors, lamps, screens, etc.

```typescript
type Light = {
  type: 'point' | 'spot' | 'directional' | 'area';
  position: [x, y, z];
  color: Color;
  intensity: number;            // 0-1
  radius?: number;              // meters, for point/spot falloff
  angle?: number;               // degrees, for spot lights
  target?: [x, y, z];          // direction for spot/directional
  castShadow?: boolean;         // default true
};
```

---

## 8. Physics Engine

### Gravity

- All artifacts have mass derived from: `volume × particle.weight (density)`.
- Unsupported objects fall to the ground or onto the nearest surface below.
- The build validator flags artifacts that would float (no support beneath).

### Collision / Obstacle Detection

- No two solid artifacts can occupy the same space.
- At **author time**, the framework warns on overlap.
- At **build time**, overlapping solids cause a build failure with a diagnostic report showing which artifacts collide and where.
- Transparent/non-solid objects (water, glass) can be configured to allow overlap.

### Collision Boundaries

- During development: precise mesh collision for accuracy.
- At build time: simplified collision hulls are generated (convex hull or bounding box, configurable per artifact).

---

## 9. Agent Tooling API

The framework exposes a set of tools designed for LLM agent interaction:

### 9.1 Authoring Tools

```typescript
// Create and manipulate shapes
shape(particle, options): Shape
carve(target, subtraction): Shape
union(a, b): Shape
intersect(a, b): Shape
round(target, options): Shape
bevel(target, options): Shape
smooth(target, options): Shape
extrude(profile, options): Shape
taper(target, options): Shape
paint(target, options): Shape
place(shape, options): PlacedShape
compose(name, children): Artifact
```

### 9.2 Preview Tools (Static Image Snapshots)

```typescript
// Single angle preview
preview(artifact: Artifact, options: {
  angle: 'front' | 'back' | 'left' | 'right' | 'top' | 'bottom' | 'perspective';
  zoom?: number;                // 1 = fit to view, >1 = closer
  lighting?: 'day' | 'night' | 'studio';  // studio = neutral even lighting
}): ImageSnapshot

// Standard 6-view coverage
previewAll(artifact: Artifact): {
  front: ImageSnapshot;
  back: ImageSnapshot;
  left: ImageSnapshot;
  right: ImageSnapshot;
  top: ImageSnapshot;
  bottom: ImageSnapshot;
}

// Scene preview (multiple artifacts in context)
previewScene(scene: Scene, options: {
  cameraPosition: [x, y, z];
  lookAt: [x, y, z];
  time?: number;                // 0-1, time of day
}): ImageSnapshot
```

### 9.3 Inspection Tools

```typescript
// Get artifact metadata
inspect(artifact: Artifact): {
  name: string;
  dimensions: { width: number; height: number; depth: number };  // meters
  weight: number;               // kg (calculated from volume × density)
  particleBreakdown: Record<string, number>;  // material → volume percentage
  childCount: number;           // number of composed sub-shapes
  boundingBox: { min: [x,y,z]; max: [x,y,z] };
}

// Validate an artifact or scene
validate(target: Artifact | Scene): {
  valid: boolean;
  errors: ValidationError[];    // overlaps, floating objects, size violations
  warnings: ValidationWarning[];// near-overlaps, extreme weights
}
```

### 9.4 Build Tools

```typescript
// Compile a single artifact to production mesh
build(artifact: Artifact): {
  mesh: CompiledMesh;
  textures: CompiledTexture[];
  collisionHull: CollisionMesh;
  metadata: BuildMetadata;
}

// Build entire world for production
buildWorld(): {
  chunks: ChunkPackage[];
  globalAssets: AssetManifest;
  report: BuildReport;          // size, poly count, errors
}
```

---

## 10. Build Pipeline

### Development → Production Compilation

```
Source (recipes)
    │
    ├──▶ Parse artifact recipe (TypeScript execution)
    ├──▶ Execute shape/sculpt/compose operations → intermediate geometry
    ├──▶ Merge overlapping same-material regions
    ├──▶ Bake textures (combine material textures into UV-mapped atlas)
    ├──▶ Bake material properties into vertex data or material maps
    ├──▶ Generate simplified collision hull
    ├──▶ Validate (no solid overlaps, gravity check, size limits)
    ├──▶ LOD generation (3 levels: full, medium, low)
    ├──▶ Chunk assignment (world position → chunk index)
    └──▶ Output: .pmesh (Particle Mesh) + .ptex (Particle Texture) + .pcol (collision)
```

### Build Validation Rules

1. **No solid overlap** — two solid artifacts sharing space = build error.
2. **Gravity check** — artifacts without ground or support beneath = build error.
3. **Size limit** — artifact exceeding max dimension relative to globe = build error.
4. **Material resolution** — all referenced particles must be defined = build error.
5. **Chunk fit** — all artifacts must fall within the defined land area = build warning.

---

## 11. Web Renderer

### Runtime Architecture

```
Browser
  │
  ├── Chunk Loader (loads .pmesh/.ptex/.pcol by camera proximity)
  ├── Scene Graph (hierarchical transform management)
  ├── Render Pipeline (WebGPU primary, WebGL2 fallback)
  │   ├── Shadow Pass (sun + placed lights)
  │   ├── Geometry Pass (compiled meshes)
  │   ├── Lighting Pass (sun + ambient + placed lights)
  │   └── Post-processing (tone mapping, fog for distance)
  ├── Day/Night Cycle (sun position, sky color, ambient changes)
  ├── Camera System (first-person, orbit, fly)
  └── Physics Runtime (gravity for dynamic objects, collision response)
```

### Chunk Loading Strategy

- Camera position mapped to lat/lng → determine active chunks.
- Load chunks within `loadRadius` at full detail.
- Load chunks beyond at reduced LOD levels.
- Unload chunks beyond 2× `loadRadius`.
- Preload chunks in the direction of camera movement.

### Performance Targets

- 60fps on mid-range hardware (GTX 1060 / M1 equivalent)
- <2s initial load (first visible chunk)
- <500ms chunk swap (as camera moves)
- Max 500K triangles in view at any time (managed via LOD)

---

## 12. Project Structure

### Framework Repository (this repo)

```
particle/
├── FRAMEWORK.md                 # This document
│
├── crates/                      # Rust engine (Cargo workspace)
│   ├── Cargo.toml               # Workspace root
│   ├── particle-core/           # Shape, Artifact, Particle types
│   ├── particle-csg/            # CSG booleans (csgrs + Manifold FFI)
│   ├── particle-mesh/           # Mesh sculpting (half-edge ops)
│   ├── particle-physics/        # Gravity + collision (rapier3d/parry3d)
│   ├── particle-renderer/       # wgpu renderer (PBR, shadows, chunks)
│   ├── particle-baker/          # Texture baking + UV unwrap
│   ├── particle-optimizer/      # LOD + mesh simplification
│   ├── particle-napi/           # napi-rs bindings → Node.js
│   └── particle-wasm/           # wasm-bindgen bindings → browser
│
├── packages/                    # TypeScript packages
│   ├── core/                    # @particle/core — TS API (calls particle-napi)
│   ├── cli/                     # @particle/cli — CLI tools
│   ├── agent/                   # @particle/agent — MCP tool server
│   ├── std/                     # @particle/std — built-in particles & templates
│   └── web/                     # @particle/web — browser runtime (loads WASM)
│
├── package.json                 # Root package.json (npm workspace)
├── Cargo.toml                   # Root Cargo.toml (points to crates/)
└── .gitignore
```

### User World Project (created by `npx @particle/cli init`)

```
my-world/
├── particles/                   # Base material definitions
│   ├── wood.particle.ts
│   ├── metal.particle.ts
│   ├── sand.particle.ts
│   ├── glass.particle.ts
│   └── plastic.particle.ts
├── textures/                    # Texture assets referenced by particles
│   ├── grain-oak.png
│   ├── brushed-steel.png
│   └── sand-fine.png
├── artifacts/                   # Composed object recipes
│   ├── primitives/              # Basic building blocks
│   │   ├── plank.artifact.ts
│   │   ├── brick.artifact.ts
│   │   └── pipe.artifact.ts
│   ├── furniture/               # Category-organized
│   │   ├── bench.artifact.ts
│   │   ├── table.artifact.ts
│   │   └── chair.artifact.ts
│   ├── structures/
│   │   ├── wall.artifact.ts
│   │   ├── door.artifact.ts
│   │   └── house.artifact.ts
│   └── electronics/
│       ├── tv-remote.artifact.ts
│       └── lamp.artifact.ts
├── scenes/                      # World placements
│   ├── village.scene.ts
│   └── park.scene.ts
├── world.config.ts              # Globe, sun, gravity, chunks
├── particle.config.ts           # Framework configuration (renderer, build settings)
├── build/                       # Compiled output (gitignored)
│   ├── chunks/
│   │   ├── chunk_0_0.pmesh
│   │   └── chunk_0_0.ptex
│   ├── assets/
│   └── manifest.json
└── package.json
```

---

## 13. CLI

```bash
# Initialize a new particle world project
npx @particle/cli init my-world

# Development
particle dev                     # Start dev server with hot reload
particle preview bench           # Preview a single artifact (opens browser)
particle preview bench --angles all  # Generate 6-angle static snapshots
particle preview village.scene   # Preview a scene

# Validation
particle validate                # Run all validation checks
particle validate bench          # Validate a single artifact
particle inspect bench           # Print artifact metadata (weight, dimensions, etc.)

# Build
particle build                   # Compile everything for production
particle build --artifact bench  # Compile a single artifact
particle serve                   # Serve production build locally

# Utilities
particle list particles          # List all defined particles
particle list artifacts          # List all artifacts
particle list scenes             # List all scenes
```

---

## 14. Agent Integration Pattern

Agents interact with the framework through a tool registry. The framework exposes MCP-compatible tools:

### Tool Categories for Agents

| Tool             | Purpose                              | Returns                |
|------------------|--------------------------------------|------------------------|
| `create_shape`   | Create a geometric form from material| Shape ID               |
| `sculpt`         | Carve, round, bevel, smooth, extrude | Modified Shape ID      |
| `paint`          | Override material properties         | Modified Shape ID      |
| `place`          | Position shape in composition        | Placed Shape ID        |
| `compose`        | Combine shapes into artifact         | Artifact ID            |
| `preview`        | Get static image from angle          | Image (base64/file)    |
| `preview_all`    | Get 6-angle coverage                 | 6 Images               |
| `inspect`        | Get metadata (weight, size, etc.)    | JSON metadata          |
| `validate`       | Check for physics/overlap violations | Validation report      |
| `build`          | Compile to production mesh           | Build report           |
| `list_particles` | List available materials             | Particle list          |
| `list_artifacts` | List existing artifacts              | Artifact list          |

### Agent Workflow Example

```
Agent: "Build a wooden park bench"

1. list_particles → sees "wood" available
2. create_shape("wood", { form: "box", size: [1.2, 0.04, 0.35] }) → seat_id
3. sculpt(seat_id, { op: "round", edges: "all", radius: 0.005 }) → seat_id
4. create_shape("wood", { form: "cylinder", radius: 0.025, height: 0.41 }) → leg_id
5. compose("bench", [
     place(seat_id, [0, 0.45, 0]),
     place(leg_id, [-0.5, 0.205, -0.12]),
     place(leg_id, [0.5, 0.205, -0.12]),
     place(leg_id, [-0.5, 0.205, 0.12]),
     place(leg_id, [0.5, 0.205, 0.12]),
   ]) → bench_id
6. preview(bench_id, "perspective") → sees the bench, decides it looks good
7. preview_all(bench_id) → checks all 6 angles
8. inspect(bench_id) → { weight: 12.4kg, dimensions: [1.2, 0.45, 0.35] }
9. validate(bench_id) → { valid: true }
10. build(bench_id) → compiled mesh ready for production
```

---

## 15. Framework Packages

### Rust Crates (engine core)

```
particle-core         # Shape, Artifact, Particle types, compose/place operations
particle-csg          # CSG boolean ops (csgrs + Manifold C FFI)
particle-mesh         # Mesh sculpting (round, bevel, smooth, extrude, taper)
                      # Built on smesh half-edge data structure
particle-physics      # Gravity engine, AABB collision detection, validation
                      # Built on rapier3d / parry3d
particle-renderer     # wgpu-based renderer (PBR, shadows, day/night, chunk loading)
                      # Compiles to native (headless preview) and WASM (browser)
particle-baker        # Texture baking (wgpu compute shaders) + UV unwrap (xatlas FFI)
particle-optimizer    # LOD generation, mesh simplification (meshoptimizer FFI)
particle-napi         # napi-rs bindings exposing engine to Node.js/TypeScript
particle-wasm         # wasm-bindgen bindings for browser runtime
```

### TypeScript Packages (surface layer)

```
@particle/core        # TS API — defineParticle, defineArtifact, shape, place, compose
                      # Calls into particle-napi under the hood
@particle/cli         # CLI tools (dev, preview, build, validate, inspect)
                      # Thin TS wrapper around particle-napi
@particle/agent       # MCP tool server for agent integration (rmcp or TS MCP SDK)
@particle/std         # Standard library (built-in particles, common artifact templates)
@particle/web         # Browser runtime — loads WASM, initializes renderer, chunk loader
```

---

## 16. Technical Choices

### Language Strategy: Rust Core + TypeScript Surface

| Layer              | Language   | Rationale                                              |
|--------------------|------------|--------------------------------------------------------|
| Engine core        | **Rust**   | Zero GC, near-native WASM, memory safety, single codebase for native + browser |
| Surface API        | **TypeScript** | Agents write TS fluently, MCP Tier 1, npm ecosystem |
| TS → Rust bridge   | **napi-rs** | 1.75-2.5x faster than WASM for local dev, auto TS types, proven at scale (SWC, Rspack, oxc) |
| Browser bridge     | **wasm-bindgen** | Same Rust code compiled to WASM for browser runtime |

### Component Choices

| Concern            | Choice                      | Rust Crate / Library                | Maturity    |
|--------------------|-----------------------------|-------------------------------------|-------------|
| 3D Math            | glam (SIMD-optimized)       | `glam`                              | Production  |
| CSG Booleans       | csgrs + Manifold C FFI      | `csgrs`, `manifold-sys`             | Medium      |
| Mesh Data Structure| Half-edge mesh              | `smesh`                             | Growing     |
| Mesh Sculpting     | Custom ops on smesh          | Custom                              | To build    |
| Physics            | rapier3d / parry3d          | `rapier3d`, `parry3d`               | Production  |
| Renderer           | wgpu (WebGPU/WebGL2)        | `wgpu`                              | Production  |
| Headless Preview   | wgpu offscreen → PNG        | `wgpu`, `image`                     | Production  |
| UV Unwrapping      | xatlas C FFI                | `xatlas-rs`                         | Workable    |
| Texture Baking     | wgpu compute shaders        | Custom                              | To build    |
| Mesh Optimization  | meshoptimizer C FFI         | `meshopt`                           | Production  |
| LOD Generation     | meshoptimizer simplify      | `meshopt`                           | Production  |
| Build Pipeline     | Tokio + Rayon               | `tokio`, `rayon`                    | Production  |
| CLI                | Clap + Axum                 | `clap`, `axum`                      | Production  |
| MCP Server         | Official Rust SDK           | `rmcp`                              | Functional  |
| Agent Protocol     | MCP (Model Context Protocol)| TS MCP SDK (surface) + rmcp (core)  | Production  |
| Build Output       | Custom binary format        | `bincode` / custom                  | Production  |
| File Watching      | notify                      | `notify`                            | Production  |

### Known Gaps & Mitigation

| Gap                        | Severity | Mitigation Strategy                                    |
|----------------------------|----------|--------------------------------------------------------|
| CSG robustness (complex meshes) | Medium | Use Manifold via C FFI for robust booleans; csgrs for simple cases |
| Mesh sculpting ops         | High     | Build bevel/round/smooth/extrude on smesh half-edge structure |
| Texture baking             | High     | Implement as wgpu compute shader pipeline              |
| Rust compile times         | Medium   | Workspace splitting, mold linker, sccache; users never touch rustc |
| wgpu headless on CI        | Low      | Require real GPU or SwiftShader; test on physical hardware |

### Why Not Alternatives

| Alternative         | Why Rejected                                                       |
|---------------------|--------------------------------------------------------------------|
| Pure TypeScript     | CSG/mesh ops orders of magnitude slower; no headless GPU rendering; GC breaks 60fps |
| Pure C++            | No MCP SDK; agents writing C++ is hostile; memory safety issues in geometry code |
| Zig                 | Zero geometry/3D ecosystem; no MCP SDK; fast compilation doesn't outweigh empty ecosystem |
| Go                  | GC pauses; no geometry ecosystem; large WASM binaries              |
| Three.js renderer   | Would mean two codebases (Rust build + JS render); single Rust/wgpu codebase is cleaner |
| Bevy engine         | 15+ MB WASM; no multithreading in WASM; opinionated ECS not suited to custom framework |

### Production Precedents

| Project      | Stack                    | Validates                                    |
|--------------|--------------------------|----------------------------------------------|
| SWC          | Rust + napi-rs + TS CLI  | Rust engine with TS surface via napi-rs      |
| Rspack       | Rust + napi-rs + TS CLI  | Same pattern at ByteDance scale              |
| Veloren      | Rust + wgpu              | wgpu for production 3D rendering             |
| Townscaper   | Rust + wgpu → WASM       | wgpu compiled to WASM for web 3D             |
| Figma        | C++ → WASM + TS UI      | Native engine compiled to WASM for browser   |
| Google Earth | C++ → WASM               | Complex 3D world in browser via WASM         |

---

## 17. Future Extensions (Not in v1)

- Material interactions (rust, burn, shatter, melt)
- Structural integrity simulation (load-bearing calculations)
- Water/fluid dynamics
- Weather system (rain, wind, snow)
- Animation system (moving parts, doors, wheels)
- Multiplayer / real-time collaboration
- Terrain sculpting (hills, valleys, rivers)
- Vegetation system (trees, grass with wind)
- Sound propagation (materials affect acoustics)
- Custom particle physics (sand flowing, cloth draping)
