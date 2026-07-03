//! A single autonomous vehicle following one of the 12 paths.

use crate::config::*;
use crate::path::{Path, Route};

pub struct Vehicle {
    pub id: u32,
    pub path: usize,
    /// Distance travelled along the path.
    pub s: f32,
    /// Current velocity in px/s.
    pub v: f32,
    /// Index of the sprite color.
    pub color: usize,
    /// Whether the intersection granted this vehicle a reservation.
    pub granted: bool,
    /// When the vehicle first asked for a reservation (for FCFS ordering).
    pub requested_at: Option<f64>,
    /// Spawn timestamp: the smart algorithm sees the car immediately, so
    /// this is where its crossing time starts counting.
    pub spawned_at: f64,
}

impl Vehicle {
    pub fn new(id: u32, path: usize, color: usize, now: f64) -> Self {
        Self {
            id,
            path,
            s: 0.0,
            v: V_MED,
            color,
            granted: false,
            requested_at: None,
            spawned_at: now,
        }
    }

    /// Pick the velocity the vehicle aims for this frame, then integrate
    /// with finite acceleration/braking (bonus: no instant speed jumps).
    ///
    /// `gap_ahead`: distance to the rear bumper of the vehicle in front on
    /// the same path (f32::INFINITY when the lane ahead is free) and that
    /// vehicle's velocity.
    pub fn step(&mut self, path: &Path, gap_ahead: (f32, f32), dt: f32) {
        let mut target = self.target_velocity(path);

        // Keep the safety distance to the car ahead: cap the velocity so we
        // can always brake down to its speed within the available gap.
        let (gap, ahead_v) = gap_ahead;
        if gap.is_finite() {
            let usable = (gap - SAFE_GAP).max(0.0);
            let follow_cap = ahead_v + (2.0 * BRAKE * usable).sqrt() * 0.85;
            target = target.min(follow_cap);
        }

        // Without a reservation the vehicle must be able to stop at the line.
        if !self.granted {
            let stop_at = path.entry_s - STOP_MARGIN;
            if self.s < stop_at {
                let distance = stop_at - self.s;
                let stop_cap = (2.0 * BRAKE * distance).sqrt();
                target = target.min(stop_cap);
            } else {
                target = 0.0; // at the line, hold still
            }
        }

        if self.v < target {
            self.v = (self.v + ACCEL * dt).min(target);
        } else {
            self.v = (self.v - BRAKE * dt).max(target).max(0.0);
        }
        self.s += self.v * dt;
    }

    fn target_velocity(&self, path: &Path) -> f32 {
        // Inside the box: turns are taken at turn speed, straights fast.
        if self.s >= path.entry_s && self.s <= path.exit_s {
            return match path.route {
                Route::Straight => V_FAST,
                _ => V_TURN,
            };
        }
        // Slowing down on approach so the reservation check has time.
        if self.s < path.entry_s && path.entry_s - self.s < APPROACH_DIST {
            return V_MED;
        }
        V_FAST
    }

    /// The vehicle is close enough for the algorithm to need a decision.
    pub fn wants_reservation(&self, path: &Path) -> bool {
        !self.granted && self.s >= path.entry_s - REQUEST_DIST && self.s < path.exit_s
    }

    pub fn done(&self, path: &Path) -> bool {
        self.s >= path.total
    }
}
