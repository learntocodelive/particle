//! Particle NAPI -- napi-rs bindings exposing the Rust engine to Node.js/TypeScript.
//!
//! This crate bridges the TypeScript surface layer to the Rust engine core.
//! All @particle/core TS API calls route through these bindings.
//!
//! The primary export is [`ParticleEngine`], a stateful class that holds the
//! particle registry, shape factory, and created shapes/artifacts in memory.

use std::collections::HashMap;

use napi::bindgen_prelude::*;
use napi_derive::napi;

use particle_core::artifact::Artifact;
use particle_core::factory::ShapeFactory;
use particle_core::material::{Particle, ParticleRegistry};
use particle_core::paint::{paint, PaintOptions};
use particle_core::shape::{Form, PlacedShape, Shape};
use particle_core::types::{Color, Transform};
use particle_core::validate::validate_artifact;

/// Stateful engine exposed to Node.js as a class.
///
/// Holds the particle registry, shape factory, and all created shapes and
/// artifacts in memory. Each method call mutates or queries this state.
#[napi]
pub struct ParticleEngine {
    registry: ParticleRegistry,
    factory: ShapeFactory,
    shapes: HashMap<u64, Shape>,
    artifacts: HashMap<String, Artifact>,
    /// Tracks the next shape ID for shapes created outside the factory
    /// (e.g. CSG results). Starts high to avoid collisions with factory IDs.
    next_derived_id: u64,
}

impl Default for ParticleEngine {
    fn default() -> Self {
        Self {
            registry: ParticleRegistry::new(),
            factory: ShapeFactory::new(),
            shapes: HashMap::new(),
            artifacts: HashMap::new(),
            next_derived_id: 1_000_000,
        }
    }
}

#[napi]
impl ParticleEngine {
    #[napi(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a particle (material) definition.
    ///
    /// All parameters map to fields on `Particle`. `color_hex` should be a CSS
    /// hex color string like `"#FF8800"`.
    #[napi]
    #[allow(clippy::too_many_arguments)]
    pub fn register_particle(
        &mut self,
        name: String,
        color_hex: String,
        weight: f64,
        roughness: f64,
        reflectivity: f64,
        transparency: f64,
        hardness: f64,
    ) -> Result<()> {
        let mut p = Particle::new(&name);
        p.color = Color::from_hex(&color_hex);
        p.weight = weight as f32;
        p.roughness = roughness as f32;
        p.reflectivity = reflectivity as f32;
        p.transparency = transparency as f32;
        p.hardness = hardness as f32;
        self.registry.register(p);
        Ok(())
    }

    /// List all registered particle names.
    #[napi]
    pub fn list_particles(&self) -> Vec<String> {
        self.registry.list()
    }

    /// Create a shape from a particle and a form specification.
    ///
    /// `form_type` is one of: `"box"`, `"cylinder"`, `"sphere"`, `"cone"`,
    /// `"torus"`, `"wedge"`, `"plane"`.
    ///
    /// `params` is a JSON object with form-specific fields (e.g.
    /// `{ "size": [1,1,1] }` for a box, `{ "radius": 0.5 }` for a sphere).
    ///
    /// Returns the shape ID as a number (f64 for JS compatibility).
    #[napi]
    pub fn create_shape(
        &mut self,
        particle_name: String,
        form_type: String,
        params: serde_json::Value,
        segments: Option<u32>,
    ) -> Result<f64> {
        let segments = segments.unwrap_or(16);
        let form = parse_form(&form_type, &params).map_err(Error::from_reason)?;

        let shape = self
            .factory
            .create(&particle_name, form, segments, &self.registry)
            .map_err(Error::from_reason)?;
        let id = shape.id;
        self.shapes.insert(id, shape);
        Ok(id as f64)
    }

    /// Compose placed shapes into a named artifact.
    ///
    /// `placements` is an array of JSON objects, each with:
    /// - `shape_id` (number) -- ID returned from `create_shape`
    /// - `position` ([x, y, z]) -- optional, defaults to [0,0,0]
    /// - `rotation` ([rx, ry, rz]) -- optional Euler angles in degrees
    ///
    /// Returns the artifact name.
    #[napi]
    pub fn compose(
        &mut self,
        name: String,
        placements: Vec<serde_json::Value>,
    ) -> Result<String> {
        let mut children = Vec::new();
        for p in &placements {
            let shape_id = p["shape_id"]
                .as_f64()
                .ok_or_else(|| Error::from_reason("missing shape_id"))?
                as u64;
            let shape = self
                .shapes
                .get(&shape_id)
                .ok_or_else(|| Error::from_reason(format!("shape {shape_id} not found")))?
                .clone();

            let pos = parse_vec3(&p["position"]).unwrap_or(glam::Vec3::ZERO);
            let rot = parse_vec3(&p["rotation"]).unwrap_or(glam::Vec3::ZERO);

            children.push(PlacedShape {
                shape,
                transform: Transform {
                    position: pos,
                    rotation: rot,
                    scale: glam::Vec3::ONE,
                },
            });
        }

        let artifact = Artifact::new(&name, children);
        self.artifacts.insert(name.clone(), artifact);
        Ok(name)
    }

    /// Inspect an artifact and return its metadata as JSON.
    ///
    /// The returned object contains `name`, `dimensions`, `weight`,
    /// `child_count`, `triangle_count`, and `particle_breakdown`.
    #[napi]
    pub fn inspect(&self, artifact_name: String) -> Result<serde_json::Value> {
        let artifact = self
            .artifacts
            .get(&artifact_name)
            .ok_or_else(|| Error::from_reason(format!("artifact '{artifact_name}' not found")))?;
        let info = artifact.inspect(&self.registry);
        Ok(serde_json::json!({
            "name": info.name,
            "dimensions": {
                "x": info.dimensions.x,
                "y": info.dimensions.y,
                "z": info.dimensions.z,
            },
            "weight": info.weight,
            "child_count": info.child_count,
            "triangle_count": info.triangle_count,
            "particle_breakdown": info.particle_breakdown,
        }))
    }

    /// Validate an artifact for structural issues.
    ///
    /// Returns JSON with `valid` (bool), `errors` (string[]), and `warnings`
    /// (string[]).
    #[napi]
    pub fn validate(&self, artifact_name: String) -> Result<serde_json::Value> {
        let artifact = self
            .artifacts
            .get(&artifact_name)
            .ok_or_else(|| Error::from_reason(format!("artifact '{artifact_name}' not found")))?;
        let result = validate_artifact(artifact);
        Ok(serde_json::json!({
            "valid": result.valid,
            "errors": result.errors,
            "warnings": result.warnings,
        }))
    }

    /// Render an artifact preview as a PNG image.
    ///
    /// Returns the PNG bytes as a `Buffer`. `angle` is one of: `"front"`,
    /// `"back"`, `"left"`, `"right"`, `"top"`, `"bottom"`, `"perspective"`
    /// (default).
    #[napi]
    pub fn preview(
        &self,
        artifact_name: String,
        angle: Option<String>,
        width: Option<u32>,
        height: Option<u32>,
    ) -> Result<Buffer> {
        let artifact = self
            .artifacts
            .get(&artifact_name)
            .ok_or_else(|| Error::from_reason(format!("artifact '{artifact_name}' not found")))?;

        let camera_angle = match angle.as_deref() {
            Some("front") => particle_renderer::CameraAngle::Front,
            Some("back") => particle_renderer::CameraAngle::Back,
            Some("left") => particle_renderer::CameraAngle::Left,
            Some("right") => particle_renderer::CameraAngle::Right,
            Some("top") => particle_renderer::CameraAngle::Top,
            Some("bottom") => particle_renderer::CameraAngle::Bottom,
            _ => particle_renderer::CameraAngle::Perspective,
        };

        let options = particle_renderer::PreviewOptions {
            angle: camera_angle,
            width: width.unwrap_or(512),
            height: height.unwrap_or(512),
        };

        let png_bytes = particle_renderer::render_preview(artifact, &self.registry, &options)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        Ok(Buffer::from(png_bytes))
    }

    /// List all artifact names held by the engine.
    #[napi]
    pub fn list_artifacts(&self) -> Vec<String> {
        self.artifacts.keys().cloned().collect()
    }

    /// Apply a material override (paint) to a shape in-place.
    ///
    /// All parameters except `shape_id` are optional; only provided fields
    /// are overridden.
    #[napi]
    pub fn paint_shape(
        &mut self,
        shape_id: f64,
        color_hex: Option<String>,
        roughness: Option<f64>,
        reflectivity: Option<f64>,
        transparency: Option<f64>,
    ) -> Result<()> {
        let id = shape_id as u64;
        let shape = self
            .shapes
            .get_mut(&id)
            .ok_or_else(|| Error::from_reason(format!("shape {id} not found")))?;

        let options = PaintOptions {
            color: color_hex.map(|h| Color::from_hex(&h)),
            roughness: roughness.map(|v| v as f32),
            reflectivity: reflectivity.map(|v| v as f32),
            transparency: transparency.map(|v| v as f32),
            ..Default::default()
        };
        paint(shape, options);
        Ok(())
    }

    /// Boolean subtract (carve): remove the volume of `tool_id` from
    /// `target_id`.
    ///
    /// Creates a new shape with the result and returns its ID. The original
    /// shapes are left unmodified.
    ///
    /// NOTE: The resulting shape inherits the particle name from `target` but
    /// receives a derived ID outside the factory's sequence. This is acceptable
    /// for v1 but should be revisited if factory-level ID uniqueness guarantees
    /// are needed.
    #[napi]
    pub fn carve(&mut self, target_id: f64, tool_id: f64) -> Result<f64> {
        let target = self
            .shapes
            .get(&(target_id as u64))
            .ok_or_else(|| Error::from_reason("target shape not found"))?
            .clone();
        let tool = self
            .shapes
            .get(&(tool_id as u64))
            .ok_or_else(|| Error::from_reason("tool shape not found"))?
            .clone();

        let result_mesh = particle_csg::subtract(&target.mesh, &tool.mesh)
            .map_err(|e| Error::from_reason(e.to_string()))?;

        let id = self.next_derived_id;
        self.next_derived_id += 1;

        let new_shape = Shape {
            id,
            particle_name: target.particle_name.clone(),
            form: target.form.clone(),
            mesh: result_mesh,
            overrides: target.overrides.clone(),
            segments: target.segments,
        };

        self.shapes.insert(id, new_shape);
        Ok(id as f64)
    }

    /// Boolean union: combine two shapes into one.
    ///
    /// Creates a new shape with the merged mesh and returns its ID.
    #[napi]
    pub fn fuse(&mut self, a_id: f64, b_id: f64) -> Result<f64> {
        let a = self
            .shapes
            .get(&(a_id as u64))
            .ok_or_else(|| Error::from_reason("shape a not found"))?
            .clone();
        let b = self
            .shapes
            .get(&(b_id as u64))
            .ok_or_else(|| Error::from_reason("shape b not found"))?
            .clone();

        let result_mesh = particle_csg::union(&a.mesh, &b.mesh)
            .map_err(|e| Error::from_reason(e.to_string()))?;

        let id = self.next_derived_id;
        self.next_derived_id += 1;

        let new_shape = Shape {
            id,
            particle_name: a.particle_name.clone(),
            form: a.form.clone(),
            mesh: result_mesh,
            overrides: Vec::new(),
            segments: a.segments,
        };

        self.shapes.insert(id, new_shape);
        Ok(id as f64)
    }

    /// Boolean intersect: keep only the volume shared by two shapes.
    ///
    /// Creates a new shape with the intersection mesh and returns its ID.
    #[napi]
    pub fn overlap(&mut self, a_id: f64, b_id: f64) -> Result<f64> {
        let a = self
            .shapes
            .get(&(a_id as u64))
            .ok_or_else(|| Error::from_reason("shape a not found"))?
            .clone();
        let b = self
            .shapes
            .get(&(b_id as u64))
            .ok_or_else(|| Error::from_reason("shape b not found"))?
            .clone();

        let result_mesh = particle_csg::intersect(&a.mesh, &b.mesh)
            .map_err(|e| Error::from_reason(e.to_string()))?;

        let id = self.next_derived_id;
        self.next_derived_id += 1;

        let new_shape = Shape {
            id,
            particle_name: a.particle_name.clone(),
            form: a.form.clone(),
            mesh: result_mesh,
            overrides: Vec::new(),
            segments: a.segments,
        };

        self.shapes.insert(id, new_shape);
        Ok(id as f64)
    }
}

// ---------------------------------------------------------------------------
// Helper functions
// ---------------------------------------------------------------------------

/// Parse a [`Form`] from a type string and JSON parameters.
fn parse_form(form_type: &str, params: &serde_json::Value) -> std::result::Result<Form, String> {
    match form_type {
        "box" => {
            let size = parse_vec3_required(&params["size"])?;
            Ok(Form::Box { size })
        }
        "cylinder" => {
            let radius = params["radius"]
                .as_f64()
                .ok_or("missing radius")?
                as f32;
            let height = params["height"]
                .as_f64()
                .ok_or("missing height")?
                as f32;
            Ok(Form::Cylinder { radius, height })
        }
        "sphere" => {
            let radius = params["radius"]
                .as_f64()
                .ok_or("missing radius")?
                as f32;
            Ok(Form::Sphere { radius })
        }
        "cone" => {
            let radius = params["radius"]
                .as_f64()
                .ok_or("missing radius")?
                as f32;
            let height = params["height"]
                .as_f64()
                .ok_or("missing height")?
                as f32;
            Ok(Form::Cone { radius, height })
        }
        "torus" => {
            let radius = params["radius"]
                .as_f64()
                .ok_or("missing radius")?
                as f32;
            let inner_radius = params["inner_radius"]
                .as_f64()
                .ok_or("missing inner_radius")?
                as f32;
            Ok(Form::Torus {
                radius,
                inner_radius,
            })
        }
        "wedge" => {
            let size = parse_vec3_required(&params["size"])?;
            Ok(Form::Wedge { size })
        }
        "plane" => {
            let w = params["width"].as_f64().unwrap_or(1.0) as f32;
            let h = params["height"].as_f64().unwrap_or(1.0) as f32;
            Ok(Form::Plane { size: [w, h] })
        }
        _ => Err(format!("unknown form type: {form_type}")),
    }
}

/// Parse a `[x, y, z]` JSON array into a `glam::Vec3`, returning `None` if
/// the value is not a 3-element numeric array.
fn parse_vec3(val: &serde_json::Value) -> Option<glam::Vec3> {
    let arr = val.as_array()?;
    if arr.len() >= 3 {
        Some(glam::Vec3::new(
            arr[0].as_f64()? as f32,
            arr[1].as_f64()? as f32,
            arr[2].as_f64()? as f32,
        ))
    } else {
        None
    }
}

/// Like [`parse_vec3`] but returns an error instead of `None`.
fn parse_vec3_required(val: &serde_json::Value) -> std::result::Result<glam::Vec3, String> {
    parse_vec3(val).ok_or_else(|| "expected [x, y, z] array".to_string())
}
