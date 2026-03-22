use crate::shape::{MaterialOverride, Region, Shape};
use crate::types::Color;

/// Options for a paint operation applied to a shape.
#[derive(Debug, Clone, Default)]
pub struct PaintOptions {
    pub color: Option<Color>,
    pub texture: Option<String>,
    pub roughness: Option<f32>,
    pub reflectivity: Option<f32>,
    pub transparency: Option<f32>,
    pub emissive: Option<Color>,
    pub region: Option<Region>,
}

/// Apply a material override to `shape`, optionally scoped to a [`Region`].
///
/// Multiple calls accumulate overrides; later entries take precedence when
/// the renderer resolves the final material for each surface point.
///
/// # Examples
///
/// ```
/// use glam::Vec3;
/// use particle_core::factory::ShapeFactory;
/// use particle_core::material::{Particle, ParticleRegistry};
/// use particle_core::shape::Form;
/// use particle_core::paint::{paint, PaintOptions};
/// use particle_core::types::Color;
///
/// let mut reg = ParticleRegistry::new();
/// reg.register(Particle::new("wood"));
/// let mut factory = ShapeFactory::new();
/// let mut shape = factory.create("wood", Form::Box { size: Vec3::ONE }, 16, &reg).unwrap();
///
/// paint(&mut shape, PaintOptions { color: Some(Color::from_hex("#FF0000")), ..Default::default() });
/// assert_eq!(shape.overrides.len(), 1);
/// ```
pub fn paint(shape: &mut Shape, options: PaintOptions) {
    shape.overrides.push(MaterialOverride {
        color: options.color,
        texture: options.texture,
        roughness: options.roughness,
        reflectivity: options.reflectivity,
        transparency: options.transparency,
        emissive: options.emissive,
        region: options.region,
    });
}
