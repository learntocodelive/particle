use glam::Vec3;
use particle_core::mesh_gen::{generate_box, generate_sphere};
use particle_optimizer::{generate_lod, optimize_vertex_cache, simplify_mesh};

#[test]
fn test_simplify_reduces_triangles() {
    let mesh = generate_sphere(1.0, 32);
    let original_tris = mesh.indices.len() / 3;
    let simplified = simplify_mesh(&mesh, 0.5);
    let simplified_tris = simplified.indices.len() / 3;
    assert!(
        simplified_tris < original_tris,
        "Expected fewer triangles: {} vs {}",
        simplified_tris,
        original_tris
    );
}

#[test]
fn test_simplify_ratio_one_returns_original() {
    let mesh = generate_box(Vec3::ONE);
    let simplified = simplify_mesh(&mesh, 1.0);
    assert_eq!(simplified.indices.len(), mesh.indices.len());
}

#[test]
fn test_simplify_preserves_valid_mesh() {
    let mesh = generate_sphere(1.0, 16);
    let simplified = simplify_mesh(&mesh, 0.3);
    // All indices should be in bounds
    for &idx in &simplified.indices {
        assert!(
            (idx as usize) < simplified.vertices.len(),
            "Index {} out of bounds ({})",
            idx,
            simplified.vertices.len()
        );
    }
    assert_eq!(simplified.normals.len(), simplified.vertices.len());
    assert_eq!(simplified.uvs.len(), simplified.vertices.len());
}

#[test]
fn test_generate_lod_3_levels() {
    let mesh = generate_sphere(1.0, 32);
    let lod = generate_lod(&mesh, 3);
    assert_eq!(lod.levels.len(), 3);
    // LOD 0 should be original
    assert_eq!(lod.levels[0].indices.len(), mesh.indices.len());
    // Each level should have fewer or equal triangles
    for i in 1..lod.levels.len() {
        assert!(
            lod.levels[i].indices.len() <= lod.levels[i - 1].indices.len(),
            "LOD {} ({}) should have <= triangles than LOD {} ({})",
            i,
            lod.levels[i].indices.len() / 3,
            i - 1,
            lod.levels[i - 1].indices.len() / 3
        );
    }
}

#[test]
fn test_optimize_vertex_cache_preserves_geometry() {
    let mesh = generate_box(Vec3::ONE);
    let optimized = optimize_vertex_cache(&mesh);
    // Same number of indices
    assert_eq!(optimized.indices.len(), mesh.indices.len());
    // Same or fewer vertices (unreferenced vertices removed)
    assert!(optimized.vertices.len() <= mesh.vertices.len());
    // Bounding box should be the same
    let bb1 = mesh.bounding_box();
    let bb2 = optimized.bounding_box();
    assert!((bb1.size().x - bb2.size().x).abs() < 0.01);
}

#[test]
fn test_optimize_vertex_cache_valid_indices() {
    let mesh = generate_sphere(1.0, 16);
    let optimized = optimize_vertex_cache(&mesh);
    for &idx in &optimized.indices {
        assert!((idx as usize) < optimized.vertices.len());
    }
}
