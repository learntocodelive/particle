use crate::material::ParticleRegistry;
use crate::mesh_gen::generate_mesh;
use crate::shape::{Form, Shape};

/// Factory for creating [`Shape`] instances with auto-assigned unique IDs.
///
/// # Examples
///
/// ```
/// use glam::Vec3;
/// use particle_core::factory::ShapeFactory;
/// use particle_core::material::{Particle, ParticleRegistry};
/// use particle_core::shape::Form;
///
/// let mut reg = ParticleRegistry::new();
/// reg.register(Particle::new("wood"));
///
/// let mut factory = ShapeFactory::new();
/// let shape = factory.create("wood", Form::Box { size: Vec3::ONE }, 16, &reg).unwrap();
/// assert_eq!(shape.id, 1);
/// assert_eq!(shape.particle_name, "wood");
/// ```
pub struct ShapeFactory {
    next_id: u64,
}

impl ShapeFactory {
    pub fn new() -> Self {
        Self { next_id: 1 }
    }

    /// Create a new [`Shape`] from the given form and particle name.
    ///
    /// Returns `Err` if `particle_name` is not registered in `registry`.
    pub fn create(
        &mut self,
        particle_name: &str,
        form: Form,
        segments: u32,
        registry: &ParticleRegistry,
    ) -> Result<Shape, String> {
        if registry.get(particle_name).is_none() {
            return Err(format!("Unknown particle: {}", particle_name));
        }
        let mesh = generate_mesh(&form, segments);
        let id = self.next_id;
        self.next_id += 1;
        Ok(Shape {
            id,
            particle_name: particle_name.to_string(),
            form,
            mesh,
            overrides: Vec::new(),
            segments,
        })
    }
}

impl Default for ShapeFactory {
    fn default() -> Self {
        Self::new()
    }
}
