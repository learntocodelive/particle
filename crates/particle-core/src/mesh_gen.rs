use glam::Vec3;
use crate::shape::Mesh;

/// Generate a box mesh centered at origin with the given size (width, height, depth).
///
/// # Examples
///
/// ```
/// use glam::Vec3;
/// use particle_core::mesh_gen::generate_box;
///
/// let mesh = generate_box(Vec3::new(2.0, 1.0, 0.5));
/// assert_eq!(mesh.vertices.len(), 24); // 6 faces × 4 vertices
/// assert_eq!(mesh.indices.len(), 36);  // 6 faces × 2 triangles × 3 indices
/// ```
pub fn generate_box(size: Vec3) -> Mesh {
    let hx = size.x * 0.5;
    let hy = size.y * 0.5;
    let hz = size.z * 0.5;

    let mut vertices = Vec::with_capacity(24);
    let mut normals = Vec::with_capacity(24);
    let mut uvs = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);

    let faces: [(Vec3, [Vec3; 4], [[f32; 2]; 4]); 6] = [
        // Front face (+Z)
        (Vec3::Z, [
            Vec3::new(-hx, -hy, hz), Vec3::new(hx, -hy, hz),
            Vec3::new(hx, hy, hz), Vec3::new(-hx, hy, hz),
        ], [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
        // Back face (-Z)
        (Vec3::NEG_Z, [
            Vec3::new(hx, -hy, -hz), Vec3::new(-hx, -hy, -hz),
            Vec3::new(-hx, hy, -hz), Vec3::new(hx, hy, -hz),
        ], [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
        // Top face (+Y)
        (Vec3::Y, [
            Vec3::new(-hx, hy, hz), Vec3::new(hx, hy, hz),
            Vec3::new(hx, hy, -hz), Vec3::new(-hx, hy, -hz),
        ], [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
        // Bottom face (-Y)
        (Vec3::NEG_Y, [
            Vec3::new(-hx, -hy, -hz), Vec3::new(hx, -hy, -hz),
            Vec3::new(hx, -hy, hz), Vec3::new(-hx, -hy, hz),
        ], [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
        // Right face (+X)
        (Vec3::X, [
            Vec3::new(hx, -hy, hz), Vec3::new(hx, -hy, -hz),
            Vec3::new(hx, hy, -hz), Vec3::new(hx, hy, hz),
        ], [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
        // Left face (-X)
        (Vec3::NEG_X, [
            Vec3::new(-hx, -hy, -hz), Vec3::new(-hx, -hy, hz),
            Vec3::new(-hx, hy, hz), Vec3::new(-hx, hy, -hz),
        ], [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
    ];

    for (normal, verts, face_uvs) in &faces {
        let base = vertices.len() as u32;
        for v in verts {
            vertices.push(*v);
            normals.push(*normal);
        }
        for uv in face_uvs {
            uvs.push(*uv);
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    Mesh { vertices, normals, uvs, indices }
}
