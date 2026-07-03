//! The smart intersection algorithm: a reservation manager.
//!
//! Vehicles approaching the box request a reservation. Requests are served
//! first-come-first-served: a request is granted only when its path
//! conflicts neither with a vehicle already inside (or holding a grant),
//! nor with an *older* pending request. The age rule stops a busy straight
//! flow from starving a waiting left turn, and parallel non-conflicting
//! flows are granted simultaneously, which keeps congestion low.

use std::collections::HashSet;

use crate::path::Path;
use crate::vehicle::Vehicle;

pub struct Manager {
    conflicts: Vec<Vec<bool>>,
}

impl Manager {
    pub fn new(conflicts: Vec<Vec<bool>>) -> Self {
        Self { conflicts }
    }

    pub fn update(&mut self, vehicles: &mut [Vehicle], paths: &[Path], now: f64) {
        // Paths currently locked by vehicles inside the box or holding
        // a grant on their way in.
        let mut locked: Vec<usize> = Vec::new();
        for vehicle in vehicles.iter() {
            if vehicle.granted && vehicle.s < paths[vehicle.path].exit_s {
                locked.push(vehicle.path);
            }
        }

        // Collect pending requests, oldest first (FCFS).
        let mut pending: Vec<usize> = Vec::new(); // indices into `vehicles`
        for (index, vehicle) in vehicles.iter_mut().enumerate() {
            if vehicle.wants_reservation(&paths[vehicle.path]) {
                if vehicle.requested_at.is_none() {
                    vehicle.requested_at = Some(now);
                }
                pending.push(index);
            }
        }
        pending.sort_by(|&a, &b| {
            let ta = vehicles[a].requested_at.unwrap_or(now);
            let tb = vehicles[b].requested_at.unwrap_or(now);
            ta.partial_cmp(&tb)
                .unwrap()
                .then(vehicles[a].id.cmp(&vehicles[b].id))
        });

        // Paths claimed by older requests that could not be granted yet.
        let mut claimed: HashSet<usize> = HashSet::new();

        for index in pending {
            let path = vehicles[index].path;

            let conflicts_locked = locked.iter().any(|&other| self.conflict(path, other));
            // An older waiting vehicle keeps priority: we may not cut in
            // front of it, and vehicles queue within their own lane.
            let conflicts_claimed = claimed
                .iter()
                .any(|&other| other == path || self.conflict(path, other));

            if !conflicts_locked && !conflicts_claimed {
                vehicles[index].granted = true;
                locked.push(path);
            } else {
                claimed.insert(path);
            }
        }
    }

    fn conflict(&self, a: usize, b: usize) -> bool {
        if a == b {
            // Same lane: vehicles follow each other, handled by the
            // safety-distance logic, so a convoy may share the box.
            return false;
        }
        self.conflicts[a][b]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::path::{build_paths, conflict_matrix, Direction, Route};

    fn find(paths: &[crate::path::Path], direction: Direction, route: Route) -> usize {
        paths
            .iter()
            .position(|p| p.direction == direction && p.route == route)
            .unwrap()
    }

    fn vehicle_at(id: u32, path: usize, s: f32, paths: &[crate::path::Path]) -> Vehicle {
        let mut v = Vehicle::new(id, path, 0, 0.0);
        v.s = paths[path].entry_s + s;
        v
    }

    #[test]
    fn conflicting_requests_are_serialized() {
        let paths = build_paths();
        let mut manager = Manager::new(conflict_matrix(&paths));

        let south = find(&paths, Direction::South, Route::Straight);
        let east = find(&paths, Direction::East, Route::Straight);

        // Both ask at the same time, just before the box.
        let mut vehicles = vec![
            vehicle_at(1, south, -50.0, &paths),
            vehicle_at(2, east, -50.0, &paths),
        ];
        manager.update(&mut vehicles, &paths, 1.0);

        let granted: Vec<bool> = vehicles.iter().map(|v| v.granted).collect();
        assert_eq!(granted.iter().filter(|&&g| g).count(), 1);
        assert!(granted[0], "the vehicle with the lower id wins the tie");
    }

    #[test]
    fn parallel_flows_are_granted_together() {
        let paths = build_paths();
        let mut manager = Manager::new(conflict_matrix(&paths));

        let south = find(&paths, Direction::South, Route::Straight);
        let north = find(&paths, Direction::North, Route::Straight);

        let mut vehicles = vec![
            vehicle_at(1, south, -50.0, &paths),
            vehicle_at(2, north, -50.0, &paths),
        ];
        manager.update(&mut vehicles, &paths, 1.0);
        assert!(vehicles.iter().all(|v| v.granted));
    }

    #[test]
    fn older_waiting_vehicle_is_not_starved() {
        let paths = build_paths();
        let mut manager = Manager::new(conflict_matrix(&paths));

        let south_left = find(&paths, Direction::South, Route::Left);
        let north = find(&paths, Direction::North, Route::Straight);

        // A northbound straight is inside the box, a left turn waits.
        let mut inside = vehicle_at(1, north, 10.0, &paths);
        inside.granted = true;
        let waiting_left = vehicle_at(2, south_left, -30.0, &paths);
        let mut vehicles = vec![inside, waiting_left];
        manager.update(&mut vehicles, &paths, 1.0);
        assert!(!vehicles[1].granted, "left turn must wait for the box");

        // A younger conflicting straight now also asks: it must NOT pass
        // the left turn that asked earlier.
        let newcomer = vehicle_at(3, north, -80.0, &paths);
        vehicles.push(newcomer);
        manager.update(&mut vehicles, &paths, 2.0);
        assert!(!vehicles[2].granted, "newcomer may not starve the left turn");

        // Once the box empties the waiting left turn goes first.
        vehicles[0].s = paths[north].exit_s + 60.0;
        manager.update(&mut vehicles, &paths, 3.0);
        assert!(vehicles[1].granted);
        assert!(!vehicles[2].granted);
    }
}
