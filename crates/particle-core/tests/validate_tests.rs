use glam::Vec3;
use particle_core::artifact::Artifact;
use particle_core::factory::ShapeFactory;
use particle_core::material::{Particle, ParticleRegistry};
use particle_core::shape::{Form, PlacedShape};
use particle_core::types::Transform;
use particle_core::validate::validate_artifact;

fn setup() -> (ParticleRegistry, ShapeFactory) {
    let mut reg = ParticleRegistry::new();
    reg.register(Particle::new("wood"));
    (reg, ShapeFactory::new())
}

#[test]
fn test_no_overlap_passes() {
    let (reg, mut factory) = setup();
    let box1 = factory
        .create("wood", Form::Box { size: Vec3::ONE }, 16, &reg)
        .unwrap();
    let box2 = factory
        .create("wood", Form::Box { size: Vec3::ONE }, 16, &reg)
        .unwrap();
    let artifact = Artifact::new(
        "spaced",
        vec![
            PlacedShape {
                shape: box1,
                transform: Transform {
                    position: Vec3::new(-2.0, 0.0, 0.0),
                    ..Default::default()
                },
            },
            PlacedShape {
                shape: box2,
                transform: Transform {
                    position: Vec3::new(2.0, 0.0, 0.0),
                    ..Default::default()
                },
            },
        ],
    );
    let result = validate_artifact(&artifact);
    assert!(
        result.errors.is_empty(),
        "Expected no errors: {:?}",
        result.errors
    );
}

#[test]
fn test_overlap_detected() {
    let (reg, mut factory) = setup();
    let box1 = factory
        .create("wood", Form::Box { size: Vec3::ONE }, 16, &reg)
        .unwrap();
    let box2 = factory
        .create("wood", Form::Box { size: Vec3::ONE }, 16, &reg)
        .unwrap();
    let artifact = Artifact::new(
        "overlap",
        vec![
            PlacedShape {
                shape: box1,
                transform: Transform::default(),
            },
            PlacedShape {
                shape: box2,
                transform: Transform {
                    position: Vec3::new(0.5, 0.0, 0.0),
                    ..Default::default()
                },
            },
        ],
    );
    let result = validate_artifact(&artifact);
    assert!(!result.errors.is_empty(), "Expected overlap error");
    assert!(result.errors.iter().any(|e| e.contains("overlap")));
}

#[test]
fn test_floating_object_warning() {
    let (reg, mut factory) = setup();
    let box1 = factory
        .create("wood", Form::Box { size: Vec3::ONE }, 16, &reg)
        .unwrap();
    let artifact = Artifact::new(
        "floating",
        vec![PlacedShape {
            shape: box1,
            transform: Transform {
                position: Vec3::new(0.0, 10.0, 0.0),
                ..Default::default()
            },
        }],
    );
    let result = validate_artifact(&artifact);
    assert!(
        !result.warnings.is_empty(),
        "Expected floating warning"
    );
}

#[test]
fn test_grounded_object_no_warning() {
    let (reg, mut factory) = setup();
    let box1 = factory
        .create("wood", Form::Box { size: Vec3::ONE }, 16, &reg)
        .unwrap();
    let artifact = Artifact::new(
        "grounded",
        vec![PlacedShape {
            shape: box1,
            transform: Transform {
                position: Vec3::new(0.0, 0.5, 0.0),
                ..Default::default()
            },
        }],
    );
    let result = validate_artifact(&artifact);
    assert!(
        result.warnings.is_empty(),
        "Expected no warnings: {:?}",
        result.warnings
    );
}
