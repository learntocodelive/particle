use glam::Vec3;
use particle_core::factory::ShapeFactory;
use particle_core::material::{Particle, ParticleRegistry};
use particle_core::shape::Form;

fn test_registry() -> ParticleRegistry {
    let mut reg = ParticleRegistry::new();
    let mut wood = Particle::new("wood");
    wood.weight = 600.0;
    reg.register(wood);
    reg
}

#[test]
fn test_create_shape_generates_mesh() {
    let reg = test_registry();
    let mut factory = ShapeFactory::new();
    let shape = factory
        .create("wood", Form::Box { size: Vec3::new(1.0, 1.0, 1.0) }, 16, &reg)
        .unwrap();
    assert_eq!(shape.particle_name, "wood");
    assert_eq!(shape.mesh.vertices.len(), 24);
}

#[test]
fn test_shape_ids_are_unique() {
    let reg = test_registry();
    let mut factory = ShapeFactory::new();
    let s1 = factory
        .create("wood", Form::Box { size: Vec3::ONE }, 16, &reg)
        .unwrap();
    let s2 = factory
        .create("wood", Form::Sphere { radius: 1.0 }, 16, &reg)
        .unwrap();
    assert_ne!(s1.id, s2.id);
}

#[test]
fn test_create_with_unknown_particle_fails() {
    let reg = ParticleRegistry::new();
    let mut factory = ShapeFactory::new();
    let result = factory.create("unobtainium", Form::Box { size: Vec3::ONE }, 16, &reg);
    assert!(result.is_err());
}
