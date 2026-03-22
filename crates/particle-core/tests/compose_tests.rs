use glam::Vec3;
use particle_core::artifact::Artifact;
use particle_core::factory::ShapeFactory;
use particle_core::material::{Particle, ParticleRegistry};
use particle_core::shape::{Form, PlacedShape};
use particle_core::types::Transform;

fn setup() -> (ParticleRegistry, ShapeFactory) {
    let mut reg = ParticleRegistry::new();
    let mut wood = Particle::new("wood");
    wood.weight = 600.0;
    reg.register(wood);
    (reg, ShapeFactory::new())
}

#[test]
fn test_compose_bench() {
    let (reg, mut factory) = setup();
    let seat = factory
        .create(
            "wood",
            Form::Box {
                size: Vec3::new(1.2, 0.04, 0.35),
            },
            16,
            &reg,
        )
        .unwrap();
    let leg = factory
        .create(
            "wood",
            Form::Cylinder {
                radius: 0.025,
                height: 0.41,
            },
            16,
            &reg,
        )
        .unwrap();
    let bench = Artifact::new(
        "bench",
        vec![
            PlacedShape {
                shape: seat,
                transform: Transform {
                    position: Vec3::new(0.0, 0.45, 0.0),
                    ..Default::default()
                },
            },
            PlacedShape {
                shape: leg.clone(),
                transform: Transform {
                    position: Vec3::new(-0.5, 0.205, -0.12),
                    ..Default::default()
                },
            },
            PlacedShape {
                shape: leg.clone(),
                transform: Transform {
                    position: Vec3::new(0.5, 0.205, -0.12),
                    ..Default::default()
                },
            },
            PlacedShape {
                shape: leg.clone(),
                transform: Transform {
                    position: Vec3::new(-0.5, 0.205, 0.12),
                    ..Default::default()
                },
            },
            PlacedShape {
                shape: leg.clone(),
                transform: Transform {
                    position: Vec3::new(0.5, 0.205, 0.12),
                    ..Default::default()
                },
            },
        ],
    );
    assert_eq!(bench.name, "bench");
    assert_eq!(bench.children.len(), 5);
    assert!(bench.triangle_count() > 0);
}

#[test]
fn test_artifact_bounding_box() {
    let (reg, mut factory) = setup();
    let box_shape = factory
        .create(
            "wood",
            Form::Box {
                size: Vec3::new(2.0, 1.0, 1.0),
            },
            16,
            &reg,
        )
        .unwrap();
    let artifact = Artifact::new(
        "test",
        vec![PlacedShape {
            shape: box_shape,
            transform: Transform {
                position: Vec3::new(0.0, 5.0, 0.0),
                ..Default::default()
            },
        }],
    );
    let bb = artifact.bounding_box();
    assert!(
        (bb.center().y - 5.0).abs() < 1e-5,
        "center.y={}",
        bb.center().y
    );
}

#[test]
fn test_artifact_weight() {
    let (reg, mut factory) = setup();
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
    let weight = artifact.weight(|name| reg.density(name));
    assert!((weight - 600.0).abs() < 1.0, "weight={}", weight);
}

#[test]
fn test_compose_artifacts_from_artifacts() {
    let (reg, mut factory) = setup();
    let plank = factory
        .create(
            "wood",
            Form::Box {
                size: Vec3::new(1.0, 0.05, 0.3),
            },
            16,
            &reg,
        )
        .unwrap();
    let bench1 = Artifact::new(
        "bench",
        vec![PlacedShape {
            shape: plank.clone(),
            transform: Transform::default(),
        }],
    );
    let mut park_children = Vec::new();
    for child in &bench1.children {
        let mut placed = child.clone();
        placed.transform.position += Vec3::new(0.0, 0.0, -1.0);
        park_children.push(placed);
    }
    for child in &bench1.children {
        let mut placed = child.clone();
        placed.transform.position += Vec3::new(0.0, 0.0, 1.0);
        park_children.push(placed);
    }
    let park = Artifact::new("park-set", park_children);
    assert_eq!(park.children.len(), 2);
}
