use crate::scene::{Scene, ScenePlacement};
use crate::world::ChunkConfig;

/// A chunk coordinate in the world grid.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct ChunkCoord {
    pub x: i32,
    pub z: i32,
}

/// Determine which chunk a local position belongs to.
pub fn position_to_chunk(x: f32, z: f32, chunk_size: f32) -> ChunkCoord {
    ChunkCoord {
        x: (x / chunk_size).floor() as i32,
        z: (z / chunk_size).floor() as i32,
    }
}

/// Assign all placements in a scene to their respective chunks.
pub fn assign_chunks<'a>(
    scene: &'a Scene,
    chunk_config: &ChunkConfig,
) -> Vec<(ChunkCoord, Vec<&'a ScenePlacement>)> {
    let mut map: std::collections::HashMap<ChunkCoord, Vec<&ScenePlacement>> =
        std::collections::HashMap::new();

    for placement in &scene.placements {
        let coord =
            position_to_chunk(placement.position[0], placement.position[2], chunk_config.size);
        map.entry(coord).or_default().push(placement);
    }

    map.into_iter().collect()
}

/// Get all chunk coordinates within a load radius from a camera position.
pub fn chunks_in_radius(camera_x: f32, camera_z: f32, config: &ChunkConfig) -> Vec<ChunkCoord> {
    let center = position_to_chunk(camera_x, camera_z, config.size);
    let radius_in_chunks = (config.load_radius / config.size).ceil() as i32;
    let mut result = Vec::new();

    for dx in -radius_in_chunks..=radius_in_chunks {
        for dz in -radius_in_chunks..=radius_in_chunks {
            let dist = ((dx as f32 * config.size).powi(2) + (dz as f32 * config.size).powi(2))
                .sqrt();
            if dist <= config.load_radius {
                result.push(ChunkCoord {
                    x: center.x + dx,
                    z: center.z + dz,
                });
            }
        }
    }

    result
}
