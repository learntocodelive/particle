use glam::Vec3;
use particle_core::mesh_gen::{
    generate_box, generate_cone, generate_cylinder, generate_mesh, generate_plane, generate_sphere,
    generate_torus, generate_wedge,
};
use particle_core::shape::Form;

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

// --- Cone tests ---

#[test]
fn test_cone_bounding_box() {
    let mesh = generate_cone(0.5, 1.0, 16);
    let bb = mesh.bounding_box();
    assert!((bb.size().y - 1.0).abs() < 1e-5);
    assert!((bb.size().x - 1.0).abs() < 0.05);
}

#[test]
fn test_cone_has_apex_at_top() {
    let mesh = generate_cone(0.5, 1.0, 16);
    let max_y = mesh.vertices.iter().map(|v| v.y).fold(f32::NEG_INFINITY, f32::max);
    assert!((max_y - 0.5).abs() < 1e-5);
}

// --- Torus test ---

#[test]
fn test_torus_bounding_box() {
    let mesh = generate_torus(1.0, 0.25, 16);
    let bb = mesh.bounding_box();
    assert!((bb.size().x - 2.5).abs() < 0.15, "x={}", bb.size().x);
    assert!((bb.size().y - 0.5).abs() < 0.05, "y={}", bb.size().y);
}

// --- Wedge test ---

#[test]
fn test_wedge_vertex_count() {
    let mesh = generate_wedge(Vec3::new(1.0, 1.0, 1.0));
    assert_eq!(mesh.vertices.len(), 18);
}

// --- Plane test ---

#[test]
fn test_plane_is_flat() {
    let mesh = generate_plane([2.0, 3.0]);
    for v in &mesh.vertices {
        assert!((v.y).abs() < 1e-5, "Plane vertex not flat: {:?}", v);
    }
    assert_eq!(mesh.vertices.len(), 4);
    assert_eq!(mesh.indices.len(), 6);
}

// --- generate_mesh dispatcher tests ---

#[test]
fn test_generate_mesh_dispatches_box() {
    let mesh = generate_mesh(&Form::Box { size: Vec3::new(1.0, 1.0, 1.0) }, 16);
    assert_eq!(mesh.vertices.len(), 24);
}

#[test]
fn test_generate_mesh_dispatches_sphere() {
    let mesh = generate_mesh(&Form::Sphere { radius: 1.0 }, 16);
    assert!(!mesh.vertices.is_empty());
}

#[test]
fn test_generate_mesh_dispatches_all_forms() {
    let forms = vec![
        Form::Box { size: Vec3::ONE },
        Form::Cylinder { radius: 0.5, height: 1.0 },
        Form::Sphere { radius: 1.0 },
        Form::Cone { radius: 0.5, height: 1.0 },
        Form::Torus { radius: 1.0, inner_radius: 0.25 },
        Form::Wedge { size: Vec3::ONE },
        Form::Plane { size: [1.0, 1.0] },
    ];
    for form in &forms {
        let mesh = generate_mesh(form, 16);
        assert!(!mesh.vertices.is_empty(), "Empty mesh for {:?}", form);
        assert!(!mesh.indices.is_empty(), "No indices for {:?}", form);
    }
}
