//! Particle Baker — texture baking and UV unwrapping.
//!
//! Merges artifact child meshes, generates box-projection UVs,
//! and bakes material colors into a texture atlas.

use glam::Vec3;
use particle_core::artifact::Artifact;
use particle_core::material::ParticleRegistry;
use particle_core::shape::Mesh;
use particle_core::types::Color;

/// A baked mesh with UV-mapped texture atlas.
#[derive(Debug, Clone)]
pub struct BakedMesh {
    /// The merged, UV-mapped mesh.
    pub mesh: Mesh,
    /// RGBA texture atlas (width x height x 4 bytes).
    pub texture_data: Vec<u8>,
    /// Texture atlas dimensions.
    pub texture_width: u32,
    pub texture_height: u32,
}

/// Merge all child meshes of an artifact into a single mesh,
/// applying each child's transform (position offset).
pub fn merge_artifact_meshes(artifact: &Artifact) -> Mesh {
    let mut vertices = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    for child in &artifact.children {
        let base = vertices.len() as u32;

        for v in &child.shape.mesh.vertices {
            vertices.push(child.transform.transform_point(*v));
        }
        for n in &child.shape.mesh.normals {
            normals.push(child.transform.transform_direction(*n));
        }
        uvs.extend_from_slice(&child.shape.mesh.uvs);
        for idx in &child.shape.mesh.indices {
            indices.push(idx + base);
        }
    }

    Mesh {
        vertices,
        normals,
        uvs,
        indices,
    }
}

/// Generate simple box-projection UVs for a mesh.
/// Each triangle gets UVs based on its dominant normal axis.
pub fn generate_uvs(mesh: &mut Mesh) {
    mesh.uvs.clear();
    mesh.uvs.resize(mesh.vertices.len(), [0.0, 0.0]);

    for tri in mesh.indices.chunks(3) {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        let v0 = mesh.vertices[i0];
        let v1 = mesh.vertices[i1];
        let v2 = mesh.vertices[i2];

        // Compute face normal to determine projection axis
        let normal = (v1 - v0).cross(v2 - v0);
        let abs_n = normal.abs();

        for &idx in &[i0, i1, i2] {
            let v = mesh.vertices[idx];
            let uv = if abs_n.y >= abs_n.x && abs_n.y >= abs_n.z {
                // Top/bottom face -- project onto XZ
                [v.x, v.z]
            } else if abs_n.x >= abs_n.z {
                // Side face -- project onto YZ
                [v.z, v.y]
            } else {
                // Front/back face -- project onto XY
                [v.x, v.y]
            };
            mesh.uvs[idx] = uv;
        }
    }

    // Normalize UVs to 0-1 range
    if !mesh.uvs.is_empty() {
        let mut min_u = f32::MAX;
        let mut min_v = f32::MAX;
        let mut max_u = f32::MIN;
        let mut max_v = f32::MIN;
        for uv in &mesh.uvs {
            min_u = min_u.min(uv[0]);
            min_v = min_v.min(uv[1]);
            max_u = max_u.max(uv[0]);
            max_v = max_v.max(uv[1]);
        }
        let range_u = (max_u - min_u).max(1e-6);
        let range_v = (max_v - min_v).max(1e-6);
        for uv in &mut mesh.uvs {
            uv[0] = (uv[0] - min_u) / range_u;
            uv[1] = (uv[1] - min_v) / range_v;
        }
    }
}

/// Bake material colors into a simple texture atlas.
/// Each child shape gets a solid-color region in the atlas based on its particle color.
pub fn bake_texture(
    artifact: &Artifact,
    registry: &ParticleRegistry,
    size: u32,
) -> (Vec<u8>, u32, u32) {
    let n_materials = artifact.children.len().max(1);
    let cols = (n_materials as f32).sqrt().ceil() as u32;
    let rows = ((n_materials as u32) + cols - 1) / cols;
    let width = size;
    let height = size;
    let cell_w = width / cols.max(1);
    let cell_h = height / rows.max(1);

    let mut data = vec![255u8; (width * height * 4) as usize];

    for (i, child) in artifact.children.iter().enumerate() {
        let color = registry
            .get(&child.shape.particle_name)
            .map(|p| p.color)
            .unwrap_or(Color::rgb(0.5, 0.5, 0.5));

        let col = i as u32 % cols;
        let row = i as u32 / cols;
        let x0 = col * cell_w;
        let y0 = row * cell_h;

        let r = (color.r * 255.0) as u8;
        let g = (color.g * 255.0) as u8;
        let b = (color.b * 255.0) as u8;

        for y in y0..(y0 + cell_h).min(height) {
            for x in x0..(x0 + cell_w).min(width) {
                let idx = ((y * width + x) * 4) as usize;
                data[idx] = r;
                data[idx + 1] = g;
                data[idx + 2] = b;
                data[idx + 3] = 255;
            }
        }
    }

    (data, width, height)
}

/// Full bake pipeline: merge meshes, generate UVs, bake texture.
pub fn bake_artifact(
    artifact: &Artifact,
    registry: &ParticleRegistry,
    texture_size: u32,
) -> BakedMesh {
    let mut mesh = merge_artifact_meshes(artifact);
    generate_uvs(&mut mesh);
    let (texture_data, texture_width, texture_height) =
        bake_texture(artifact, registry, texture_size);

    BakedMesh {
        mesh,
        texture_data,
        texture_width,
        texture_height,
    }
}
