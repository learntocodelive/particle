use serde::{Deserialize, Serialize};

/// Configuration for a particle world.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldConfig {
    pub name: String,
    pub globe: GlobeConfig,
    pub sun: SunConfig,
    pub sky: SkyConfig,
    pub gravity: f32,
    pub chunks: ChunkConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobeConfig {
    /// Globe radius in meters (Earth = 6,371,000).
    pub radius: f64,
    /// Default ground material/texture name.
    pub land_cover: String,
    /// Active playable region.
    pub land_area: LandArea,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LandArea {
    pub center: LatLng,
    /// Radius in meters from center.
    pub radius: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct LatLng {
    pub lat: f64,
    pub lng: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SunConfig {
    pub color: String,
    pub intensity: f32,
    /// Seconds for a full day cycle.
    pub day_duration: f32,
    /// Starting time as fraction of day (0-1, 0.25 = sunrise).
    pub start_time: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkyConfig {
    pub sky_type: String,
    pub turbidity: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkConfig {
    /// Meters per chunk side.
    pub size: f32,
    /// How far to load around camera in meters.
    pub load_radius: f32,
    /// Number of LOD levels.
    pub lod_levels: u32,
}

impl WorldConfig {
    /// Create a default Earth-like world.
    ///
    /// # Examples
    ///
    /// ```
    /// use particle_core::world::WorldConfig;
    /// let config = WorldConfig::earth_default("my_world");
    /// assert_eq!(config.name, "my_world");
    /// assert!((config.globe.radius - 6_371_000.0).abs() < 1.0);
    /// ```
    pub fn earth_default(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            globe: GlobeConfig {
                radius: 6_371_000.0,
                land_cover: "grass".into(),
                land_area: LandArea {
                    center: LatLng { lat: 0.0, lng: 0.0 },
                    radius: 5000.0,
                },
            },
            sun: SunConfig {
                color: "#FFF5E1".into(),
                intensity: 1.0,
                day_duration: 1440.0,
                start_time: 0.25,
            },
            sky: SkyConfig {
                sky_type: "atmospheric".into(),
                turbidity: 2.0,
            },
            gravity: 9.81,
            chunks: ChunkConfig {
                size: 100.0,
                load_radius: 500.0,
                lod_levels: 3,
            },
        }
    }

    /// Maximum allowed dimension for a single artifact (1/1000th of circumference).
    pub fn max_artifact_dimension(&self) -> f64 {
        2.0 * std::f64::consts::PI * self.globe.radius / 1000.0
    }
}
