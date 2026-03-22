//! Particle CSG — Constructive Solid Geometry boolean operations.
//!
//! Provides `union`, `subtract` (carve), and `intersect` operations on meshes,
//! using the [`csgrs`] BSP-tree library internally.
//!
//! All functions accept and return [`particle_core::shape::Mesh`] — the canonical
//! mesh type used throughout the Particle framework.
//!
//! # Examples
//!
//! ```
//! use glam::Vec3;
//! use particle_core::mesh_gen::generate_box;
//! use particle_csg::{union, subtract, intersect};
//!
//! let big = generate_box(Vec3::splat(2.0));
//! let small = generate_box(Vec3::splat(1.0));
//!
//! let combined = union(&big, &small).unwrap();
//! assert!(!combined.vertices.is_empty());
//!
//! let carved = subtract(&big, &small).unwrap();
//! assert!(!carved.vertices.is_empty());
//!
//! let overlap = intersect(&big, &small).unwrap();
//! assert!(!overlap.vertices.is_empty());
//! ```

use nalgebra::{Point3, Vector3};
use particle_core::shape::Mesh;

// Re-export csgrs types we need.
type CsgMesh = csgrs::mesh::Mesh<()>;
type CsgPolygon = csgrs::mesh::polygon::Polygon<()>;
type CsgVertex = csgrs::mesh::vertex::Vertex;

/// Error type for CSG operations.
#[derive(Debug, thiserror::Error)]
pub enum CsgError {
    #[error("input mesh has malformed indices (length not divisible by 3)")]
    MalformedIndices,
    #[error("vertex index {0} is out of bounds (mesh has {1} vertices)")]
    IndexOutOfBounds(u32, usize),
}

// ---------------------------------------------------------------------------
// Conversion helpers
// ---------------------------------------------------------------------------

/// Convert a `particle_core::shape::Mesh` into a `csgrs` mesh.
///
/// Each triangle in the source mesh becomes a 3-vertex `Polygon`. The normals
/// stored per-vertex in the particle mesh are passed through to the CSG vertices.
/// UV information is discarded — `csgrs` does not carry UVs.
fn to_csg(mesh: &Mesh) -> Result<CsgMesh, CsgError> {
    if mesh.indices.is_empty() {
        return Ok(CsgMesh::from_polygons(&[], None));
    }
    if mesh.indices.len() % 3 != 0 {
        return Err(CsgError::MalformedIndices);
    }

    let n_verts = mesh.vertices.len();
    let polygons: Result<Vec<CsgPolygon>, CsgError> = mesh
        .indices
        .chunks_exact(3)
        .map(|tri| {
            let (ia, ib, ic) = (tri[0], tri[1], tri[2]);
            for &idx in &[ia, ib, ic] {
                if (idx as usize) >= n_verts {
                    return Err(CsgError::IndexOutOfBounds(idx, n_verts));
                }
            }

            let verts: Vec<CsgVertex> = [ia, ib, ic]
                .iter()
                .map(|&idx| {
                    let p = mesh.vertices[idx as usize];
                    // Normals may be absent (empty vec) for some meshes.
                    let n = if (idx as usize) < mesh.normals.len() {
                        mesh.normals[idx as usize]
                    } else {
                        // Compute a flat normal from the triangle.
                        let a = mesh.vertices[ia as usize];
                        let b = mesh.vertices[ib as usize];
                        let c = mesh.vertices[ic as usize];
                        (b - a).cross(c - a).normalize_or_zero()
                    };

                    CsgVertex::new(
                        Point3::new(p.x as f64, p.y as f64, p.z as f64),
                        Vector3::new(n.x as f64, n.y as f64, n.z as f64),
                    )
                })
                .collect();

            Ok(CsgPolygon::new(verts, None))
        })
        .collect();

    let polys = polygons?;
    Ok(CsgMesh::from_polygons(&polys, None))
}

/// Convert a triangulated `csgrs` mesh back into a `particle_core::shape::Mesh`.
///
/// The result is fully triangulated (each polygon has exactly 3 vertices).
/// Normals are taken from the CSG vertices. UVs are set to zero — callers that
/// need UVs should re-generate them after the boolean operation.
fn from_csg(csg: &CsgMesh) -> Mesh {
    // Ensure every polygon is a triangle.
    let triangulated = csg.triangulate();

    let mut vertices = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();

    for poly in &triangulated.polygons {
        if poly.vertices.len() != 3 {
            // triangulate() guarantees 3-vertex polygons; skip malformed ones.
            continue;
        }
        let base = vertices.len() as u32;
        for cv in &poly.vertices {
            vertices.push(glam::Vec3::new(
                cv.pos.x as f32,
                cv.pos.y as f32,
                cv.pos.z as f32,
            ));
            let n = cv.normal;
            let len = (n.x * n.x + n.y * n.y + n.z * n.z).sqrt();
            let (nx, ny, nz) = if len > 1e-10 {
                (n.x / len, n.y / len, n.z / len)
            } else {
                (0.0, 1.0, 0.0)
            };
            normals.push(glam::Vec3::new(nx as f32, ny as f32, nz as f32));
        }
        indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    // Build per-vertex UVs (zeroed — re-generation is caller's responsibility).
    let uvs = vec![[0.0f32, 0.0]; vertices.len()];

    Mesh {
        vertices,
        normals,
        uvs,
        indices,
    }
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Combine two meshes into one, removing internal surfaces where they overlap.
///
/// The result is the volume occupied by either `a` or `b`.
///
/// # Errors
///
/// Returns [`CsgError`] if either mesh has malformed indices or out-of-bounds
/// vertex references.
///
/// # Examples
///
/// ```
/// use glam::Vec3;
/// use particle_core::mesh_gen::generate_box;
/// use particle_csg::union;
///
/// let a = generate_box(Vec3::new(2.0, 1.0, 1.0));
/// let b = generate_box(Vec3::new(1.0, 2.0, 1.0));
/// let result = union(&a, &b).unwrap();
/// assert!(!result.vertices.is_empty());
/// ```
pub fn union(a: &Mesh, b: &Mesh) -> Result<Mesh, CsgError> {
    use csgrs::traits::CSG;
    let ca = to_csg(a)?;
    let cb = to_csg(b)?;
    let result = ca.union(&cb);
    Ok(from_csg(&result))
}

/// Remove the volume of `b` from `a` (Boolean difference / carve).
///
/// The result contains the parts of `a` that lie outside `b`.
///
/// # Errors
///
/// Returns [`CsgError`] if either mesh has malformed indices or out-of-bounds
/// vertex references.
///
/// # Examples
///
/// ```
/// use glam::Vec3;
/// use particle_core::mesh_gen::generate_box;
/// use particle_csg::subtract;
///
/// let big = generate_box(Vec3::splat(2.0));
/// let small = generate_box(Vec3::splat(1.0));
/// let carved = subtract(&big, &small).unwrap();
/// assert!(!carved.vertices.is_empty());
/// ```
pub fn subtract(a: &Mesh, b: &Mesh) -> Result<Mesh, CsgError> {
    use csgrs::traits::CSG;
    let ca = to_csg(a)?;
    let cb = to_csg(b)?;
    let result = ca.difference(&cb);
    Ok(from_csg(&result))
}

/// Keep only the volume shared by both `a` and `b`.
///
/// The result is the intersection of the two volumes.
///
/// # Errors
///
/// Returns [`CsgError`] if either mesh has malformed indices or out-of-bounds
/// vertex references.
///
/// # Examples
///
/// ```
/// use glam::Vec3;
/// use particle_core::mesh_gen::generate_box;
/// use particle_csg::intersect;
///
/// let a = generate_box(Vec3::splat(2.0));
/// let b = generate_box(Vec3::splat(1.0));
/// let overlap = intersect(&a, &b).unwrap();
/// assert!(!overlap.vertices.is_empty());
/// ```
pub fn intersect(a: &Mesh, b: &Mesh) -> Result<Mesh, CsgError> {
    use csgrs::traits::CSG;
    let ca = to_csg(a)?;
    let cb = to_csg(b)?;
    let result = ca.intersection(&cb);
    Ok(from_csg(&result))
}
