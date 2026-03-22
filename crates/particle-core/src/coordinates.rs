use crate::types::WorldPosition;
use crate::world::WorldConfig;

/// Convert lat/lng/height to local flat XYZ coordinates relative to a reference point.
/// Uses equirectangular approximation (valid for small areas).
/// X = east, Y = up, Z = north.
pub fn world_to_local(
    pos: &WorldPosition,
    reference: &WorldPosition,
    globe_radius: f64,
) -> glam::DVec3 {
    let lat_rad = reference.lat.to_radians();
    let dlat = (pos.lat - reference.lat).to_radians();
    let dlng = (pos.lng - reference.lng).to_radians();

    let x = dlng * globe_radius * lat_rad.cos(); // east
    let z = dlat * globe_radius; // north
    let y = pos.height - reference.height; // up

    glam::DVec3::new(x, y, z)
}

/// Convert local flat XYZ coordinates back to lat/lng/height.
pub fn local_to_world(
    local: &glam::DVec3,
    reference: &WorldPosition,
    globe_radius: f64,
) -> WorldPosition {
    let lat_rad = reference.lat.to_radians();

    let dlng = local.x / (globe_radius * lat_rad.cos());
    let dlat = local.z / globe_radius;

    WorldPosition {
        lat: reference.lat + dlat.to_degrees(),
        lng: reference.lng + dlng.to_degrees(),
        height: reference.height + local.y,
    }
}

/// Calculate great-circle distance between two positions in meters.
pub fn distance(a: &WorldPosition, b: &WorldPosition, globe_radius: f64) -> f64 {
    let lat1 = a.lat.to_radians();
    let lat2 = b.lat.to_radians();
    let dlat = (b.lat - a.lat).to_radians();
    let dlng = (b.lng - a.lng).to_radians();

    let h =
        (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlng / 2.0).sin().powi(2);
    let c = 2.0 * h.sqrt().asin();

    globe_radius * c
}

/// Check if a world position is within the configured land area.
pub fn is_within_land_area(pos: &WorldPosition, config: &WorldConfig) -> bool {
    let center = WorldPosition {
        lat: config.globe.land_area.center.lat,
        lng: config.globe.land_area.center.lng,
        height: 0.0,
    };
    let dist = distance(pos, &center, config.globe.radius);
    dist <= config.globe.land_area.radius
}
