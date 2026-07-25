// one autonomous vehicle, locked onto one of the 12 paths for its whole life

use crate::config::*;
use crate::path::{Path, Route};

pub struct Vehicle {
    pub id: u32,
    pub path: usize,
    // how far along the path we've travelled
    pub s: f32,
    // current speed, px/s
    pub v: f32,
    // which sprite color to draw
    pub color: usize,
    // has the intersection manager given us the go-ahead?
    pub granted: bool,
    // when we first asked for a reservation - used for FCFS ordering
    pub requested_at: Option<f64>,
    // spawn time. the algorithm "sees" the car the moment it exists, so
    // this doubles as when the crossing-time clock starts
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

    // figures out the speed we're aiming for this frame, then eases
    // toward it with real acceleration/braking instead of just snapping
    // there (that's the acceleration bonus).
    //
    // gap_ahead is (distance to the bumper of the car in front on this
    // same path, that car's speed) - distance is infinity if the lane
    // ahead is clear
    pub fn step(&mut self, path: &Path, gap_ahead: (f32, f32), dt: f32) {
        let mut target = self.target_velocity(path);

        // don't rear-end the car in front: cap our speed so that braking flat
        // out we'd be down to its speed by the time the spare gap is used up.
        // v_f^2 = v_ahead^2 + 2*a*d. adding the two terms instead (the old
        // way) closes way too fast on a leader that's braking hard
        let (gap, ahead_v) = gap_ahead;
        if gap.is_finite() {
            let usable = (gap - SAFE_GAP).max(0.0);
            let follow_cap = (ahead_v * ahead_v + 2.0 * BRAKE * usable).sqrt();
            target = target.min(follow_cap);
        }

        // no reservation yet? then we need to be able to stop dead at the line
        if !self.granted {
            let stop_at = path.entry_s - STOP_MARGIN;
            if self.s < stop_at {
                let distance = stop_at - self.s;
                let stop_cap = (2.0 * BRAKE * distance).sqrt();
                target = target.min(stop_cap);
            } else {
                target = 0.0; // sitting right at the line, hold still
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
        // inside the box: straights keep cruising fast, turns slow down
        if self.s >= path.entry_s && self.s <= path.exit_s {
            return match path.route {
                Route::Straight => V_FAST,
                _ => V_TURN,
            };
        }
        // easing off early on approach gives the reservation logic time to
        // actually react before we're at the line
        if self.s < path.entry_s && path.entry_s - self.s < APPROACH_DIST {
            return V_MED;
        }
        V_FAST
    }

    // true once we're close enough that the manager actually has to make
    // a call on us
    pub fn wants_reservation(&self, path: &Path) -> bool {
        !self.granted && self.s >= path.entry_s - REQUEST_DIST && self.s < path.exit_s
    }

    pub fn done(&self, path: &Path) -> bool {
        self.s >= path.total
    }
}
