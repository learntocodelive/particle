//! Particle Optimizer — LOD generation and mesh simplification.
//!
//! Provides vertex-clustering mesh simplification, multi-level LOD generation,
//! and vertex cache optimization for GPU-friendly rendering.

use std::collections::HashMap;

use glam::Vec3;
use particle_core::shape::Mesh;

/// A mesh with multiple LOD levels.
#[derive(Debug, Clone)]
pub struct LodMesh {
    /// LOD 0 = full detail, LOD 1 = medium, LOD 2 = low, etc.
    pub levels: Vec<Mesh>,
}

/// Simplify a mesh by vertex clustering until the target triangle count is reached.
///
/// `target_ratio` is clamped to `[0.01, 1.0]`. A ratio of `1.0` returns a clone
/// of the original mesh; lower values produce coarser approximations.
pub fn simplify_mesh(mesh: &Mesh, target_ratio: f32) -> Mesh {
    let target_tris =
        ((mesh.indices.len() / 3) as f32 * target_ratio.clamp(0.01, 1.0)) as usize;

    if target_tris >= mesh.indices.len() / 3 {
        return mesh.clone();
    }

    // Basic vertex clustering simplification:
    // Divide space into a grid, merge vertices that fall in the same cell.
    let bb = mesh.bounding_box();
    let size = bb.size();
    let max_dim = size.x.max(size.y).max(size.z).max(0.001);

    // Grid resolution based on target ratio
    let resolution = ((mesh.indices.len() / 3) as f32 / target_tris as f32).sqrt();
    let cell_size = max_dim / (resolution * 10.0).max(2.0);

    let mut vertex_map: Vec<u32> = Vec::with_capacity(mesh.vertices.len());
    let mut new_vertices: Vec<Vec3> = Vec::new();
    let mut new_normals: Vec<Vec3> = Vec::new();
    let mut new_uvs: Vec<[f32; 2]> = Vec::new();
    let mut grid: HashMap<(i32, i32, i32), u32> = HashMap::new();

    for (i, v) in mesh.vertices.iter().enumerate() {
        let gx = ((v.x - bb.min.x) / cell_size) as i32;
        let gy = ((v.y - bb.min.y) / cell_size) as i32;
        let gz = ((v.z - bb.min.z) / cell_size) as i32;
        let key = (gx, gy, gz);

        let new_idx = *grid.entry(key).or_insert_with(|| {
            let idx = new_vertices.len() as u32;
            new_vertices.push(*v);
            if i < mesh.normals.len() {
                new_normals.push(mesh.normals[i]);
            }
            if i < mesh.uvs.len() {
                new_uvs.push(mesh.uvs[i]);
            }
            idx
        });
        vertex_map.push(new_idx);
    }

    // Remap indices, skip degenerate triangles
    let mut new_indices = Vec::new();
    for tri in mesh.indices.chunks(3) {
        let a = vertex_map[tri[0] as usize];
        let b = vertex_map[tri[1] as usize];
        let c = vertex_map[tri[2] as usize];
        if a != b && b != c && a != c {
            new_indices.push(a);
            new_indices.push(b);
            new_indices.push(c);
        }
    }

    // Pad normals/uvs if needed
    new_normals.resize(new_vertices.len(), Vec3::Y);
    new_uvs.resize(new_vertices.len(), [0.0, 0.0]);

    Mesh {
        vertices: new_vertices,
        normals: new_normals,
        uvs: new_uvs,
        indices: new_indices,
    }
}

/// Generate LOD levels for a mesh.
///
/// Returns a [`LodMesh`] with the specified number of levels.
/// LOD 0 is the original mesh; each subsequent level halves the triangle budget.
pub fn generate_lod(mesh: &Mesh, levels: usize) -> LodMesh {
    let mut lod_levels = vec![mesh.clone()]; // LOD 0 = original

    for i in 1..levels {
        // Simplify from the previous level at 50% each step to guarantee
        // monotonically decreasing triangle counts.
        let prev = &lod_levels[i - 1];
        let simplified = simplify_mesh(prev, 0.5);
        lod_levels.push(simplified);
    }

    LodMesh {
        levels: lod_levels,
    }
}

/// Optimize vertex ordering for GPU cache efficiency.
///
/// Vertices are renumbered in the order they first appear in the index buffer,
/// which improves spatial locality for the GPU vertex post-transform cache.
pub fn optimize_vertex_cache(mesh: &Mesh) -> Mesh {
    let mut remap: Vec<Option<u32>> = vec![None; mesh.vertices.len()];
    let mut new_vertices = Vec::new();
    let mut new_normals = Vec::new();
    let mut new_uvs = Vec::new();
    let mut new_indices = Vec::with_capacity(mesh.indices.len());
    let mut next_idx = 0u32;

    for &old_idx in &mesh.indices {
        let new_idx = match remap[old_idx as usize] {
            Some(idx) => idx,
            None => {
                let idx = next_idx;
                next_idx += 1;
                remap[old_idx as usize] = Some(idx);
                new_vertices.push(mesh.vertices[old_idx as usize]);
                if (old_idx as usize) < mesh.normals.len() {
                    new_normals.push(mesh.normals[old_idx as usize]);
                }
                if (old_idx as usize) < mesh.uvs.len() {
                    new_uvs.push(mesh.uvs[old_idx as usize]);
                }
                idx
            }
        };
        new_indices.push(new_idx);
    }

    new_normals.resize(new_vertices.len(), Vec3::Y);
    new_uvs.resize(new_vertices.len(), [0.0, 0.0]);

    Mesh {
        vertices: new_vertices,
        normals: new_normals,
        uvs: new_uvs,
        indices: new_indices,
    }
}
