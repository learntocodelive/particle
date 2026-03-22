use glam::Vec3;
use particle_baker::{bake_artifact, bake_texture, generate_uvs, merge_artifact_meshes};
use particle_core::artifact::Artifact;
use particle_core::factory::ShapeFactory;
use particle_core::material::{Particle, ParticleRegistry};
use particle_core::shape::{Form, PlacedShape};
use particle_core::types::{Color, Transform};

fn setup() -> (Artifact, ParticleRegistry) {
    let mut reg = ParticleRegistry::new();
    let mut wood = Particle::new("wood");
    wood.color = Color::from_hex("#8B6914");
    wood.weight = 600.0;
    reg.register(wood);

    let mut factory = ShapeFactory::new();
    let box1 = factory
        .create("wood", Form::Box { size: Vec3::ONE }, 16, &reg)
        .unwrap();
    let box2 = factory
        .create("wood", Form::Box { size: Vec3::ONE }, 16, &reg)
        .unwrap();

    let artifact = Artifact::new(
        "test",
        vec![
            PlacedShape {
                shape: box1,
                transform: Transform {
                    position: Vec3::new(-1.0, 0.0, 0.0),
                    ..Default::default()
                },
            },
            PlacedShape {
                shape: box2,
                transform: Transform {
                    position: Vec3::new(1.0, 0.0, 0.0),
                    ..Default::default()
                },
            },
        ],
    );
    (artifact, reg)
}

#[test]
fn test_merge_combines_meshes() {
    let (artifact, _) = setup();
    let merged = merge_artifact_meshes(&artifact);
    // Two boxes, each 24 vertices = 48 total
    assert_eq!(merged.vertices.len(), 48);
    assert_eq!(merged.indices.len(), 72); // 36 * 2
}

#[test]
fn test_merge_applies_position_offset() {
    let (artifact, _) = setup();
    let merged = merge_artifact_meshes(&artifact);
    let bb = merged.bounding_box();
    // Two unit boxes at x=-1 and x=1: total width = 3 (from -1.5 to 1.5)
    assert!(
        (bb.size().x - 3.0).abs() < 0.01,
        "width={}",
        bb.size().x
    );
}

#[test]
fn test_generate_uvs_normalized() {
    let (artifact, _) = setup();
    let mut merged = merge_artifact_meshes(&artifact);
    generate_uvs(&mut merged);
    assert_eq!(merged.uvs.len(), merged.vertices.len());
    for uv in &merged.uvs {
        assert!(uv[0] >= -0.01 && uv[0] <= 1.01, "u={}", uv[0]);
        assert!(uv[1] >= -0.01 && uv[1] <= 1.01, "v={}", uv[1]);
    }
}

#[test]
fn test_bake_texture_correct_size() {
    let (artifact, reg) = setup();
    let (data, w, h) = bake_texture(&artifact, &reg, 256);
    assert_eq!(w, 256);
    assert_eq!(h, 256);
    assert_eq!(data.len(), (256 * 256 * 4) as usize);
}

#[test]
fn test_bake_texture_has_color() {
    let (artifact, reg) = setup();
    let (data, _, _) = bake_texture(&artifact, &reg, 64);
    // Check that not all pixels are white (the default)
    let non_white = data
        .chunks(4)
        .any(|px| px[0] != 255 || px[1] != 255 || px[2] != 255);
    assert!(non_white, "Texture should contain baked material colors");
}

#[test]
fn test_bake_artifact_full_pipeline() {
    let (artifact, reg) = setup();
    let baked = bake_artifact(&artifact, &reg, 128);
    assert!(!baked.mesh.vertices.is_empty());
    assert!(!baked.mesh.uvs.is_empty());
    assert_eq!(baked.mesh.uvs.len(), baked.mesh.vertices.len());
    assert_eq!(baked.texture_width, 128);
    assert!(!baked.texture_data.is_empty());
}
