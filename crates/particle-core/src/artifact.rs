use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::material::ParticleRegistry;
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

/// A snapshot of an artifact's structural and material metadata, produced by
/// [`Artifact::inspect`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactInfo {
    /// Name of the artifact.
    pub name: String,
    /// Axis-aligned dimensions (width, height, depth) in metres.
    pub dimensions: glam::Vec3,
    /// Total mass in kg, computed from material density × volume.
    pub weight: f32,
    /// Fraction of total volume contributed by each particle, 0–100 %.
    pub particle_breakdown: HashMap<String, f32>,
    /// Number of immediate child shapes.
    pub child_count: usize,
    /// Total triangle count across all children.
    pub triangle_count: usize,
    /// World-space axis-aligned bounding box.
    pub bounding_box: Aabb,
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
            // Transform each vertex individually so rotation and scale are
            // accounted for — an AABB corner transform would be incorrect for
            // rotated shapes.
            for v in &child.shape.mesh.vertices {
                let transformed = child.transform.transform_point(*v);
                min = min.min(transformed);
                max = max.max(transformed);
            }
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

    /// Return a rich metadata snapshot of this artifact.
    ///
    /// `registry` is used to look up material density for the weight
    /// calculation and particle breakdown percentages.
    pub fn inspect(&self, registry: &ParticleRegistry) -> ArtifactInfo {
        let bb = self.bounding_box();
        let dimensions = bb.size();
        let weight = self.weight(|name| registry.density(name));

        let mut volumes: HashMap<String, f32> = HashMap::new();
        let mut total_volume = 0.0_f32;
        for child in &self.children {
            let vol = child.shape.mesh.bounding_box().volume();
            *volumes.entry(child.shape.particle_name.clone()).or_default() += vol;
            total_volume += vol;
        }
        let particle_breakdown: HashMap<String, f32> = if total_volume > 0.0 {
            volumes
                .into_iter()
                .map(|(k, v)| (k, v / total_volume * 100.0))
                .collect()
        } else {
            HashMap::new()
        };

        ArtifactInfo {
            name: self.name.clone(),
            dimensions,
            weight,
            particle_breakdown,
            child_count: self.children.len(),
            triangle_count: self.triangle_count(),
            bounding_box: bb,
        }
    }
}
