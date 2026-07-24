// simulation stats, shown as their own screen when you hit Esc

use std::collections::HashSet;

pub struct Stats {
    // how many cars made it all the way through and off the canvas
    pub passed: u32,
    // fastest speed any car ever hit, px/s
    pub max_velocity: f32,
    // slowest speed any car was ever slowed to, px/s (will be 0 if
    // anyone had to stop at the line - that's expected, not a bug)
    pub min_velocity: f32,
    // longest / shortest time from being detected to leaving the canvas
    pub max_time: f64,
    pub min_time: f64,
    // pairs of cars that broke the safe distance at some point. a set so
    // one incident that spans several frames still only counts once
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
        // smaller id first so (a, b) and (b, a) land on the same entry
        self.close_pairs.insert((a.min(b), a.max(b)));
    }

    pub fn close_calls(&self) -> usize {
        self.close_pairs.len()
    }

    pub fn lines(&self) -> Vec<String> {
        // if nothing ever ran, min_velocity/min_time are still at their
        // infinity starting value - swap those for 0 so the screen
        // doesn't print "inf" at someone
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
