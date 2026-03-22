use std::f32::consts::PI;

use glam::Vec3;

use crate::shape::{Form, Mesh};

/// Dispatch mesh generation for any [`Form`] variant.
///
/// # Examples
///
/// ```
/// use glam::Vec3;
/// use particle_core::mesh_gen::generate_mesh;
/// use particle_core::shape::Form;
///
/// let mesh = generate_mesh(&Form::Box { size: Vec3::ONE }, 16);
/// assert_eq!(mesh.vertices.len(), 24);
/// ```
pub fn generate_mesh(form: &Form, segments: u32) -> Mesh {
    match form {
        Form::Box { size } => generate_box(*size),
        Form::Cylinder { radius, height } => generate_cylinder(*radius, *height, segments),
        Form::Sphere { radius } => generate_sphere(*radius, segments),
        Form::Cone { radius, height } => generate_cone(*radius, *height, segments),
        Form::Torus { radius, inner_radius } => generate_torus(*radius, *inner_radius, segments),
        Form::Wedge { size } => generate_wedge(*size),
        Form::Plane { size } => generate_plane(*size),
    }
}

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

/// Generate a cone mesh centered at origin, aligned along the Y axis.
///
/// The tip is at `+height/2` (top) and the base circle at `-height/2` (bottom).
/// Side normals are computed from the slope so lighting is correct.
///
/// # Examples
///
/// ```
/// use particle_core::mesh_gen::generate_cone;
///
/// let mesh = generate_cone(0.5, 1.0, 16);
/// let max_y = mesh.vertices.iter().map(|v| v.y).fold(f32::NEG_INFINITY, f32::max);
/// assert!((max_y - 0.5).abs() < 1e-5);
/// ```
pub fn generate_cone(radius: f32, height: f32, segments: u32) -> Mesh {
    let hy = height * 0.5;
    // The slope normal for the side: outward in XZ scaled by sin_slope, upward by cos_slope.
    // The half-angle at the apex: tan(alpha) = radius / height.
    let slope_len = (radius * radius + height * height).sqrt();
    let ny_slope = radius / slope_len;   // sin of half-angle
    let nr_slope = height / slope_len;   // cos of half-angle (radial component scale)

    let side_verts = (segments + 1) * 2; // base ring + tip ring (shared UV seam)
    let cap_verts = segments + 2;        // center + ring
    let total_verts = side_verts as usize + cap_verts as usize;
    let total_indices = (segments * 3 + segments * 3) as usize;

    let mut vertices = Vec::with_capacity(total_verts);
    let mut normals = Vec::with_capacity(total_verts);
    let mut uvs = Vec::with_capacity(total_verts);
    let mut indices = Vec::with_capacity(total_indices);

    // --- Side surface ---
    let side_base = 0u32;
    for i in 0..=(segments) {
        let t = i as f32 / segments as f32;
        let angle = t * 2.0 * PI;
        let (sin_a, cos_a) = angle.sin_cos();

        // Base vertex (on the ring at -hy)
        vertices.push(Vec3::new(cos_a * radius, -hy, sin_a * radius));
        normals.push(Vec3::new(cos_a * nr_slope, ny_slope, sin_a * nr_slope));
        uvs.push([t, 0.0]);

        // Tip vertex (same XZ position as apex for index topology, but at +hy)
        // Normals at the tip still use the slope direction for smooth shading.
        vertices.push(Vec3::new(0.0, hy, 0.0));
        normals.push(Vec3::new(cos_a * nr_slope, ny_slope, sin_a * nr_slope));
        uvs.push([t + 0.5 / segments as f32, 1.0]);
    }

    // Side indices: each pair forms one triangle (base-left, base-right, tip)
    for i in 0..segments {
        let base_l = side_base + i * 2;
        let tip_l = base_l + 1;
        let base_r = base_l + 2;
        // CCW from outside: base_l -> base_r -> tip
        indices.extend_from_slice(&[base_l, base_r, tip_l]);
    }

    // --- Bottom cap (-Y normal) ---
    let bot_base = vertices.len() as u32;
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

    let center_bot = bot_base;
    for i in 0..segments {
        let a = bot_base + 1 + i;
        let b = bot_base + 1 + i + 1;
        indices.extend_from_slice(&[center_bot, a, b]);
    }

    Mesh { vertices, normals, uvs, indices }
}

/// Generate a torus mesh lying in the XZ plane, centered at origin.
///
/// `radius` is the distance from the torus center to the tube center.
/// `inner_radius` is the radius of the tube cross-section.
/// Both loops use `segments` divisions.
///
/// # Examples
///
/// ```
/// use particle_core::mesh_gen::generate_torus;
///
/// let mesh = generate_torus(1.0, 0.25, 16);
/// assert!(!mesh.vertices.is_empty());
/// ```
pub fn generate_torus(radius: f32, inner_radius: f32, segments: u32) -> Mesh {
    let s = segments as usize;
    let total_verts = (s + 1) * (s + 1);
    let total_indices = s * s * 6;

    let mut vertices = Vec::with_capacity(total_verts);
    let mut normals = Vec::with_capacity(total_verts);
    let mut uvs = Vec::with_capacity(total_verts);
    let mut indices = Vec::with_capacity(total_indices);

    // u: outer ring angle (around Y axis), v: tube cross-section angle
    for i in 0..=(segments) {
        let u = i as f32 / segments as f32 * 2.0 * PI;
        let (sin_u, cos_u) = u.sin_cos();

        for j in 0..=(segments) {
            let v = j as f32 / segments as f32 * 2.0 * PI;
            let (sin_v, cos_v) = v.sin_cos();

            // Parametric torus: center of tube is at (cos_u * radius, 0, sin_u * radius)
            let cx = cos_u * radius;
            let cz = sin_u * radius;

            let px = cx + inner_radius * cos_v * cos_u;
            let py = inner_radius * sin_v;
            let pz = cz + inner_radius * cos_v * sin_u;

            // Normal is the direction from the tube center to the surface point
            let nx = cos_v * cos_u;
            let ny = sin_v;
            let nz = cos_v * sin_u;

            vertices.push(Vec3::new(px, py, pz));
            normals.push(Vec3::new(nx, ny, nz));
            uvs.push([i as f32 / segments as f32, j as f32 / segments as f32]);
        }
    }

    let row_len = (segments + 1) as u32;
    for i in 0..segments {
        for j in 0..segments {
            let a = i * row_len + j;
            let b = a + 1;
            let c = (i + 1) * row_len + j;
            let d = c + 1;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    Mesh { vertices, normals, uvs, indices }
}

/// Generate a wedge (triangular prism) mesh centered at origin.
///
/// The wedge has a triangular cross-section in the XY plane and extends along Z.
/// The triangle is right-angled: base along the bottom, vertical left side,
/// sloped hypotenuse from top-left to bottom-right.
///
/// Faces (18 vertices total):
/// - Front triangle:  3 vertices
/// - Back triangle:   3 vertices
/// - Bottom quad:     4 vertices
/// - Left slope quad: 4 vertices (the hypotenuse face)
/// - Right quad:      4 vertices (the vertical face)
///
/// # Examples
///
/// ```
/// use glam::Vec3;
/// use particle_core::mesh_gen::generate_wedge;
///
/// let mesh = generate_wedge(Vec3::new(1.0, 1.0, 1.0));
/// assert_eq!(mesh.vertices.len(), 18);
/// ```
pub fn generate_wedge(size: Vec3) -> Mesh {
    let hx = size.x * 0.5;
    let hy = size.y * 0.5;
    let hz = size.z * 0.5;

    // The 6 logical corners of the wedge:
    //   Bottom face: 4 corners (full rectangle)
    //   Top edge:    2 corners (only at +X side — the ridge)
    //
    //  Cross-section (XY plane):
    //
    //   B(-hx, hy) ---- A(hx, hy)   <- top ridge
    //   |              /
    //   |            /
    //   C(-hx,-hy)--D(hx,-hy)        <- bottom
    //
    // Front (z=+hz): A_f, B_f, C_f, D_f
    // Back  (z=-hz): A_b, B_b, C_b, D_b
    //
    // But we only have 5 corners in XY because the wedge is:
    //   top-left (-hx, hy), top-right (hx, hy) — only one top edge
    //   Actually a wedge with slope going from top-left down to bottom-right.
    //
    // Let's define corners (consistent with "right-angle at bottom-left"):
    //   TL = (-hx, hy)   top-left  (the ridge top)
    //   BL = (-hx, -hy)  bottom-left
    //   BR = ( hx, -hy)  bottom-right
    //
    // Front  face (z = +hz): TL_f, BL_f, BR_f  — triangle, normal = +Z
    // Back   face (z = -hz): TL_b, BR_b, BL_b  — triangle, normal = -Z
    // Bottom face (y = -hy): BL_f, BR_f, BR_b, BL_b — quad, normal = -Y
    // Left   face (x = -hx): TL_f, BL_f, BL_b, TL_b — quad (vertical), normal = -X
    // Slope  face (hyp):     TL_f, TL_b, BR_b, BR_f — quad, normal points up-right

    let mut vertices = Vec::with_capacity(18);
    let mut normals = Vec::with_capacity(18);
    let mut uvs = Vec::with_capacity(18);
    let mut indices = Vec::with_capacity(18); // 2*3 + 3*6 = 24 max, exact tris below

    let tl_f = Vec3::new(-hx, hy, hz);
    let bl_f = Vec3::new(-hx, -hy, hz);
    let br_f = Vec3::new(hx, -hy, hz);
    let tl_b = Vec3::new(-hx, hy, -hz);
    let bl_b = Vec3::new(-hx, -hy, -hz);
    let br_b = Vec3::new(hx, -hy, -hz);

    // Slope normal: perpendicular to the hypotenuse face.
    // The hypotenuse goes from TL(-hx,hy) to BR(hx,-hy) in XY.
    // The face normal (pointing outward, away from interior) is perpendicular
    // to both the Z axis and the edge direction (BR - TL) = (2hx, -2hy, 0).
    // normal_xz = normalize(hy, hx, 0)  (rotated 90° CCW from edge direction)
    let slope_n = Vec3::new(hy, hx, 0.0).normalize();

    // --- Front triangle (+Z) ---
    {
        let base = vertices.len() as u32;
        for &v in &[tl_f, bl_f, br_f] {
            vertices.push(v);
            normals.push(Vec3::Z);
            uvs.push([0.0, 0.0]); // simple placeholder UVs
        }
        uvs[base as usize] = [0.5, 1.0];
        uvs[base as usize + 1] = [0.0, 0.0];
        uvs[base as usize + 2] = [1.0, 0.0];
        // CCW from +Z: TL, BL, BR
        indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    // --- Back triangle (-Z) ---
    {
        let base = vertices.len() as u32;
        for &v in &[tl_b, br_b, bl_b] {
            vertices.push(v);
            normals.push(Vec3::NEG_Z);
            uvs.push([0.0, 0.0]);
        }
        uvs[base as usize] = [0.5, 1.0];
        uvs[base as usize + 1] = [1.0, 0.0];
        uvs[base as usize + 2] = [0.0, 0.0];
        // CCW from -Z: TL_b, BR_b, BL_b
        indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    // --- Bottom quad (-Y) ---
    // Vertices: BL_f, BR_f, BR_b, BL_b (CCW from -Y)
    {
        let base = vertices.len() as u32;
        for &v in &[bl_f, br_f, br_b, bl_b] {
            vertices.push(v);
            normals.push(Vec3::NEG_Y);
        }
        uvs.extend_from_slice(&[[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    // --- Left face (-X, vertical) ---
    // Vertices: TL_f, BL_f, BL_b, TL_b (CCW from -X)
    {
        let base = vertices.len() as u32;
        for &v in &[tl_b, bl_b, bl_f, tl_f] {
            vertices.push(v);
            normals.push(Vec3::NEG_X);
        }
        uvs.extend_from_slice(&[[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    // --- Slope face (hypotenuse) ---
    // Vertices: TL_f, TL_b, BR_b, BR_f (CCW from outside/slope normal direction)
    {
        let base = vertices.len() as u32;
        for &v in &[tl_f, tl_b, br_b, br_f] {
            vertices.push(v);
            normals.push(slope_n);
        }
        uvs.extend_from_slice(&[[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    Mesh { vertices, normals, uvs, indices }
}

/// Generate a flat plane mesh in the XZ plane at Y=0.
///
/// `size` is `[width_x, depth_z]`. The plane is centered at origin with 4 vertices,
/// 2 triangles, and all normals pointing up (+Y).
///
/// # Examples
///
/// ```
/// use particle_core::mesh_gen::generate_plane;
///
/// let mesh = generate_plane([2.0, 3.0]);
/// assert_eq!(mesh.vertices.len(), 4);
/// assert_eq!(mesh.indices.len(), 6);
/// ```
pub fn generate_plane(size: [f32; 2]) -> Mesh {
    let hx = size[0] * 0.5;
    let hz = size[1] * 0.5;

    let vertices = vec![
        Vec3::new(-hx, 0.0, -hz),
        Vec3::new(hx, 0.0, -hz),
        Vec3::new(hx, 0.0, hz),
        Vec3::new(-hx, 0.0, hz),
    ];
    let normals = vec![Vec3::Y; 4];
    let uvs = vec![[0.0f32, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let indices = vec![0, 1, 2, 0, 2, 3];

    Mesh { vertices, normals, uvs, indices }
}
