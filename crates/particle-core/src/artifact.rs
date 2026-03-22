use serde::{Deserialize, Serialize};

use crate::shape::PlacedShape;
use crate::types::Aabb;

/// An artifact is a composed 3D object built from placed shapes.
/// Artifacts are the primary building blocks that agents create and compose.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    /// Unique name for this artifact.
    pub name: String,
    /// Category for organization (e.g., "furniture", "structure").
    pub category: Option<String>,
    /// The placed shapes that make up this artifact.
    pub children: Vec<PlacedShape>,
}

impl Artifact {
    pub fn new(name: impl Into<String>, children: Vec<PlacedShape>) -> Self {
        Self {
            name: name.into(),
            category: None,
            children,
        }
    }

    /// Calculate the bounding box encompassing all children.
    pub fn bounding_box(&self) -> Aabb {
        if self.children.is_empty() {
            return Aabb::new(glam::Vec3::ZERO, glam::Vec3::ZERO);
        }

        let mut min = glam::Vec3::splat(f32::MAX);
        let mut max = glam::Vec3::splat(f32::MIN);

        for child in &self.children {
            let child_bb = child.shape.mesh.bounding_box();
            let offset = child.transform.position;
            min = min.min(child_bb.min + offset);
            max = max.max(child_bb.max + offset);
        }

        Aabb::new(min, max)
    }

    /// Calculate total weight in kg based on volume and material density.
    pub fn weight(&self, density_lookup: impl Fn(&str) -> f32) -> f32 {
        self.children
            .iter()
            .map(|child| {
                let bb = child.shape.mesh.bounding_box();
                let volume = bb.volume();
                let density = density_lookup(&child.shape.particle_name);
                volume * density
            })
            .sum()
    }

    /// Number of total triangles across all children.
    pub fn triangle_count(&self) -> usize {
        self.children
            .iter()
            .map(|c| c.shape.mesh.triangle_count())
            .sum()
    }
}
