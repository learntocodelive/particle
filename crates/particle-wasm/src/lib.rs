//! Particle WASM — wasm-bindgen bindings for the browser runtime.
//!
//! Exposes the Particle engine to JavaScript/TypeScript via wasm-bindgen.
//! Loaded by the `@particle/web` TypeScript package.
//!
//! The browser renderer uses WebGPU APIs directly via JS interop; this crate
//! does not depend on `particle-renderer` (which requires native wgpu/pollster).

use std::collections::HashMap;

use wasm_bindgen::prelude::*;

use particle_core::artifact::Artifact;
use particle_core::chunk::chunks_in_radius;
use particle_core::daynight::compute_day_night;
use particle_core::factory::ShapeFactory;
use particle_core::material::{Particle, ParticleRegistry};
use particle_core::shape::{Form, PlacedShape};
use particle_core::types::{Color, Transform};
use particle_core::validate::validate_artifact;
use particle_core::world::WorldConfig;

/// Internal placement descriptor for JSON deserialization from JS callers.
#[derive(serde::Deserialize)]
struct PlacementDesc {
    shape_id: u32,
    #[serde(default)]
    position: [f32; 3],
    #[serde(default)]
    rotation: [f32; 3],
}

/// The Particle engine exposed to JavaScript.
///
/// Provides a stateful session for registering materials, creating shapes,
/// composing artifacts, and extracting GPU-ready vertex/index data for WebGPU.
///
/// # Example (JavaScript)
///
/// ```js
/// const engine = new ParticleWasmEngine();
/// engine.register_particle("wood", "#8B6914", 600, 0.7, 0.1, 0.0, 0.4);
/// const id = engine.create_shape("wood", JSON.stringify({ Box: { size: [1, 1, 1] } }), 16);
/// engine.compose("crate", JSON.stringify([{ shape_id: id, position: [0, 0, 0], rotation: [0, 0, 0] }]));
/// const vertices = engine.get_vertex_data("crate"); // Float32Array
/// const indices  = engine.get_index_data("crate");  // Uint32Array
/// ```
#[wasm_bindgen]
pub struct ParticleWasmEngine {
    registry: ParticleRegistry,
    factory: ShapeFactory,
    shapes: HashMap<u64, particle_core::shape::Shape>,
    artifacts: HashMap<String, Artifact>,
    world_config: WorldConfig,
    day_time: f32,
}

#[wasm_bindgen]
impl ParticleWasmEngine {
    /// Create a new engine instance with Earth-default world config.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            registry: ParticleRegistry::new(),
            factory: ShapeFactory::new(),
            shapes: HashMap::new(),
            artifacts: HashMap::new(),
            world_config: WorldConfig::earth_default("default"),
            day_time: 0.25,
        }
    }

    /// Register a particle material by name and visual/physical properties.
    ///
    /// - `color_hex`: HTML hex color, e.g. `"#8B6914"`.
    /// - `weight`: density in kg/m³.
    /// - `roughness`: 0 (smooth) – 1 (rough).
    /// - `reflectivity`: 0 (matte) – 1 (mirror).
    /// - `transparency`: 0 (opaque) – 1 (fully transparent).
    /// - `hardness`: 0 (soft/clay) – 1 (diamond).
    pub fn register_particle(
        &mut self,
        name: &str,
        color_hex: &str,
        weight: f32,
        roughness: f32,
        reflectivity: f32,
        transparency: f32,
        hardness: f32,
    ) {
        let mut p = Particle::new(name);
        p.color = Color::from_hex(color_hex);
        p.weight = weight;
        p.roughness = roughness;
        p.reflectivity = reflectivity;
        p.transparency = transparency;
        p.hardness = hardness;
        self.registry.register(p);
    }

    /// Return all registered particle names as a JSON array of strings.
    pub fn list_particles(&self) -> String {
        serde_json::to_string(&self.registry.list()).unwrap_or_default()
    }

    /// Create a shape from a particle material and a form.
    ///
    /// `form_json` must be a JSON-encoded [`Form`] variant, e.g.:
    /// - `{"Box":{"size":[1.0,1.0,1.0]}}`
    /// - `{"Sphere":{"radius":0.5}}`
    /// - `{"Cylinder":{"radius":0.5,"height":2.0}}`
    ///
    /// Returns the shape ID to be used in [`compose`].
    pub fn create_shape(
        &mut self,
        particle_name: &str,
        form_json: &str,
        segments: u32,
    ) -> Result<u32, JsError> {
        let form: Form = serde_json::from_str(form_json)
            .map_err(|e| JsError::new(&format!("Invalid form JSON: {}", e)))?;

        let shape = self
            .factory
            .create(particle_name, form, segments, &self.registry)
            .map_err(|e| JsError::new(&e))?;

        let id = shape.id as u32;
        self.shapes.insert(shape.id, shape);
        Ok(id)
    }

    /// Compose named shapes into an artifact.
    ///
    /// `placements_json` is a JSON array of placement objects:
    /// ```json
    /// [{"shape_id": 1, "position": [0, 0, 0], "rotation": [0, 0, 0]}]
    /// ```
    pub fn compose(&mut self, name: &str, placements_json: &str) -> Result<(), JsError> {
        let descs: Vec<PlacementDesc> = serde_json::from_str(placements_json)
            .map_err(|e| JsError::new(&format!("Invalid placements JSON: {}", e)))?;

        let mut children = Vec::with_capacity(descs.len());
        for desc in &descs {
            let shape = self
                .shapes
                .get(&(desc.shape_id as u64))
                .ok_or_else(|| JsError::new(&format!("Shape {} not found", desc.shape_id)))?
                .clone();

            children.push(PlacedShape {
                shape,
                transform: Transform {
                    position: glam::Vec3::new(
                        desc.position[0],
                        desc.position[1],
                        desc.position[2],
                    ),
                    rotation: glam::Vec3::new(
                        desc.rotation[0],
                        desc.rotation[1],
                        desc.rotation[2],
                    ),
                    scale: glam::Vec3::ONE,
                },
            });
        }

        self.artifacts
            .insert(name.to_string(), Artifact::new(name, children));
        Ok(())
    }

    /// Return rich metadata about an artifact as JSON ([`ArtifactInfo`]).
    pub fn inspect(&self, name: &str) -> Result<String, JsError> {
        let artifact = self
            .artifacts
            .get(name)
            .ok_or_else(|| JsError::new(&format!("Artifact '{}' not found", name)))?;
        let info = artifact.inspect(&self.registry);
        serde_json::to_string(&info)
            .map_err(|e| JsError::new(&format!("Serialization error: {}", e)))
    }

    /// Validate an artifact for structural issues. Returns JSON:
    /// ```json
    /// {"valid": true, "errors": [], "warnings": []}
    /// ```
    pub fn validate(&self, name: &str) -> Result<String, JsError> {
        let artifact = self
            .artifacts
            .get(name)
            .ok_or_else(|| JsError::new(&format!("Artifact '{}' not found", name)))?;
        let result = validate_artifact(artifact);
        serde_json::to_string(&serde_json::json!({
            "valid": result.valid,
            "errors": result.errors,
            "warnings": result.warnings,
        }))
        .map_err(|e| JsError::new(&format!("Serialization error: {}", e)))
    }

    /// Return interleaved vertex data for an artifact as a flat `f32` array,
    /// ready to upload to a WebGPU vertex buffer.
    ///
    /// Layout per vertex: `[x, y, z, nx, ny, nz, r, g, b]` (9 floats).
    pub fn get_vertex_data(&self, name: &str) -> Result<Vec<f32>, JsError> {
        let artifact = self
            .artifacts
            .get(name)
            .ok_or_else(|| JsError::new(&format!("Artifact '{}' not found", name)))?;

        let mut data = Vec::new();
        for child in &artifact.children {
            let color = self
                .registry
                .get(&child.shape.particle_name)
                .map(|p| [p.color.r, p.color.g, p.color.b])
                .unwrap_or([0.5, 0.5, 0.5]);
            let vertices = &child.shape.mesh.vertices;
            let normals = &child.shape.mesh.normals;

            for i in 0..vertices.len() {
                let v = child.transform.transform_point(vertices[i]);
                let n = child.transform.transform_direction(
                    normals.get(i).copied().unwrap_or(glam::Vec3::Y),
                );
                data.extend_from_slice(&[
                    v.x, v.y, v.z, n.x, n.y, n.z, color[0], color[1], color[2],
                ]);
            }
        }
        Ok(data)
    }

    /// Return index data for an artifact as a flat `u32` array, ready to
    /// upload to a WebGPU index buffer. Indices are offset per child shape.
    pub fn get_index_data(&self, name: &str) -> Result<Vec<u32>, JsError> {
        let artifact = self
            .artifacts
            .get(name)
            .ok_or_else(|| JsError::new(&format!("Artifact '{}' not found", name)))?;

        let mut indices = Vec::new();
        let mut vertex_offset = 0u32;
        for child in &artifact.children {
            for &idx in &child.shape.mesh.indices {
                indices.push(idx + vertex_offset);
            }
            vertex_offset += child.shape.mesh.vertices.len() as u32;
        }
        Ok(indices)
    }

    /// Return the current day/night lighting state as JSON.
    ///
    /// ```json
    /// {
    ///   "time": 0.25,
    ///   "sun_direction": [0.7, 0.7, 0.0],
    ///   "sun_color": [1.0, 0.85, 0.7],
    ///   "sun_intensity": 0.7,
    ///   "ambient_color": [0.1, 0.15, 0.3],
    ///   "is_day": true
    /// }
    /// ```
    pub fn get_day_night_state(&self) -> String {
        let s = compute_day_night(self.day_time);
        serde_json::to_string(&serde_json::json!({
            "time": s.time,
            "sun_direction": [s.sun_direction.x, s.sun_direction.y, s.sun_direction.z],
            "sun_color": [s.sun_color.x, s.sun_color.y, s.sun_color.z],
            "sun_intensity": s.sun_intensity,
            "ambient_color": [s.ambient_color.x, s.ambient_color.y, s.ambient_color.z],
            "is_day": s.is_day,
        }))
        .unwrap_or_default()
    }

    /// Advance the world clock by `delta_seconds`.
    pub fn advance_time(&mut self, delta_seconds: f32) {
        self.day_time = particle_core::daynight::advance_time(
            self.day_time,
            delta_seconds,
            self.world_config.sun.day_duration,
        );
    }

    /// Set the time of day directly. `time` is clamped to `[0, 1]`.
    pub fn set_time(&mut self, time: f32) {
        self.day_time = time.clamp(0.0, 1.0);
    }

    /// Return the chunk coordinates that should be loaded for a camera at
    /// `(camera_x, camera_z)` in world space, as a JSON array of `[x, z]` pairs.
    pub fn get_visible_chunks(&self, camera_x: f32, camera_z: f32) -> String {
        let chunks = chunks_in_radius(camera_x, camera_z, &self.world_config.chunks);
        let coords: Vec<[i32; 2]> = chunks.iter().map(|c| [c.x, c.z]).collect();
        serde_json::to_string(&coords).unwrap_or_default()
    }
}

impl Default for ParticleWasmEngine {
    fn default() -> Self {
        Self::new()
    }
}
