use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::types::Color;

/// A particle defines a material — its visual and physical properties.
/// Particles are the atomic building blocks of the Particle framework.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Particle {
    /// Unique identifier (e.g., "wood", "metal").
    pub name: String,
    /// Base color.
    pub color: Color,
    /// Optional texture reference (e.g., "grain-oak").
    pub texture: Option<String>,
    /// Density in kg/m³ (wood ~600, metal ~7800, sand ~1600).
    pub weight: f32,
    /// 0 (mirror smooth) to 1 (fully rough).
    pub roughness: f32,
    /// 0 (matte) to 1 (perfect mirror).
    pub reflectivity: f32,
    /// 0 (opaque) to 1 (fully transparent).
    pub transparency: f32,
    /// Self-illumination color (for screens, lights, etc.).
    pub emissive: Option<Color>,
    /// 0 (soft/clay) to 1 (diamond). Affects carve behavior.
    pub hardness: f32,
}

impl Particle {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            color: Color::rgb(0.5, 0.5, 0.5),
            texture: None,
            weight: 1000.0,
            roughness: 0.5,
            reflectivity: 0.0,
            transparency: 0.0,
            emissive: None,
            hardness: 0.5,
        }
    }
}

/// A registry for managing named [`Particle`] definitions.
///
/// # Examples
///
/// ```
/// use particle_core::material::{Particle, ParticleRegistry};
///
/// let mut reg = ParticleRegistry::new();
/// reg.register(Particle::new("wood"));
/// assert!(reg.get("wood").is_some());
/// ```
#[derive(Debug, Clone, Default)]
pub struct ParticleRegistry {
    particles: HashMap<String, Particle>,
}

impl ParticleRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a particle, replacing any existing entry with the same name.
    pub fn register(&mut self, particle: Particle) {
        self.particles.insert(particle.name.clone(), particle);
    }

    /// Look up a particle by name.
    pub fn get(&self, name: &str) -> Option<&Particle> {
        self.particles.get(name)
    }

    /// Return all registered particle names (order is unspecified).
    pub fn list(&self) -> Vec<String> {
        self.particles.keys().cloned().collect()
    }

    /// Return the `weight` field of the named particle, or `0.0` if not found.
    pub fn density(&self, name: &str) -> f32 {
        self.particles.get(name).map_or(0.0, |p| p.weight)
    }
}
