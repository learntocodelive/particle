use serde::{Deserialize, Serialize};
use crate::world::LatLng;

/// A light source placed in a scene.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneLight {
    pub light_type: LightType,
    pub position: [f32; 3],
    pub color: String,
    pub intensity: f32,
    pub radius: Option<f32>,
    pub angle: Option<f32>,
    pub cast_shadow: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum LightType {
    Point,
    Spot,
    Directional,
    Area,
}

/// A placement of an artifact in a scene with local coordinates.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenePlacement {
    pub artifact_name: String,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
}

/// A scene defines a collection of artifact placements at a world location.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene {
    pub name: String,
    /// World anchor point -- local coordinates are relative to this.
    pub anchor: LatLng,
    /// Artifact placements in local coordinates (meters).
    pub placements: Vec<ScenePlacement>,
    /// Additional light sources in the scene.
    pub lights: Vec<SceneLight>,
}

impl Scene {
    pub fn new(name: impl Into<String>, anchor: LatLng) -> Self {
        Self {
            name: name.into(),
            anchor,
            placements: Vec::new(),
            lights: Vec::new(),
        }
    }

    pub fn add_placement(
        &mut self,
        artifact_name: impl Into<String>,
        position: [f32; 3],
        rotation: [f32; 3],
    ) {
        self.placements.push(ScenePlacement {
            artifact_name: artifact_name.into(),
            position,
            rotation,
        });
    }

    pub fn add_light(&mut self, light: SceneLight) {
        self.lights.push(light);
    }
}
