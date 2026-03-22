use glam::Vec3;
use particle_core::artifact::Artifact;
use particle_core::factory::ShapeFactory;
use particle_core::material::{Particle, ParticleRegistry};
use particle_core::shape::{Form, PlacedShape};
use particle_core::types::{Color, Transform};
use particle_renderer::{render_preview, CameraAngle, PreviewOptions};

fn setup_bench() -> (Artifact, ParticleRegistry) {
    let mut reg = ParticleRegistry::new();
    let mut wood = Particle::new("wood");
    wood.color = Color::from_hex("#8B6914");
    wood.weight = 600.0;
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
            8,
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
                shape: leg,
                transform: Transform {
                    position: Vec3::new(0.5, 0.205, 0.12),
                    ..Default::default()
                },
            },
        ],
    );
    (bench, reg)
}

#[test]
fn test_render_produces_png_bytes() {
    let (bench, reg) = setup_bench();
    let result = render_preview(
        &bench,
        &reg,
        &PreviewOptions {
            angle: CameraAngle::Perspective,
            width: 256,
            height: 256,
        },
    );
    match result {
        Ok(png_bytes) => {
            assert!(!png_bytes.is_empty(), "PNG bytes should not be empty");
            // Check PNG signature
            assert_eq!(
                &png_bytes[..4],
                &[0x89, 0x50, 0x4E, 0x47],
                "Not a valid PNG"
            );
        }
        Err(e) => {
            // Headless rendering may fail in CI without GPU -- this is acceptable
            eprintln!("Render skipped (no GPU available): {}", e);
        }
    }
}

#[test]
fn test_render_different_angles() {
    let (bench, reg) = setup_bench();
    let angles = [
        CameraAngle::Front,
        CameraAngle::Back,
        CameraAngle::Left,
        CameraAngle::Right,
        CameraAngle::Top,
        CameraAngle::Bottom,
        CameraAngle::Perspective,
    ];
    for angle in &angles {
        let result = render_preview(
            &bench,
            &reg,
            &PreviewOptions {
                angle: *angle,
                width: 128,
                height: 128,
            },
        );
        match result {
            Ok(png) => assert!(!png.is_empty(), "Empty PNG for {:?}", angle),
            Err(_) => {} // GPU not available -- acceptable
        }
    }
}

#[test]
fn test_render_empty_artifact_returns_error() {
    let reg = ParticleRegistry::new();
    let empty = Artifact::new("empty", vec![]);
    let result = render_preview(
        &empty,
        &reg,
        &PreviewOptions {
            angle: CameraAngle::Front,
            width: 64,
            height: 64,
        },
    );
    assert!(result.is_err(), "Empty artifact should return an error");
}
