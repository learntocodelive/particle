use glam::Vec3;
use particle_core::artifact::Artifact;
use particle_core::factory::ShapeFactory;
use particle_core::material::{Particle, ParticleRegistry};
use particle_core::shape::{Form, PlacedShape};
use particle_core::types::Transform;

#[test]
fn test_transform_point_no_rotation() {
    let t = Transform {
        position: Vec3::new(1.0, 2.0, 3.0),
        rotation: Vec3::ZERO,
        scale: Vec3::ONE,
    };
    let p = t.transform_point(Vec3::new(0.5, 0.5, 0.5));
    assert!((p.x - 1.5).abs() < 1e-5);
    assert!((p.y - 2.5).abs() < 1e-5);
    assert!((p.z - 3.5).abs() < 1e-5);
}

#[test]
fn test_transform_point_90_degree_y_rotation() {
    let t = Transform {
        position: Vec3::ZERO,
        rotation: Vec3::new(0.0, 90.0, 0.0), // 90° around Y
        scale: Vec3::ONE,
    };
    // Point at (1, 0, 0) rotated 90° around Y should go to (0, 0, -1)
    let p = t.transform_point(Vec3::new(1.0, 0.0, 0.0));
    assert!(p.x.abs() < 1e-4, "x={}", p.x);
    assert!(p.y.abs() < 1e-4, "y={}", p.y);
    assert!((p.z - (-1.0)).abs() < 1e-4, "z={}", p.z);
}

#[test]
fn test_transform_direction_preserves_length() {
    let t = Transform {
        position: Vec3::new(100.0, 0.0, 0.0), // position shouldn't affect direction
        rotation: Vec3::new(45.0, 30.0, 0.0),
        scale: Vec3::ONE,
    };
    let d = t.transform_direction(Vec3::Y);
    assert!((d.length() - 1.0).abs() < 1e-4, "length={}", d.length());
}

#[test]
fn test_transform_with_scale() {
    let t = Transform {
        position: Vec3::ZERO,
        rotation: Vec3::ZERO,
        scale: Vec3::new(2.0, 1.0, 1.0),
    };
    let p = t.transform_point(Vec3::new(1.0, 1.0, 1.0));
    assert!((p.x - 2.0).abs() < 1e-5);
    assert!((p.y - 1.0).abs() < 1e-5);
}

#[test]
fn test_rotated_artifact_bounding_box() {
    let mut reg = ParticleRegistry::new();
    reg.register(Particle::new("wood"));
    let mut factory = ShapeFactory::new();

    // Create a 2x0.1x0.5 plank
    let plank = factory
        .create(
            "wood",
            Form::Box {
                size: Vec3::new(2.0, 0.1, 0.5),
            },
            16,
            &reg,
        )
        .unwrap();

    // Place it rotated 90° around Y — should swap X and Z dimensions
    let artifact = Artifact::new(
        "rotated",
        vec![PlacedShape {
            shape: plank,
            transform: Transform {
                position: Vec3::ZERO,
                rotation: Vec3::new(0.0, 90.0, 0.0),
                scale: Vec3::ONE,
            },
        }],
    );

    let bb = artifact.bounding_box();
    let size = bb.size();
    // After 90° Y rotation: original X(2.0) → Z, original Z(0.5) → X
    assert!(
        (size.x - 0.5).abs() < 0.05,
        "x={} (expected ~0.5)",
        size.x
    );
    assert!(
        (size.y - 0.1).abs() < 0.01,
        "y={} (expected ~0.1)",
        size.y
    );
    assert!(
        (size.z - 2.0).abs() < 0.05,
        "z={} (expected ~2.0)",
        size.z
    );
}
