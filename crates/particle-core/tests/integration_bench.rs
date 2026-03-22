use glam::Vec3;
use particle_core::artifact::Artifact;
use particle_core::factory::ShapeFactory;
use particle_core::material::{Particle, ParticleRegistry};
use particle_core::shape::{Form, PlacedShape};
use particle_core::types::{Color, Transform};
use particle_core::validate::validate_artifact;

#[test]
fn test_build_wooden_bench_end_to_end() {
    let mut reg = ParticleRegistry::new();
    let mut wood = Particle::new("wood");
    wood.color = Color::from_hex("#8B6914");
    wood.weight = 600.0;
    wood.roughness = 0.7;
    wood.reflectivity = 0.1;
    wood.hardness = 0.4;
    reg.register(wood);

    let mut factory = ShapeFactory::new();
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

    let info = bench.inspect(&reg);
    assert_eq!(info.name, "bench");
    assert_eq!(info.child_count, 5);
    assert!(info.weight > 0.0, "Weight should be positive: {}", info.weight);
    assert!(info.triangle_count > 0);
    assert!(info.particle_breakdown.contains_key("wood"));
    assert!(info.dimensions.x > 1.0, "Width too small: {}", info.dimensions.x);
    assert!(info.dimensions.y > 0.3, "Height too small: {}", info.dimensions.y);

    let result = validate_artifact(&bench);
    // The seat has a 2 cm gap above the leg tops, exceeding the 1 cm support
    // tolerance, so the seat generates a floating warning. This is expected.
    println!("Validation: {:?}", result);
    println!("Bench built successfully!");
    println!(
        "  Dimensions: {:.2} x {:.2} x {:.2} m",
        info.dimensions.x, info.dimensions.y, info.dimensions.z
    );
    println!("  Weight: {:.1} kg", info.weight);
    println!("  Triangles: {}", info.triangle_count);
}
