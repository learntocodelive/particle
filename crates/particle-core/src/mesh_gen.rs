use std::f32::consts::PI;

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

/// Generate a cylinder mesh centered at origin, aligned along the Y axis.
///
/// The cylinder has `segments` slices around the circumference. The side wall,
/// top cap, and bottom cap are generated with separate vertices so each region
/// has correct flat/outward normals.
///
/// Vertex layout (total = `(segments+1)*2 + (segments+2)*2`):
/// - Side ring:   `(segments+1) * 2` vertices  (bottom + top pairs)
/// - Top cap:     `segments + 2` vertices       (center + ring)
/// - Bottom cap:  `segments + 2` vertices       (center + ring)
///
/// # Examples
///
/// ```
/// use particle_core::mesh_gen::generate_cylinder;
///
/// let mesh = generate_cylinder(0.5, 1.0, 16);
/// assert_eq!(mesh.vertices.len(), (16 + 1) * 2 + (16 + 2) + (16 + 2));
/// ```
pub fn generate_cylinder(radius: f32, height: f32, segments: u32) -> Mesh {
    let hy = height * 0.5;
    let n = segments as usize;

    let cap_verts = n + 2; // center + n+1 ring (first == last for uv seam)
    let side_verts = (n + 1) * 2;
    let total_verts = side_verts + cap_verts * 2;

    let side_tris = n * 2;
    let cap_tris = n;
    let total_indices = (side_tris + cap_tris * 2) * 3;

    let mut vertices = Vec::with_capacity(total_verts);
    let mut normals = Vec::with_capacity(total_verts);
    let mut uvs = Vec::with_capacity(total_verts);
    let mut indices = Vec::with_capacity(total_indices);

    // --- Side wall ---
    // For each longitude step we emit a bottom vertex and a top vertex.
    // The outward normal lies in the XZ plane only.
    let side_base = 0u32;
    for i in 0..=(segments) {
        let t = i as f32 / segments as f32;
        let angle = t * 2.0 * PI;
        let (sin_a, cos_a) = angle.sin_cos();
        let nx = cos_a;
        let nz = sin_a;
        let x = cos_a * radius;
        let z = sin_a * radius;

        // bottom vertex
        vertices.push(Vec3::new(x, -hy, z));
        normals.push(Vec3::new(nx, 0.0, nz));
        uvs.push([t, 0.0]);

        // top vertex
        vertices.push(Vec3::new(x, hy, z));
        normals.push(Vec3::new(nx, 0.0, nz));
        uvs.push([t, 1.0]);
    }

    // Side indices: each quad is two triangles using CCW winding from outside.
    // Vertices at step i: bottom = side_base + i*2, top = side_base + i*2 + 1
    for i in 0..segments {
        let b0 = side_base + i * 2;      // bottom left
        let t0 = b0 + 1;                  // top left
        let b1 = b0 + 2;                  // bottom right
        let t1 = b0 + 3;                  // top right
        // tri 1: bottom-left, bottom-right, top-right
        indices.extend_from_slice(&[b0, b1, t1]);
        // tri 2: bottom-left, top-right, top-left
        indices.extend_from_slice(&[b0, t1, t0]);
    }

    // --- Top cap (+Y normal) ---
    let top_base = vertices.len() as u32;
    // Center vertex
    vertices.push(Vec3::new(0.0, hy, 0.0));
    normals.push(Vec3::Y);
    uvs.push([0.5, 0.5]);

    for i in 0..=(segments) {
        let t = i as f32 / segments as f32;
        let angle = t * 2.0 * PI;
        let (sin_a, cos_a) = angle.sin_cos();
        vertices.push(Vec3::new(cos_a * radius, hy, sin_a * radius));
        normals.push(Vec3::Y);
        uvs.push([cos_a * 0.5 + 0.5, sin_a * 0.5 + 0.5]);
    }

    // Top cap indices: CCW when viewed from +Y (outside top)
    let center_top = top_base;
    for i in 0..segments {
        let a = top_base + 1 + i;
        let b = top_base + 1 + i + 1;
        indices.extend_from_slice(&[center_top, b, a]);
    }

    // --- Bottom cap (-Y normal) ---
    let bot_base = vertices.len() as u32;
    // Center vertex
    vertices.push(Vec3::new(0.0, -hy, 0.0));
    normals.push(Vec3::NEG_Y);
    uvs.push([0.5, 0.5]);

    for i in 0..=(segments) {
        let t = i as f32 / segments as f32;
        let angle = t * 2.0 * PI;
        let (sin_a, cos_a) = angle.sin_cos();
        vertices.push(Vec3::new(cos_a * radius, -hy, sin_a * radius));
        normals.push(Vec3::NEG_Y);
        uvs.push([cos_a * 0.5 + 0.5, sin_a * 0.5 + 0.5]);
    }

    // Bottom cap indices: CCW when viewed from -Y (outside bottom), so CW from +Y.
    let center_bot = bot_base;
    for i in 0..segments {
        let a = bot_base + 1 + i;
        let b = bot_base + 1 + i + 1;
        indices.extend_from_slice(&[center_bot, a, b]);
    }

    Mesh { vertices, normals, uvs, indices }
}

/// Generate a UV sphere mesh centered at origin.
///
/// Uses `segments` longitude divisions and `segments / 2` latitude rings.
/// Each vertex carries a normal equal to its position normalized (outward),
/// making the sphere suitable for per-vertex lighting without extra computation.
///
/// # Examples
///
/// ```
/// use particle_core::mesh_gen::generate_sphere;
///
/// let mesh = generate_sphere(1.0, 16);
/// // Every vertex should be on the surface.
/// for v in &mesh.vertices {
///     assert!((v.length() - 1.0).abs() < 1e-4);
/// }
/// ```
pub fn generate_sphere(radius: f32, segments: u32) -> Mesh {
    let rings = segments / 2;
    let verts_per_row = segments + 1;
    let total_verts = ((rings + 1) * verts_per_row) as usize;
    let total_indices = (rings * segments * 6) as usize;

    let mut vertices = Vec::with_capacity(total_verts);
    let mut normals = Vec::with_capacity(total_verts);
    let mut uvs = Vec::with_capacity(total_verts);
    let mut indices = Vec::with_capacity(total_indices);

    for lat in 0..=rings {
        let phi = PI * (lat as f32 / rings as f32); // 0 (top) .. PI (bottom)
        let sin_phi = phi.sin();
        let cos_phi = phi.cos();
        let v = lat as f32 / rings as f32;

        for lon in 0..=segments {
            let theta = 2.0 * PI * (lon as f32 / segments as f32);
            let (sin_t, cos_t) = theta.sin_cos();

            let nx = sin_phi * cos_t;
            let ny = cos_phi;
            let nz = sin_phi * sin_t;

            let normal = Vec3::new(nx, ny, nz);
            vertices.push(normal * radius);
            normals.push(normal);
            uvs.push([lon as f32 / segments as f32, v]);
        }
    }

    for lat in 0..rings {
        for lon in 0..segments {
            let row = lat * verts_per_row;
            let next_row = (lat + 1) * verts_per_row;
            let a = row + lon;
            let b = row + lon + 1;
            let c = next_row + lon;
            let d = next_row + lon + 1;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    Mesh { vertices, normals, uvs, indices }
}
