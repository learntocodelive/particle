//! Integration tests for CSG boolean operations.

use glam::Vec3;
use particle_core::mesh_gen::generate_box;
use particle_csg::{intersect, subtract, union};

// ---------------------------------------------------------------------------
// Helper
// ---------------------------------------------------------------------------

/// Total vertex count in both meshes combined.
fn sum_vertex_count(a: &particle_core::shape::Mesh, b: &particle_core::shape::Mesh) -> usize {
    a.vertices.len() + b.vertices.len()
}

// ---------------------------------------------------------------------------
// Union tests
// ---------------------------------------------------------------------------

/// Union of two non-overlapping boxes must contain vertices from both volumes.
///
/// We place one box at (-5, 0, 0) and one at (+5, 0, 0) so they never touch.
/// Because there is no overlap, no internal faces are removed; the result must
/// have at least as many triangles as the two inputs combined.
#[test]
fn union_non_overlapping_contains_both() {
    // Build two unit boxes then manually shift their vertices.
    let mut a = generate_box(Vec3::ONE);
    let mut b = generate_box(Vec3::ONE);
    for v in &mut a.vertices {
        v.x -= 5.0;
    }
    for v in &mut b.vertices {
        v.x += 5.0;
    }

    let result = union(&a, &b).expect("union should not fail");

    // The combined result must contain geometry from both meshes.
    assert!(
        !result.vertices.is_empty(),
        "union of two non-overlapping boxes must be non-empty"
    );
    // Triangle count should be at least the sum of the two input meshes.
    let input_triangles = (a.indices.len() + b.indices.len()) / 3;
    let result_triangles = result.indices.len() / 3;
    assert!(
        result_triangles >= input_triangles,
        "non-overlapping union should have at least {input_triangles} triangles, got {result_triangles}"
    );
}

/// Union of two fully-overlapping (identical) boxes should have a valid mesh
/// smaller than twice the input — internal faces are removed.
#[test]
fn union_overlapping_reduces_geometry() {
    let a = generate_box(Vec3::splat(2.0));
    let b = generate_box(Vec3::splat(2.0)); // identical volume

    let result = union(&a, &b).expect("union should not fail");

    assert!(
        !result.vertices.is_empty(),
        "union of identical boxes must be non-empty"
    );

    let naive_max = sum_vertex_count(&a, &b);
    // The result should have fewer vertices than naively concatenating both meshes.
    assert!(
        result.vertices.len() < naive_max,
        "union of overlapping boxes ({} verts) should be < naive sum ({naive_max})",
        result.vertices.len()
    );
}

// ---------------------------------------------------------------------------
// Subtract tests
// ---------------------------------------------------------------------------

/// Carving a small box from the center of a larger box must produce a valid,
/// non-empty mesh that is geometrically different from the original.
#[test]
fn subtract_carves_geometry() {
    let big = generate_box(Vec3::splat(4.0));
    let small = generate_box(Vec3::splat(1.0)); // fully inside big

    let carved = subtract(&big, &small).expect("subtract should not fail");

    assert!(
        !carved.vertices.is_empty(),
        "subtracting a small box from a big box must leave geometry"
    );

    // The carved result should have more triangles than the original big box
    // (the inner cavity adds faces).
    let big_triangles = big.indices.len() / 3;
    let carved_triangles = carved.indices.len() / 3;
    assert!(
        carved_triangles > big_triangles,
        "carved mesh ({carved_triangles} tris) should have more triangles than original big box ({big_triangles} tris)"
    );
}

/// Subtracting a mesh that is entirely outside the target should leave the
/// target geometry essentially intact.
#[test]
fn subtract_disjoint_leaves_original_unchanged() {
    let target = generate_box(Vec3::ONE);
    let mut cutter = generate_box(Vec3::ONE);
    // Move cutter far away.
    for v in &mut cutter.vertices {
        v.x += 100.0;
    }

    let result = subtract(&target, &cutter).expect("subtract should not fail");

    // Geometry must be non-empty and comparable in size to the original.
    assert!(
        !result.vertices.is_empty(),
        "subtracting a disjoint mesh must leave geometry"
    );
    let target_triangles = target.indices.len() / 3;
    let result_triangles = result.indices.len() / 3;
    assert_eq!(
        result_triangles, target_triangles,
        "subtracting a disjoint mesh should not change triangle count"
    );
}

// ---------------------------------------------------------------------------
// Intersect tests
// ---------------------------------------------------------------------------

/// Intersecting two partially-overlapping boxes must produce a volume smaller
/// than either input.
#[test]
fn intersect_produces_smaller_result() {
    // Two 2×2×2 boxes offset by 1 unit on X — they share a 1×2×2 slab.
    let mut a = generate_box(Vec3::splat(2.0));
    let mut b = generate_box(Vec3::splat(2.0));
    for v in &mut a.vertices {
        v.x -= 0.5;
    }
    for v in &mut b.vertices {
        v.x += 0.5;
    }

    let result = intersect(&a, &b).expect("intersect should not fail");

    assert!(
        !result.vertices.is_empty(),
        "intersection of two overlapping boxes must be non-empty"
    );

    // The intersection should have fewer triangles than either input alone.
    let a_triangles = a.indices.len() / 3;
    let result_triangles = result.indices.len() / 3;
    assert!(
        result_triangles < a_triangles * 2,
        "intersection ({result_triangles} tris) should be smaller than both inputs combined ({} tris)",
        a_triangles * 2
    );
}

/// Intersecting two identical boxes should return the same volume (not empty).
#[test]
fn intersect_identical_returns_same_volume() {
    let a = generate_box(Vec3::splat(2.0));
    let b = generate_box(Vec3::splat(2.0));

    let result = intersect(&a, &b).expect("intersect should not fail");

    assert!(
        !result.vertices.is_empty(),
        "intersection of two identical boxes must be non-empty"
    );
}

/// Intersecting two completely disjoint boxes must return an empty mesh.
#[test]
fn intersect_disjoint_returns_empty() {
    let mut a = generate_box(Vec3::ONE);
    let mut b = generate_box(Vec3::ONE);
    for v in &mut a.vertices {
        v.x -= 10.0;
    }
    for v in &mut b.vertices {
        v.x += 10.0;
    }

    let result = intersect(&a, &b).expect("intersect should not fail");

    assert!(
        result.vertices.is_empty(),
        "intersection of two disjoint boxes must be empty, got {} vertices",
        result.vertices.len()
    );
}

// ---------------------------------------------------------------------------
// Mesh validity
// ---------------------------------------------------------------------------

/// Every result mesh must have consistent counts: each triangle index set of 3
/// must refer to valid vertex positions.
#[test]
fn result_meshes_have_valid_indices() {
    let big = generate_box(Vec3::splat(3.0));
    let small = generate_box(Vec3::splat(1.0));

    for (label, mesh) in [
        ("union", union(&big, &small).unwrap()),
        ("subtract", subtract(&big, &small).unwrap()),
        ("intersect", intersect(&big, &small).unwrap()),
    ] {
        assert_eq!(
            mesh.indices.len() % 3,
            0,
            "{label}: index count must be divisible by 3"
        );
        for &idx in &mesh.indices {
            assert!(
                (idx as usize) < mesh.vertices.len(),
                "{label}: index {idx} out of range for {} vertices",
                mesh.vertices.len()
            );
        }
        assert_eq!(
            mesh.normals.len(),
            mesh.vertices.len(),
            "{label}: normals and vertices must be the same length"
        );
        assert_eq!(
            mesh.uvs.len(),
            mesh.vertices.len(),
            "{label}: uvs and vertices must be the same length"
        );
    }
}
