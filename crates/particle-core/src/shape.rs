use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::types::{Aabb, Color, Transform};

/// Geometric form types for creating shapes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Form {
    Box { size: Vec3 },
    Cylinder { radius: f32, height: f32 },
    Sphere { radius: f32 },
    Cone { radius: f32, height: f32 },
    Wedge { size: Vec3 },
    Torus { radius: f32, inner_radius: f32 },
    Plane { size: [f32; 2] },
}

/// A triangle mesh with vertices, normals, UVs, and indices.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Mesh {
    pub vertices: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}

impl Mesh {
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn bounding_box(&self) -> Aabb {
        if self.vertices.is_empty() {
            return Aabb::new(Vec3::ZERO, Vec3::ZERO);
        }
        let mut min = self.vertices[0];
        let mut max = self.vertices[0];
        for v in &self.vertices[1..] {
            min = min.min(*v);
            max = max.max(*v);
        }
        Aabb::new(min, max)
    }
}

/// Material override applied to a region of a shape.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialOverride {
    pub color: Option<Color>,
    pub texture: Option<String>,
    pub roughness: Option<f32>,
    pub reflectivity: Option<f32>,
    pub transparency: Option<f32>,
    pub emissive: Option<Color>,
    pub region: Option<Region>,
}

/// Region selector for paint operations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Region {
    Face(FaceSelector),
    Area {
        face: FaceSelector,
        bounds: [f32; 4], // normalized 0-1: [x1, y1, x2, y2]
    },
    Sphere {
        center: Vec3,
        radius: f32,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum FaceSelector {
    Top,
    Bottom,
    Front,
    Back,
    Left,
    Right,
}

/// A shape is a geometric form made from a particle material.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shape {
    /// Unique identifier for this shape instance.
    pub id: u64,
    /// The particle (material) this shape is made from.
    pub particle_name: String,
    /// The original geometric form.
    pub form: Form,
    /// The generated/sculpted mesh.
    pub mesh: Mesh,
    /// Material overrides (from paint operations).
    pub overrides: Vec<MaterialOverride>,
    /// Number of segments for curved forms (smoothness).
    pub segments: u32,
}

/// A shape positioned within a composition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlacedShape {
    pub shape: Shape,
    pub transform: Transform,
}
