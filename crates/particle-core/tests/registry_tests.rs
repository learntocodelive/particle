use particle_core::material::{Particle, ParticleRegistry};
use particle_core::types::Color;

#[test]
fn test_register_and_get_particle() {
    let mut reg = ParticleRegistry::new();
    let wood = Particle {
        name: "wood".into(),
        color: Color::from_hex("#8B6914"),
        texture: Some("grain-oak".into()),
        weight: 600.0,
        roughness: 0.7,
        reflectivity: 0.1,
        transparency: 0.0,
        emissive: None,
        hardness: 0.4,
    };
    reg.register(wood);
    let p = reg.get("wood").unwrap();
    assert_eq!(p.name, "wood");
    assert!((p.weight - 600.0).abs() < 1e-5);
}

#[test]
fn test_get_nonexistent_returns_none() {
    let reg = ParticleRegistry::new();
    assert!(reg.get("unobtainium").is_none());
}

#[test]
fn test_list_particles() {
    let mut reg = ParticleRegistry::new();
    reg.register(Particle::new("wood"));
    reg.register(Particle::new("metal"));
    let names = reg.list();
    assert_eq!(names.len(), 2);
    assert!(names.contains(&"wood".to_string()));
    assert!(names.contains(&"metal".to_string()));
}

#[test]
fn test_density_lookup() {
    let mut reg = ParticleRegistry::new();
    let mut wood = Particle::new("wood");
    wood.weight = 600.0;
    reg.register(wood);
    assert!((reg.density("wood") - 600.0).abs() < 1e-5);
    assert!((reg.density("unknown") - 0.0).abs() < 1e-5);
}
