use glam::Vec3;
use particle_core::binary::{
    deserialize_pcol, deserialize_pmesh, deserialize_ptex, serialize_pcol, serialize_pmesh,
    serialize_ptex,
};
use particle_core::mesh_gen::{generate_box, generate_sphere};
use particle_core::types::Aabb;

#[test]
fn test_pmesh_round_trip_single_lod() {
    let mesh = generate_box(Vec3::ONE);
    let data = serialize_pmesh(&[mesh.clone()]);
    let levels = deserialize_pmesh(&data).unwrap();

    assert_eq!(levels.len(), 1);
    assert_eq!(levels[0].vertices.len(), mesh.vertices.len());
    assert_eq!(levels[0].indices.len(), mesh.indices.len());

    for (orig, deser) in mesh.vertices.iter().zip(levels[0].vertices.iter()) {
        assert!((orig.x - deser.x).abs() < 1e-6);
        assert!((orig.y - deser.y).abs() < 1e-6);
        assert!((orig.z - deser.z).abs() < 1e-6);
    }
}

#[test]
fn test_pmesh_round_trip_multiple_lods() {
    let lod0 = generate_sphere(1.0, 32);
    let lod1 = generate_sphere(1.0, 16);
    let lod2 = generate_sphere(1.0, 8);

    let data = serialize_pmesh(&[lod0.clone(), lod1.clone(), lod2.clone()]);
    let levels = deserialize_pmesh(&data).unwrap();

    assert_eq!(levels.len(), 3);
    assert_eq!(levels[0].vertices.len(), lod0.vertices.len());
    assert_eq!(levels[1].vertices.len(), lod1.vertices.len());
    assert_eq!(levels[2].vertices.len(), lod2.vertices.len());
}

#[test]
fn test_pmesh_invalid_magic() {
    let data = b"NOPE\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00";
    let result = deserialize_pmesh(data);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Invalid PMESH magic"));
}

#[test]
fn test_ptex_round_trip() {
    let width = 64u32;
    let height = 64u32;
    let pixels: Vec<u8> = (0..(width * height * 4)).map(|i| (i % 256) as u8).collect();

    let data = serialize_ptex(&pixels, width, height);
    let (decoded_pixels, decoded_w, decoded_h) = deserialize_ptex(&data).unwrap();

    assert_eq!(decoded_w, width);
    assert_eq!(decoded_h, height);
    assert_eq!(decoded_pixels, pixels);
}

#[test]
fn test_ptex_invalid_magic() {
    let result =
        deserialize_ptex(b"NOPE\x01\x00\x00\x00\x40\x00\x00\x00\x40\x00\x00\x00");
    assert!(result.is_err());
}

#[test]
fn test_pcol_round_trip() {
    let aabb = Aabb::new(Vec3::new(-1.5, 0.0, -0.5), Vec3::new(2.0, 3.0, 1.5));
    let data = serialize_pcol(&aabb);
    let decoded = deserialize_pcol(&data).unwrap();

    assert!((decoded.min.x - aabb.min.x).abs() < 1e-6);
    assert!((decoded.min.y - aabb.min.y).abs() < 1e-6);
    assert!((decoded.min.z - aabb.min.z).abs() < 1e-6);
    assert!((decoded.max.x - aabb.max.x).abs() < 1e-6);
    assert!((decoded.max.y - aabb.max.y).abs() < 1e-6);
    assert!((decoded.max.z - aabb.max.z).abs() < 1e-6);
}

#[test]
fn test_pcol_invalid_magic() {
    let result = deserialize_pcol(b"NOPE\x01\x00\x00\x00\x00\x00\x00\x00");
    assert!(result.is_err());
}

#[test]
fn test_pmesh_preserves_uvs() {
    let mesh = generate_box(Vec3::ONE);
    let data = serialize_pmesh(&[mesh.clone()]);
    let levels = deserialize_pmesh(&data).unwrap();

    assert_eq!(levels[0].uvs.len(), mesh.uvs.len());
    for (orig, deser) in mesh.uvs.iter().zip(levels[0].uvs.iter()) {
        assert!((orig[0] - deser[0]).abs() < 1e-6);
        assert!((orig[1] - deser[1]).abs() < 1e-6);
    }
}
