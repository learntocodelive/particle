use particle_core::chunk::{assign_chunks, chunks_in_radius, position_to_chunk, ChunkCoord};
use particle_core::coordinates::{distance, is_within_land_area, local_to_world, world_to_local};
use particle_core::daynight::{advance_time, compute_day_night};
use particle_core::scene::Scene;
use particle_core::types::WorldPosition;
use particle_core::world::{LatLng, WorldConfig};

#[test]
fn test_world_config_defaults() {
    let config = WorldConfig::earth_default("test");
    assert_eq!(config.name, "test");
    assert!((config.gravity - 9.81).abs() < 0.01);
    assert!(config.max_artifact_dimension() > 30.0); // ~40km for Earth
}

#[test]
fn test_coordinate_round_trip() {
    let reference = WorldPosition {
        lat: 40.7128,
        lng: -74.0060,
        height: 0.0,
    };
    let point = WorldPosition {
        lat: 40.7130,
        lng: -74.0055,
        height: 5.0,
    };
    let config = WorldConfig::earth_default("test");

    let local = world_to_local(&point, &reference, config.globe.radius);
    let back = local_to_world(&local, &reference, config.globe.radius);

    assert!(
        (back.lat - point.lat).abs() < 1e-6,
        "lat: {} vs {}",
        back.lat,
        point.lat
    );
    assert!(
        (back.lng - point.lng).abs() < 1e-6,
        "lng: {} vs {}",
        back.lng,
        point.lng
    );
    assert!((back.height - point.height).abs() < 0.01);
}

#[test]
fn test_coordinate_local_at_reference_is_origin() {
    let reference = WorldPosition {
        lat: 0.0,
        lng: 0.0,
        height: 0.0,
    };
    let local = world_to_local(&reference, &reference, 6_371_000.0);
    assert!(local.x.abs() < 1e-6);
    assert!(local.y.abs() < 1e-6);
    assert!(local.z.abs() < 1e-6);
}

#[test]
fn test_distance_same_point_is_zero() {
    let pos = WorldPosition {
        lat: 40.0,
        lng: -74.0,
        height: 0.0,
    };
    assert!(distance(&pos, &pos, 6_371_000.0) < 0.01);
}

#[test]
fn test_distance_known_points() {
    // NYC to LA is approximately 3,944 km
    let nyc = WorldPosition {
        lat: 40.7128,
        lng: -74.0060,
        height: 0.0,
    };
    let la = WorldPosition {
        lat: 34.0522,
        lng: -118.2437,
        height: 0.0,
    };
    let dist = distance(&nyc, &la, 6_371_000.0);
    let km = dist / 1000.0;
    assert!(km > 3900.0 && km < 4000.0, "NYC-LA distance: {} km", km);
}

#[test]
fn test_within_land_area() {
    let config = WorldConfig::earth_default("test");
    let center = WorldPosition {
        lat: 0.0,
        lng: 0.0,
        height: 0.0,
    };
    assert!(is_within_land_area(&center, &config));

    let far = WorldPosition {
        lat: 10.0,
        lng: 10.0,
        height: 0.0,
    };
    assert!(!is_within_land_area(&far, &config));
}

#[test]
fn test_daynight_noon() {
    let state = compute_day_night(0.5); // noon
    assert!(state.is_day);
    assert!(
        state.sun_intensity > 0.8,
        "intensity={}",
        state.sun_intensity
    );
    assert!(state.sun_direction.y > 0.5);
}

#[test]
fn test_daynight_midnight() {
    let state = compute_day_night(0.0); // midnight
    assert!(!state.is_day);
    assert!(state.sun_intensity < 0.01);
}

#[test]
fn test_daynight_advance() {
    let t = advance_time(0.0, 720.0, 1440.0); // advance half a day
    assert!((t - 0.5).abs() < 0.01, "t={}", t);
}

#[test]
fn test_chunk_assignment() {
    let coord = position_to_chunk(150.0, 250.0, 100.0);
    assert_eq!(coord.x, 1);
    assert_eq!(coord.z, 2);
}

#[test]
fn test_chunk_negative_coords() {
    let coord = position_to_chunk(-50.0, -150.0, 100.0);
    assert_eq!(coord.x, -1);
    assert_eq!(coord.z, -2);
}

#[test]
fn test_chunks_in_radius() {
    let config = particle_core::world::ChunkConfig {
        size: 100.0,
        load_radius: 150.0,
        lod_levels: 3,
    };
    let chunks = chunks_in_radius(0.0, 0.0, &config);
    assert!(!chunks.is_empty());
    // Center chunk should be included
    assert!(chunks.contains(&ChunkCoord { x: 0, z: 0 }));
}

#[test]
fn test_scene_placement_to_chunks() {
    let mut scene = Scene::new("test", LatLng { lat: 0.0, lng: 0.0 });
    scene.add_placement("bench", [50.0, 0.0, 50.0], [0.0, 0.0, 0.0]);
    scene.add_placement("table", [150.0, 0.0, 50.0], [0.0, 0.0, 0.0]);

    let config = particle_core::world::ChunkConfig {
        size: 100.0,
        load_radius: 500.0,
        lod_levels: 3,
    };
    let chunks = assign_chunks(&scene, &config);

    // Two placements in different chunks
    assert!(chunks.len() >= 1, "Should have at least 1 chunk group");
    let total_placements: usize = chunks.iter().map(|(_, v)| v.len()).sum();
    assert_eq!(total_placements, 2);
}
