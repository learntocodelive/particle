use glam::Vec3;
use particle_core::mesh_gen::generate_box;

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
