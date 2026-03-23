//! Binary serialization for Particle production build artifacts.
//!
//! Three formats are supported:
//!
//! - `.pmesh` — compiled mesh with vertices, normals, UVs, indices, and LOD levels.
//! - `.ptex` — texture atlas containing raw RGBA pixel data.
//! - `.pcol` — collision data storing an axis-aligned bounding box (AABB).
//!
//! All multi-byte integers are stored in little-endian byte order.

use std::io::{Cursor, Read};

use glam::Vec3;

use crate::shape::Mesh;
use crate::types::Aabb;

const PMESH_MAGIC: &[u8; 4] = b"PMSH";
const PTEX_MAGIC: &[u8; 4] = b"PTEX";
const PCOL_MAGIC: &[u8; 4] = b"PCOL";
const FORMAT_VERSION: u32 = 1;

// ── .pmesh ────────────────────────────────────────────────────────────────────

/// Serialize one or more LOD mesh levels to the `.pmesh` binary format.
///
/// The resulting bytes can be written directly to a `.pmesh` file and later
/// recovered with [`deserialize_pmesh`].
///
/// # Examples
///
/// ```
/// use glam::Vec3;
/// use particle_core::binary::{serialize_pmesh, deserialize_pmesh};
/// use particle_core::mesh_gen::generate_box;
///
/// let mesh = generate_box(Vec3::ONE);
/// let bytes = serialize_pmesh(&[mesh.clone()]);
/// let levels = deserialize_pmesh(&bytes).unwrap();
/// assert_eq!(levels[0].vertices.len(), mesh.vertices.len());
/// ```
pub fn serialize_pmesh(lod_levels: &[Mesh]) -> Vec<u8> {
    let mut buf = Vec::new();

    // Header (16 bytes)
    buf.extend_from_slice(PMESH_MAGIC);
    buf.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    buf.extend_from_slice(&(lod_levels.len() as u32).to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes()); // reserved

    for mesh in lod_levels {
        let vert_count = mesh.vertices.len() as u32;
        let idx_count = mesh.indices.len() as u32;

        buf.extend_from_slice(&vert_count.to_le_bytes());
        buf.extend_from_slice(&idx_count.to_le_bytes());

        for v in &mesh.vertices {
            buf.extend_from_slice(&v.x.to_le_bytes());
            buf.extend_from_slice(&v.y.to_le_bytes());
            buf.extend_from_slice(&v.z.to_le_bytes());
        }

        for n in &mesh.normals {
            buf.extend_from_slice(&n.x.to_le_bytes());
            buf.extend_from_slice(&n.y.to_le_bytes());
            buf.extend_from_slice(&n.z.to_le_bytes());
        }

        for uv in &mesh.uvs {
            buf.extend_from_slice(&uv[0].to_le_bytes());
            buf.extend_from_slice(&uv[1].to_le_bytes());
        }

        for idx in &mesh.indices {
            buf.extend_from_slice(&idx.to_le_bytes());
        }
    }

    buf
}

/// Deserialize a `.pmesh` binary blob back into LOD mesh levels.
///
/// Returns an error string if the magic bytes are wrong, the version is
/// unsupported, or the data is truncated.
///
/// # Examples
///
/// ```
/// use particle_core::binary::deserialize_pmesh;
///
/// let result = deserialize_pmesh(b"NOPE\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00");
/// assert!(result.is_err());
/// ```
pub fn deserialize_pmesh(data: &[u8]) -> Result<Vec<Mesh>, String> {
    let mut cursor = Cursor::new(data);

    let mut magic = [0u8; 4];
    cursor
        .read_exact(&mut magic)
        .map_err(|e| format!("Failed to read magic: {e}"))?;
    if &magic != PMESH_MAGIC {
        return Err(format!("Invalid PMESH magic: {magic:?}"));
    }

    let version = read_u32(&mut cursor)?;
    if version != FORMAT_VERSION {
        return Err(format!("Unsupported PMESH version: {version}"));
    }

    let lod_count = read_u32(&mut cursor)?;
    let _reserved = read_u32(&mut cursor)?;

    let mut levels = Vec::with_capacity(lod_count as usize);

    for _ in 0..lod_count {
        let vert_count = read_u32(&mut cursor)? as usize;
        let idx_count = read_u32(&mut cursor)? as usize;

        let mut vertices = Vec::with_capacity(vert_count);
        for _ in 0..vert_count {
            let x = read_f32(&mut cursor)?;
            let y = read_f32(&mut cursor)?;
            let z = read_f32(&mut cursor)?;
            vertices.push(Vec3::new(x, y, z));
        }

        let mut normals = Vec::with_capacity(vert_count);
        for _ in 0..vert_count {
            let x = read_f32(&mut cursor)?;
            let y = read_f32(&mut cursor)?;
            let z = read_f32(&mut cursor)?;
            normals.push(Vec3::new(x, y, z));
        }

        let mut uvs = Vec::with_capacity(vert_count);
        for _ in 0..vert_count {
            let u = read_f32(&mut cursor)?;
            let v = read_f32(&mut cursor)?;
            uvs.push([u, v]);
        }

        let mut indices = Vec::with_capacity(idx_count);
        for _ in 0..idx_count {
            indices.push(read_u32(&mut cursor)?);
        }

        levels.push(Mesh { vertices, normals, uvs, indices });
    }

    Ok(levels)
}

// ── .ptex ────────────────────────────────────────────────────────────────────

/// Serialize a texture atlas to the `.ptex` binary format.
///
/// `data` must be exactly `width * height * 4` bytes of RGBA pixel data.
///
/// # Examples
///
/// ```
/// use particle_core::binary::{serialize_ptex, deserialize_ptex};
///
/// // 2×2 texture = 4 pixels × 4 bytes (RGBA) = 16 bytes
/// let pixels: Vec<u8> = (0..16u8).collect();
/// let bytes = serialize_ptex(&pixels, 2, 2);
/// let (decoded, w, h) = deserialize_ptex(&bytes).unwrap();
/// assert_eq!((w, h), (2, 2));
/// assert_eq!(decoded, pixels);
/// ```
pub fn serialize_ptex(data: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut buf = Vec::with_capacity(16 + data.len());
    buf.extend_from_slice(PTEX_MAGIC);
    buf.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    buf.extend_from_slice(&width.to_le_bytes());
    buf.extend_from_slice(&height.to_le_bytes());
    buf.extend_from_slice(data);
    buf
}

/// Deserialize a `.ptex` binary blob back into pixel data and dimensions.
///
/// Returns `(pixels, width, height)` on success.
pub fn deserialize_ptex(data: &[u8]) -> Result<(Vec<u8>, u32, u32), String> {
    let mut cursor = Cursor::new(data);

    let mut magic = [0u8; 4];
    cursor
        .read_exact(&mut magic)
        .map_err(|e| format!("Failed to read magic: {e}"))?;
    if &magic != PTEX_MAGIC {
        return Err(format!("Invalid PTEX magic: {magic:?}"));
    }

    let version = read_u32(&mut cursor)?;
    if version != FORMAT_VERSION {
        return Err(format!("Unsupported PTEX version: {version}"));
    }

    let width = read_u32(&mut cursor)?;
    let height = read_u32(&mut cursor)?;

    let expected_size = (width * height * 4) as usize;
    let mut pixels = vec![0u8; expected_size];
    cursor
        .read_exact(&mut pixels)
        .map_err(|e| format!("Failed to read pixel data: {e}"))?;

    Ok((pixels, width, height))
}

// ── .pcol ────────────────────────────────────────────────────────────────────

/// Serialize an [`Aabb`] to the `.pcol` binary format.
///
/// # Examples
///
/// ```
/// use glam::Vec3;
/// use particle_core::binary::{serialize_pcol, deserialize_pcol};
/// use particle_core::types::Aabb;
///
/// let aabb = Aabb::new(Vec3::NEG_ONE, Vec3::ONE);
/// let bytes = serialize_pcol(&aabb);
/// let decoded = deserialize_pcol(&bytes).unwrap();
/// assert!((decoded.min.x - aabb.min.x).abs() < 1e-6);
/// ```
pub fn serialize_pcol(aabb: &Aabb) -> Vec<u8> {
    let mut buf = Vec::with_capacity(36);
    buf.extend_from_slice(PCOL_MAGIC);
    buf.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes()); // collision type = AABB

    buf.extend_from_slice(&aabb.min.x.to_le_bytes());
    buf.extend_from_slice(&aabb.min.y.to_le_bytes());
    buf.extend_from_slice(&aabb.min.z.to_le_bytes());
    buf.extend_from_slice(&aabb.max.x.to_le_bytes());
    buf.extend_from_slice(&aabb.max.y.to_le_bytes());
    buf.extend_from_slice(&aabb.max.z.to_le_bytes());

    buf
}

/// Deserialize a `.pcol` binary blob back into an [`Aabb`].
pub fn deserialize_pcol(data: &[u8]) -> Result<Aabb, String> {
    let mut cursor = Cursor::new(data);

    let mut magic = [0u8; 4];
    cursor
        .read_exact(&mut magic)
        .map_err(|e| format!("Failed to read magic: {e}"))?;
    if &magic != PCOL_MAGIC {
        return Err(format!("Invalid PCOL magic: {magic:?}"));
    }

    let version = read_u32(&mut cursor)?;
    if version != FORMAT_VERSION {
        return Err(format!("Unsupported PCOL version: {version}"));
    }

    let _col_type = read_u32(&mut cursor)?; // 0 = AABB

    let min = Vec3::new(
        read_f32(&mut cursor)?,
        read_f32(&mut cursor)?,
        read_f32(&mut cursor)?,
    );
    let max = Vec3::new(
        read_f32(&mut cursor)?,
        read_f32(&mut cursor)?,
        read_f32(&mut cursor)?,
    );

    Ok(Aabb::new(min, max))
}

// ── helpers ───────────────────────────────────────────────────────────────────

fn read_u32(cursor: &mut Cursor<&[u8]>) -> Result<u32, String> {
    let mut buf = [0u8; 4];
    cursor
        .read_exact(&mut buf)
        .map_err(|e| format!("Read error: {e}"))?;
    Ok(u32::from_le_bytes(buf))
}

fn read_f32(cursor: &mut Cursor<&[u8]>) -> Result<f32, String> {
    let mut buf = [0u8; 4];
    cursor
        .read_exact(&mut buf)
        .map_err(|e| format!("Read error: {e}"))?;
    Ok(f32::from_le_bytes(buf))
}
