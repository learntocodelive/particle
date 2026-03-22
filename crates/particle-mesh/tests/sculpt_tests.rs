use glam::Vec3;
use particle_core::mesh_gen::generate_box;
use particle_mesh::{subdivide, smooth, taper, Axis};

#[test]
fn test_subdivide_quadruples_triangles() {
    let mesh = generate_box(Vec3::ONE);
    let subdiv = subdivide(&mesh);
    assert_eq!(subdiv.indices.len() / 3, mesh.indices.len() / 3 * 4);
}

#[test]
fn test_subdivide_preserves_bounding_box() {
    let mesh = generate_box(Vec3::new(2.0, 1.0, 0.5));
    let subdiv = subdivide(&mesh);
    let bb1 = mesh.bounding_box();
    let bb2 = subdiv.bounding_box();
    assert!(
        (bb1.size().x - bb2.size().x).abs() < 0.01,
        "X size changed: {} vs {}",
        bb1.size().x,
        bb2.size().x
    );
    assert!(
        (bb1.size().y - bb2.size().y).abs() < 0.01,
        "Y size changed: {} vs {}",
        bb1.size().y,
        bb2.size().y
    );
    assert!(
        (bb1.size().z - bb2.size().z).abs() < 0.01,
        "Z size changed: {} vs {}",
        bb1.size().z,
        bb2.size().z
    );
}

#[test]
fn test_smooth_reduces_vertex_spread() {
    let mesh = generate_box(Vec3::ONE);
    let subdiv = subdivide(&mesh);
    let smoothed = smooth(&subdiv, 3, 0.5);
    // After smoothing a subdivided box, it should become more sphere-like.
    // The bounding box should not grow.
    let bb1 = subdiv.bounding_box();
    let bb2 = smoothed.bounding_box();
    assert!(
        bb2.size().x <= bb1.size().x + 0.01,
        "Smoothed X grew: {} > {}",
        bb2.size().x,
        bb1.size().x
    );
}

#[test]
fn test_smooth_preserves_vertex_count() {
    let mesh = generate_box(Vec3::ONE);
    let smoothed = smooth(&mesh, 2, 0.3);
    assert_eq!(smoothed.vertices.len(), mesh.vertices.len());
    assert_eq!(smoothed.indices.len(), mesh.indices.len());
}

#[test]
fn test_taper_narrows_top() {
    let mesh = generate_box(Vec3::new(1.0, 2.0, 1.0));
    let tapered = taper(&mesh, Axis::Y, 0.0);
    let bb = mesh.bounding_box();
    for v in &tapered.vertices {
        if (v.y - bb.max.y).abs() < 0.01 {
            assert!(v.x.abs() < 0.01, "Top vertex x={} should be ~0", v.x);
            assert!(v.z.abs() < 0.01, "Top vertex z={} should be ~0", v.z);
        }
    }
}

#[test]
fn test_taper_factor_one_no_change() {
    let mesh = generate_box(Vec3::ONE);
    let tapered = taper(&mesh, Axis::Y, 1.0);
    for (orig, tap) in mesh.vertices.iter().zip(tapered.vertices.iter()) {
        assert!((orig.x - tap.x).abs() < 1e-5);
        assert!((orig.y - tap.y).abs() < 1e-5);
        assert!((orig.z - tap.z).abs() < 1e-5);
    }
}

#[test]
fn test_normals_valid_after_subdivide() {
    let mesh = generate_box(Vec3::ONE);
    let subdiv = subdivide(&mesh);
    for n in &subdiv.normals {
        assert!(
            (n.length() - 1.0).abs() < 0.01,
            "Normal {:?} not unit length (len={})",
            n,
            n.length()
        );
    }
}
