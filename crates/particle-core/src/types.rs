use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Color representation (linear RGB, 0.0-1.0 per channel).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    pub fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_hex(hex: &str) -> Self {
        let hex = hex.trim_start_matches('#');
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f32 / 255.0;
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f32 / 255.0;
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f32 / 255.0;
        Self { r, g, b, a: 1.0 }
    }
}

/// Axis-aligned bounding box.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }

    pub fn size(&self) -> Vec3 {
        self.max - self.min
    }

    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn volume(&self) -> f32 {
        let s = self.size();
        s.x * s.y * s.z
    }

    pub fn intersects(&self, other: &Aabb) -> bool {
        self.min.x <= other.max.x
            && self.max.x >= other.min.x
            && self.min.y <= other.max.y
            && self.max.y >= other.min.y
            && self.min.z <= other.max.z
            && self.max.z >= other.min.z
    }
}

/// A position in the world using latitude, longitude, and height.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct WorldPosition {
    /// Degrees latitude.
    pub lat: f64,
    /// Degrees longitude.
    pub lng: f64,
    /// Meters above ground (0 = ground level).
    pub height: f64,
}

/// Transform for placing shapes/artifacts in local space.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Vec3,   // Euler angles in degrees
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            scale: Vec3::ONE,
        }
    }
}

impl Transform {
    /// Apply this transform to a point: scale → rotate → translate.
    ///
    /// # Example
    ///
    /// ```
    /// use glam::Vec3;
    /// use particle_core::types::Transform;
    ///
    /// let t = Transform {
    ///     position: Vec3::new(1.0, 0.0, 0.0),
    ///     rotation: Vec3::ZERO,
    ///     scale: Vec3::ONE,
    /// };
    /// let p = t.transform_point(Vec3::new(0.5, 0.0, 0.0));
    /// assert!((p.x - 1.5).abs() < 1e-5);
    /// ```
    pub fn transform_point(&self, point: Vec3) -> Vec3 {
        let scaled = point * self.scale;
        let rotation = glam::Quat::from_euler(
            glam::EulerRot::YXZ,
            self.rotation.y.to_radians(),
            self.rotation.x.to_radians(),
            self.rotation.z.to_radians(),
        );
        rotation * scaled + self.position
    }

    /// Apply rotation only to a direction vector (for normals).
    ///
    /// Position is ignored and the result is normalized. Safe to call with a
    /// zero vector — returns `Vec3::ZERO` in that case.
    ///
    /// # Example
    ///
    /// ```
    /// use glam::Vec3;
    /// use particle_core::types::Transform;
    ///
    /// let t = Transform {
    ///     position: Vec3::new(10.0, 0.0, 0.0),
    ///     rotation: Vec3::ZERO,
    ///     scale: Vec3::ONE,
    /// };
    /// let d = t.transform_direction(Vec3::Y);
    /// assert!((d.length() - 1.0).abs() < 1e-5);
    /// ```
    pub fn transform_direction(&self, dir: Vec3) -> Vec3 {
        let rotation = glam::Quat::from_euler(
            glam::EulerRot::YXZ,
            self.rotation.y.to_radians(),
            self.rotation.x.to_radians(),
            self.rotation.z.to_radians(),
        );
        (rotation * dir).normalize_or_zero()
    }
}
