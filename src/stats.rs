//! Simulation statistics, shown in their own window state on Esc.

use std::collections::HashSet;

pub struct Stats {
    /// Vehicles that fully crossed and left the canvas.
    pub passed: u32,
    /// Fastest speed any vehicle ever reached (px/s).
    pub max_velocity: f32,
    /// Slowest speed any vehicle was reduced to (px/s).
    pub min_velocity: f32,
    /// Longest / shortest time (s) from detection to leaving the canvas.
    pub max_time: f64,
    pub min_time: f64,
    /// Pairs of vehicles that violated the safe distance.
    close_pairs: HashSet<(u32, u32)>,
}

impl Stats {
    pub fn new() -> Self {
        Self {
            passed: 0,
            max_velocity: 0.0,
            min_velocity: f32::INFINITY,
            max_time: 0.0,
            min_time: f64::INFINITY,
            close_pairs: HashSet::new(),
        }
    }

    pub fn record_velocity(&mut self, v: f32) {
        self.max_velocity = self.max_velocity.max(v);
        self.min_velocity = self.min_velocity.min(v);
    }

    pub fn record_crossing(&mut self, seconds: f64) {
        self.passed += 1;
        self.max_time = self.max_time.max(seconds);
        self.min_time = self.min_time.min(seconds);
    }

    pub fn record_close_call(&mut self, a: u32, b: u32) {
        self.close_pairs.insert((a.min(b), a.max(b)));
    }

    pub fn close_calls(&self) -> usize {
        self.close_pairs.len()
    }

    pub fn lines(&self) -> Vec<String> {
        let (min_v, min_t, max_t) = if self.passed == 0 && self.min_velocity.is_infinite() {
            (0.0, 0.0, 0.0)
        } else {
            (
                if self.min_velocity.is_finite() { self.min_velocity } else { 0.0 },
                if self.min_time.is_finite() { self.min_time } else { 0.0 },
                self.max_time,
            )
        };
        vec![
            format!("Vehicles that passed the intersection: {}", self.passed),
            format!("Max velocity: {:.0} px/s", self.max_velocity),
            format!("Min velocity: {:.0} px/s", min_v),
            format!("Max crossing time: {:.2} s", max_t),
            format!("Min crossing time: {:.2} s", min_t),
            format!("Close calls: {}", self.close_calls()),
        ]
    }
}
