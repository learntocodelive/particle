use glam::Vec3;
use particle_core::artifact::Artifact;
use particle_core::factory::ShapeFactory;
use particle_core::material::{Particle, ParticleRegistry};
use particle_core::shape::{Form, PlacedShape};
use particle_core::types::Transform;

#[test]
fn test_inspect_returns_metadata() {
    let mut reg = ParticleRegistry::new();
    let mut wood = Particle::new("wood");
    wood.weight = 600.0;
    reg.register(wood);
    let mut factory = ShapeFactory::new();
    let cube = factory
        .create(
            "wood",
            Form::Box {
                size: Vec3::new(1.0, 1.0, 1.0),
            },
            16,
            &reg,
        )
        .unwrap();
    let artifact = Artifact::new(
        "cube",
        vec![PlacedShape {
            shape: cube,
            transform: Transform::default(),
        }],
    );
    let info = artifact.inspect(&reg);
    assert_eq!(info.name, "cube");
    assert!(
        (info.dimensions.x - 1.0).abs() < 1e-5,
        "dimensions.x={}",
        info.dimensions.x
    );
    assert!(
        (info.dimensions.y - 1.0).abs() < 1e-5,
        "dimensions.y={}",
        info.dimensions.y
    );
    assert!(
        (info.dimensions.z - 1.0).abs() < 1e-5,
        "dimensions.z={}",
        info.dimensions.z
    );
    assert!(
        (info.weight - 600.0).abs() < 1.0,
        "weight={}",
        info.weight
    );
    assert_eq!(info.child_count, 1);
    assert!(info.triangle_count > 0);
    assert!(info.particle_breakdown.contains_key("wood"));
}
