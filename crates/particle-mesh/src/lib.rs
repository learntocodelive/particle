//! Particle Mesh — sculpting operations on triangle meshes.
//!
//! Provides subdivide, smooth, extrude, and taper operations that take a
//! `&Mesh` and return a new `Mesh`.

use glam::Vec3;
use particle_core::shape::Mesh;
use std::collections::HashMap;

/// Axis selector for taper and similar operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}

/// Canonical edge key — always stores the smaller index first so that
/// (a, b) and (b, a) map to the same edge.
fn edge_key(a: u32, b: u32) -> (u32, u32) {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}

/// Compute per-face normals and assign them per-vertex (flat shading from
/// triangle winding). If the mesh has per-vertex normals already and we want
/// smooth normals, we accumulate face normals into each vertex and normalize.
fn recompute_smooth_normals(mesh: &mut Mesh) {
    let n = mesh.vertices.len();
    let mut normals = vec![Vec3::ZERO; n];

    for tri in mesh.indices.chunks(3) {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        let v0 = mesh.vertices[i0];
        let v1 = mesh.vertices[i1];
        let v2 = mesh.vertices[i2];
        let face_normal = (v1 - v0).cross(v2 - v0);
        // Weighted by triangle area (magnitude of cross product) — no normalize here.
        normals[i0] += face_normal;
        normals[i1] += face_normal;
        normals[i2] += face_normal;
    }

    for n in &mut normals {
        let len = n.length();
        if len > 1e-10 {
            *n /= len;
        }
    }
    mesh.normals = normals;
}

/// Loop-style subdivision: split every triangle into 4 sub-triangles by
/// inserting a new vertex at the midpoint of each edge.
///
/// The original vertex positions are preserved (no smoothing rule applied),
/// so the surface shape stays the same but gains resolution.
///
/// # Examples
///
/// ```
/// use glam::Vec3;
/// use particle_core::mesh_gen::generate_box;
/// use particle_mesh::subdivide;
///
/// let mesh = generate_box(Vec3::ONE);
/// let subdiv = subdivide(&mesh);
/// assert_eq!(subdiv.indices.len() / 3, mesh.indices.len() / 3 * 4);
/// ```
pub fn subdivide(mesh: &Mesh) -> Mesh {
    // Start with a copy of all original vertices.
    let mut vertices: Vec<Vec3> = mesh.vertices.clone();
    // UVs for original vertices.
    let mut uvs: Vec<[f32; 2]> = mesh.uvs.clone();

    // Map from edge key to the index of the midpoint vertex we inserted.
    let mut edge_midpoints: HashMap<(u32, u32), u32> = HashMap::new();

    let mut new_indices: Vec<u32> = Vec::with_capacity(mesh.indices.len() * 4);

    let has_uvs = mesh.uvs.len() == mesh.vertices.len();

    // Helper closure captured via the maps above — we use a macro-like
    // approach since closures borrowing multiple mutable refs is awkward.
    // Instead, inline the logic in the loop.

    for tri in mesh.indices.chunks(3) {
        let v0 = tri[0];
        let v1 = tri[1];
        let v2 = tri[2];

        // Get or create midpoint for each edge.
        let midpoints = [(v0, v1), (v1, v2), (v2, v0)];
        let mut mids = [0u32; 3];

        for (i, &(a, b)) in midpoints.iter().enumerate() {
            let key = edge_key(a, b);
            mids[i] = *edge_midpoints.entry(key).or_insert_with(|| {
                let idx = vertices.len() as u32;
                let mid_pos =
                    (vertices[a as usize] + vertices[b as usize]) * 0.5;
                vertices.push(mid_pos);
                if has_uvs {
                    let uv_a = uvs[a as usize];
                    let uv_b = uvs[b as usize];
                    uvs.push([
                        (uv_a[0] + uv_b[0]) * 0.5,
                        (uv_a[1] + uv_b[1]) * 0.5,
                    ]);
                }
                idx
            });
        }

        let m01 = mids[0];
        let m12 = mids[1];
        let m20 = mids[2];

        // 4 sub-triangles preserving winding order.
        new_indices.extend_from_slice(&[v0, m01, m20]);
        new_indices.extend_from_slice(&[v1, m12, m01]);
        new_indices.extend_from_slice(&[v2, m20, m12]);
        new_indices.extend_from_slice(&[m01, m12, m20]);
    }

    // Pad UVs if the original mesh didn't have them.
    if !has_uvs {
        uvs.resize(vertices.len(), [0.0, 0.0]);
    }

    let mut result = Mesh {
        vertices,
        normals: Vec::new(),
        uvs,
        indices: new_indices,
    };
    recompute_smooth_normals(&mut result);
    result
}

/// Laplacian smoothing — iteratively move each vertex toward the average
/// position of its neighbors.
///
/// `factor` controls how far each vertex moves per iteration (0 = no
/// movement, 1 = jump to neighbor average). `iterations` controls how many
/// passes to apply.
///
/// Vertex count and index buffer are preserved.
///
/// # Examples
///
/// ```
/// use glam::Vec3;
/// use particle_core::mesh_gen::generate_box;
/// use particle_mesh::smooth;
///
/// let mesh = generate_box(Vec3::ONE);
/// let smoothed = smooth(&mesh, 2, 0.3);
/// assert_eq!(smoothed.vertices.len(), mesh.vertices.len());
/// ```
pub fn smooth(mesh: &Mesh, iterations: u32, factor: f32) -> Mesh {
    let n = mesh.vertices.len();

    // Build adjacency: for each vertex, the set of neighbor vertex indices.
    let mut adjacency: Vec<Vec<usize>> = vec![Vec::new(); n];
    for tri in mesh.indices.chunks(3) {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        // Add edges (avoid duplicates by using a set, but vec is fine for
        // small neighbor counts — we deduplicate below).
        adjacency[i0].push(i1);
        adjacency[i0].push(i2);
        adjacency[i1].push(i0);
        adjacency[i1].push(i2);
        adjacency[i2].push(i0);
        adjacency[i2].push(i1);
    }
    // Deduplicate neighbors.
    for neighbors in &mut adjacency {
        neighbors.sort_unstable();
        neighbors.dedup();
    }

    let mut positions = mesh.vertices.clone();

    let factor = factor.clamp(0.0, 1.0);

    for _ in 0..iterations {
        let old = positions.clone();
        for (i, pos) in positions.iter_mut().enumerate() {
            let neighbors = &adjacency[i];
            if neighbors.is_empty() {
                continue;
            }
            let avg: Vec3 = neighbors
                .iter()
                .map(|&j| old[j])
                .sum::<Vec3>()
                / neighbors.len() as f32;
            *pos = old[i] + factor * (avg - old[i]);
        }
    }

    let mut result = Mesh {
        vertices: positions,
        normals: Vec::new(),
        uvs: mesh.uvs.clone(),
        indices: mesh.indices.clone(),
    };
    recompute_smooth_normals(&mut result);
    result
}

/// Extrude a mesh along a direction by a given distance.
///
/// Creates a thickened shell: the original faces are kept, a copy is offset
/// by `direction * distance` with reversed winding, and quad walls connect
/// corresponding boundary edges.
///
/// For a closed mesh (no boundary edges), the walls connect *all* edges,
/// producing a doubled shell. For v1 this is a simple offset-and-connect.
///
/// # Examples
///
/// ```
/// use glam::Vec3;
/// use particle_core::mesh_gen::generate_box;
/// use particle_mesh::extrude_mesh;
///
/// let mesh = generate_box(Vec3::ONE);
/// let extruded = extrude_mesh(&mesh, 0.5, Vec3::Y);
/// assert!(extruded.vertices.len() >= mesh.vertices.len() * 2);
/// ```
pub fn extrude_mesh(mesh: &Mesh, distance: f32, direction: Vec3) -> Mesh {
    let offset = direction.normalize_or_zero() * distance;
    let orig_vert_count = mesh.vertices.len() as u32;

    // Original + offset vertices.
    let mut vertices: Vec<Vec3> = mesh.vertices.clone();
    for v in &mesh.vertices {
        vertices.push(*v + offset);
    }

    let has_uvs = mesh.uvs.len() == mesh.vertices.len();
    let mut uvs: Vec<[f32; 2]> = mesh.uvs.clone();
    if has_uvs {
        uvs.extend_from_slice(&mesh.uvs);
    }

    // Original faces (front cap).
    let mut indices: Vec<u32> = mesh.indices.clone();

    // Offset faces with reversed winding (back cap).
    for tri in mesh.indices.chunks(3) {
        indices.push(tri[2] + orig_vert_count);
        indices.push(tri[1] + orig_vert_count);
        indices.push(tri[0] + orig_vert_count);
    }

    // Build edge usage count to find boundary edges (used by exactly 1 triangle).
    let mut edge_count: HashMap<(u32, u32), Vec<(u32, u32)>> = HashMap::new();
    for tri in mesh.indices.chunks(3) {
        let edges = [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])];
        for (a, b) in edges {
            let key = edge_key(a, b);
            edge_count.entry(key).or_default().push((a, b));
        }
    }

    // Connect walls along boundary edges (edges used by only 1 triangle).
    // For a closed mesh, all edges are shared by 2 triangles, so we skip walls
    // (the two caps form the closed solid).
    for (key, usages) in &edge_count {
        if usages.len() == 1 {
            // Boundary edge — connect with a quad (2 triangles).
            // Use the directed edge from the original triangle winding.
            let (a, b) = usages[0];
            let a2 = a + orig_vert_count;
            let b2 = b + orig_vert_count;
            // Quad: a, b, b2, a2 — split into 2 triangles.
            indices.extend_from_slice(&[a, b, b2]);
            indices.extend_from_slice(&[a, b2, a2]);
        }
    }

    if !has_uvs {
        uvs.resize(vertices.len(), [0.0, 0.0]);
    } else {
        // Pad for any wall vertices that might reference existing indices.
        uvs.resize(vertices.len(), [0.0, 0.0]);
    }

    let mut result = Mesh {
        vertices,
        normals: Vec::new(),
        uvs,
        indices,
    };
    recompute_smooth_normals(&mut result);
    result
}

/// Taper a mesh along a given axis.
///
/// Vertices are scaled perpendicular to `axis` based on their normalized
/// position along that axis. At the minimum extent the scale is 1.0
/// (unchanged); at the maximum extent the scale is `factor`.
///
/// - `factor = 0.0` — tapers to a point at the max end.
/// - `factor = 1.0` — no change.
///
/// # Examples
///
/// ```
/// use glam::Vec3;
/// use particle_core::mesh_gen::generate_box;
/// use particle_mesh::{taper, Axis};
///
/// let mesh = generate_box(Vec3::new(1.0, 2.0, 1.0));
/// let tapered = taper(&mesh, Axis::Y, 0.0);
/// // Top vertices (max Y) should collapse to x=0, z=0
/// ```
pub fn taper(mesh: &Mesh, axis: Axis, factor: f32) -> Mesh {
    if mesh.vertices.is_empty() {
        return mesh.clone();
    }

    // Find extent along the taper axis.
    let axis_val = |v: Vec3| -> f32 {
        match axis {
            Axis::X => v.x,
            Axis::Y => v.y,
            Axis::Z => v.z,
        }
    };

    let min_val = mesh
        .vertices
        .iter()
        .map(|v| axis_val(*v))
        .fold(f32::INFINITY, f32::min);
    let max_val = mesh
        .vertices
        .iter()
        .map(|v| axis_val(*v))
        .fold(f32::NEG_INFINITY, f32::max);

    let range = max_val - min_val;

    let vertices: Vec<Vec3> = mesh
        .vertices
        .iter()
        .map(|v| {
            if range < 1e-10 {
                return *v;
            }
            // t=0 at min, t=1 at max.
            let t = (axis_val(*v) - min_val) / range;
            // Scale perpendicular axes: at t=0 scale=1, at t=1 scale=factor.
            let scale = 1.0 + t * (factor - 1.0);

            match axis {
                Axis::X => Vec3::new(v.x, v.y * scale, v.z * scale),
                Axis::Y => Vec3::new(v.x * scale, v.y, v.z * scale),
                Axis::Z => Vec3::new(v.x * scale, v.y * scale, v.z),
            }
        })
        .collect();

    let mut result = Mesh {
        vertices,
        normals: Vec::new(),
        uvs: mesh.uvs.clone(),
        indices: mesh.indices.clone(),
    };
    recompute_smooth_normals(&mut result);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use particle_core::mesh_gen::generate_box;

    #[test]
    fn subdivide_basic() {
        let mesh = generate_box(Vec3::ONE);
        let subdiv = subdivide(&mesh);
        assert_eq!(subdiv.indices.len() / 3, mesh.indices.len() / 3 * 4);
    }

    #[test]
    fn smooth_preserves_count() {
        let mesh = generate_box(Vec3::ONE);
        let smoothed = smooth(&mesh, 2, 0.3);
        assert_eq!(smoothed.vertices.len(), mesh.vertices.len());
        assert_eq!(smoothed.indices.len(), mesh.indices.len());
    }

    #[test]
    fn taper_identity() {
        let mesh = generate_box(Vec3::ONE);
        let tapered = taper(&mesh, Axis::Y, 1.0);
        for (a, b) in mesh.vertices.iter().zip(tapered.vertices.iter()) {
            assert!((a.x - b.x).abs() < 1e-5);
            assert!((a.y - b.y).abs() < 1e-5);
            assert!((a.z - b.z).abs() < 1e-5);
        }
    }
}
