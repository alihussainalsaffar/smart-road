// tunables live here so I'm not hunting through the logic every time I
// want to nudge a number

// window is a square, junction sits dead center
pub const WINDOW: f32 = 1000.0;
pub const CENTER: f32 = 500.0;

// the box - the middle square where lanes can actually cross paths
pub const BOX_MIN: f32 = 380.0;
pub const BOX_MAX: f32 = 620.0;

pub const CAR_LEN: f32 = 40.0;
pub const CAR_WID: f32 = 20.0;

// three cruise speeds in px/s - subject wants at least 3, these are it
pub const V_FAST: f32 = 240.0;
pub const V_MED: f32 = 140.0;
pub const V_TURN: f32 = 110.0;

// real accel/braking so cars ease into speed changes instead of snapping
// (this is the acceleration bonus)
pub const ACCEL: f32 = 260.0;
pub const BRAKE: f32 = 420.0;

// bumper-to-bumper gap kept in a lane, has to be strictly positive
pub const SAFE_GAP: f32 = 15.0;

// how far out a car starts asking the intersection for a slot
pub const REQUEST_DIST: f32 = 200.0;
// a bit further out than that, it's already dropped to approach speed
pub const APPROACH_DIST: f32 = 260.0;

// the painted stop line: how far off the box edge it starts, how thick it
// is. gen_assets.rs draws it with these same numbers
pub const STOP_LINE_GAP: f32 = 3.0;
pub const STOP_LINE_THICK: f32 = 5.0;

// how far before the box a waiting car's center stops. sprites are drawn
// centered, so skipping the half-length term parks the nose past the paint
// and inside the junction - which is what it used to do
pub const STOP_MARGIN: f32 = CAR_LEN / 2.0 + STOP_LINE_GAP + STOP_LINE_THICK;

// two car centers closer than this = logged as a close call
pub const CLOSE_CALL_DIST: f32 = 32.0;

// don't spawn a car on top of one that's still sitting in the lane
pub const SPAWN_CLEAR: f32 = 90.0;
// min gap between two spawns from the same key, stops spam stacking
pub const KEY_COOLDOWN: f64 = 0.25;
// gap between auto-spawns while R mode is on
pub const AUTO_INTERVAL: f64 = 0.35;
