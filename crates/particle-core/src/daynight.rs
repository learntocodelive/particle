use glam::Vec3;

/// State of the day/night cycle at a given time.
#[derive(Debug, Clone, Copy)]
pub struct DayNightState {
    /// Time as fraction of day (0-1).
    pub time: f32,
    /// Sun direction (normalized, points toward sun).
    pub sun_direction: Vec3,
    /// Sun color (RGB, 0-1).
    pub sun_color: Vec3,
    /// Sun intensity (0-1).
    pub sun_intensity: f32,
    /// Ambient sky color (RGB, 0-1).
    pub ambient_color: Vec3,
    /// Whether it is currently daytime.
    pub is_day: bool,
}

/// Compute the day/night state for a given time of day.
/// `time` is a fraction of the day (0 = midnight, 0.25 = sunrise, 0.5 = noon, 0.75 = sunset).
pub fn compute_day_night(time: f32) -> DayNightState {
    let time = time.rem_euclid(1.0);
    let angle = time * std::f32::consts::TAU;
    // Shift by -PI/2 so time=0 (midnight) -> sun_y=-1, time=0.5 (noon) -> sun_y=1
    let shifted = angle - std::f32::consts::FRAC_PI_2;

    // Sun position: rises in east, arcs overhead, sets in west
    let sun_y = shifted.sin(); // above horizon when positive
    let sun_x = shifted.cos();

    let is_day = sun_y > -0.1; // slight overlap for twilight
    let sun_intensity = if is_day { sun_y.max(0.0) } else { 0.0 };

    // Sun color shifts from warm (sunrise/sunset) to white (noon)
    let warmth = 1.0 - sun_y.max(0.0); // more warm near horizon
    let sun_color = if is_day {
        Vec3::new(
            1.0,
            0.85 + 0.15 * (1.0 - warmth),
            0.7 + 0.3 * (1.0 - warmth),
        )
    } else {
        Vec3::new(0.1, 0.1, 0.2) // moonlight tint
    };

    // Ambient color: blue sky during day, dark blue at night
    let ambient_color = if is_day {
        let t = sun_intensity;
        Vec3::new(0.1 + 0.3 * t, 0.15 + 0.3 * t, 0.3 + 0.3 * t)
    } else {
        Vec3::new(0.02, 0.02, 0.05)
    };

    let sun_direction = Vec3::new(sun_x, sun_y.max(0.05), 0.3).normalize();

    DayNightState {
        time,
        sun_direction,
        sun_color,
        sun_intensity,
        ambient_color,
        is_day,
    }
}

/// Advance time by delta seconds given a day duration in seconds.
pub fn advance_time(current: f32, delta_seconds: f32, day_duration: f32) -> f32 {
    (current + delta_seconds / day_duration).rem_euclid(1.0)
}
