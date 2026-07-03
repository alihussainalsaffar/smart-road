//! All tunables of the simulation in one place.

/// Window is a square of this size, the intersection sits in the middle.
pub const WINDOW: f32 = 1000.0;
pub const CENTER: f32 = 500.0;

/// The intersection box: where paths can cross each other.
pub const BOX_MIN: f32 = 380.0;
pub const BOX_MAX: f32 = 620.0;

pub const CAR_LEN: f32 = 40.0;
pub const CAR_WID: f32 = 20.0;

/// The three cruise velocities of the autonomous vehicles (px/s).
pub const V_FAST: f32 = 240.0;
pub const V_MED: f32 = 140.0;
pub const V_TURN: f32 = 110.0;

/// Bonus: vehicles accelerate and brake, they never jump between speeds.
pub const ACCEL: f32 = 260.0;
pub const BRAKE: f32 = 420.0;

/// Minimum bumper-to-bumper distance kept between vehicles in a lane.
pub const SAFE_GAP: f32 = 15.0;

/// Distance before the intersection where the algorithm detects a vehicle
/// and it starts requesting a reservation.
pub const REQUEST_DIST: f32 = 200.0;
/// Distance before the intersection where vehicles slow to V_MED.
pub const APPROACH_DIST: f32 = 260.0;
/// How far before the box entry the stop line sits (path distance).
pub const STOP_MARGIN: f32 = 10.0;

/// Two vehicle centers closer than this count as a close call.
pub const CLOSE_CALL_DIST: f32 = 32.0;

/// A new vehicle only spawns when its lane start is clear for this long.
pub const SPAWN_CLEAR: f32 = 90.0;
/// Minimum seconds between two spawns from the same key.
pub const KEY_COOLDOWN: f64 = 0.25;
/// Seconds between automatic spawns while `R` mode is on.
pub const AUTO_INTERVAL: f64 = 0.35;
