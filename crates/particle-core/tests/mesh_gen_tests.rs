use glam::Vec3;
use particle_core::mesh_gen::{generate_box, generate_cylinder, generate_sphere};

#[test]
fn test_box_generates_correct_vertex_count() {
    let mesh = generate_box(Vec3::new(2.0, 1.0, 0.5));
    assert_eq!(mesh.vertices.len(), 24);
    assert_eq!(mesh.normals.len(), 24);
    assert_eq!(mesh.uvs.len(), 24);
    assert_eq!(mesh.indices.len(), 36);
}

#[test]
fn test_box_bounding_box_matches_size() {
    let mesh = generate_box(Vec3::new(2.0, 1.0, 0.5));
    let bb = mesh.bounding_box();
    let size = bb.size();
    assert!((size.x - 2.0).abs() < 1e-5);
    assert!((size.y - 1.0).abs() < 1e-5);
    assert!((size.z - 0.5).abs() < 1e-5);
}

#[test]
fn test_box_is_centered_at_origin() {
    let mesh = generate_box(Vec3::new(2.0, 1.0, 0.5));
    let bb = mesh.bounding_box();
    let center = bb.center();
    assert!(center.x.abs() < 1e-5);
    assert!(center.y.abs() < 1e-5);
    assert!(center.z.abs() < 1e-5);
}

#[test]
fn test_box_normals_are_unit_length() {
    let mesh = generate_box(Vec3::new(1.0, 1.0, 1.0));
    for n in &mesh.normals {
        assert!((n.length() - 1.0).abs() < 1e-5, "Normal {:?} is not unit length", n);
    }
}

#[test]
fn test_box_uvs_are_normalized() {
    let mesh = generate_box(Vec3::new(1.0, 1.0, 1.0));
    for uv in &mesh.uvs {
        assert!(uv[0] >= 0.0 && uv[0] <= 1.0, "UV u={} out of range", uv[0]);
        assert!(uv[1] >= 0.0 && uv[1] <= 1.0, "UV v={} out of range", uv[1]);
    }
}

// --- Cylinder tests ---

#[test]
fn test_cylinder_vertex_count() {
    let segments = 16;
    let mesh = generate_cylinder(0.5, 1.0, segments);
    let expected_verts = (segments + 1) * 2 + (segments + 2) + (segments + 2);
    assert_eq!(mesh.vertices.len(), expected_verts as usize);
}

#[test]
fn test_cylinder_bounding_box() {
    let mesh = generate_cylinder(0.5, 2.0, 32);
    let bb = mesh.bounding_box();
    let size = bb.size();
    assert!((size.x - 1.0).abs() < 0.05, "width {} != 1.0", size.x);
    assert!((size.y - 2.0).abs() < 1e-5, "height {} != 2.0", size.y);
    assert!((size.z - 1.0).abs() < 0.05, "depth {} != 1.0", size.z);
}

#[test]
fn test_cylinder_normals_unit_length() {
    let mesh = generate_cylinder(0.5, 1.0, 16);
    for n in &mesh.normals {
        assert!((n.length() - 1.0).abs() < 1e-4, "Normal {:?} not unit", n);
    }
}

// --- Sphere tests ---

#[test]
fn test_sphere_bounding_box() {
    let mesh = generate_sphere(1.0, 32);
    let bb = mesh.bounding_box();
    let size = bb.size();
    assert!((size.x - 2.0).abs() < 0.1, "x={}", size.x);
    assert!((size.y - 2.0).abs() < 0.1, "y={}", size.y);
    assert!((size.z - 2.0).abs() < 0.1, "z={}", size.z);
}

#[test]
fn test_sphere_normals_unit_length() {
    let mesh = generate_sphere(1.0, 16);
    for n in &mesh.normals {
        assert!((n.length() - 1.0).abs() < 1e-4, "Normal {:?} not unit", n);
    }
}

#[test]
fn test_sphere_vertices_on_surface() {
    let radius = 2.0;
    let mesh = generate_sphere(radius, 16);
    for v in &mesh.vertices {
        let dist = v.length();
        assert!((dist - radius).abs() < 1e-4, "Vertex {:?} dist={} not on surface", v, dist);
    }
}

