use glam::Vec3;
use particle_core::factory::ShapeFactory;
use particle_core::material::{Particle, ParticleRegistry};
use particle_core::paint::{paint, PaintOptions};
use particle_core::shape::{FaceSelector, Form, Region};
use particle_core::types::Color;

fn setup() -> (ParticleRegistry, ShapeFactory) {
    let mut reg = ParticleRegistry::new();
    reg.register(Particle::new("wood"));
    (reg, ShapeFactory::new())
}

#[test]
fn test_paint_whole_shape_color() {
    let (reg, mut factory) = setup();
    let mut shape = factory
        .create("wood", Form::Box { size: Vec3::ONE }, 16, &reg)
        .unwrap();
    paint(
        &mut shape,
        PaintOptions {
            color: Some(Color::from_hex("#FF0000")),
            ..Default::default()
        },
    );
    assert_eq!(shape.overrides.len(), 1);
    assert!(shape.overrides[0].color.is_some());
    assert!(shape.overrides[0].region.is_none());
}

#[test]
fn test_paint_preserves_existing_overrides() {
    let (reg, mut factory) = setup();
    let mut shape = factory
        .create("wood", Form::Box { size: Vec3::ONE }, 16, &reg)
        .unwrap();
    paint(
        &mut shape,
        PaintOptions {
            color: Some(Color::from_hex("#FF0000")),
            ..Default::default()
        },
    );
    paint(
        &mut shape,
        PaintOptions {
            color: Some(Color::from_hex("#00FF00")),
            ..Default::default()
        },
    );
    assert_eq!(shape.overrides.len(), 2);
}

#[test]
fn test_paint_with_face_region() {
    let (reg, mut factory) = setup();
    let mut shape = factory
        .create("wood", Form::Box { size: Vec3::ONE }, 16, &reg)
        .unwrap();
    paint(
        &mut shape,
        PaintOptions {
            color: Some(Color::from_hex("#0000FF")),
            region: Some(Region::Face(FaceSelector::Top)),
            ..Default::default()
        },
    );
    assert_eq!(shape.overrides.len(), 1);
    assert!(shape.overrides[0].region.is_some());
}
