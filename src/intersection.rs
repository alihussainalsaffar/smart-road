// the smart intersection itself - basically a reservation manager.
//
// cars approaching the box ask for a slot. requests get served oldest
// first: a request only goes through if it doesn't clash with a car
// that's already inside (or already holding a grant), and doesn't clash
// with an OLDER request that's still waiting. that second part is what
// stops a steady stream of straight traffic from starving out a left
// turn forever - once refused, a request "claims" its lane and blocks
// anyone younger. lanes that don't conflict get granted together, which
// is basically the whole reason this beats a plain traffic light.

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
        // lanes currently spoken for - either a car is physically inside
        // the box on them, or it's holding a grant on the way in
        let mut locked: Vec<usize> = Vec::new();
        for vehicle in vehicles.iter() {
            if vehicle.granted && vehicle.s < paths[vehicle.path].exit_s {
                locked.push(vehicle.path);
            }
        }

        // gather everyone asking right now, oldest request first (FCFS)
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

        // lanes an older request already tried for and got refused -
        // this is the anti-starvation bit
        let mut claimed: HashSet<usize> = HashSet::new();

        for index in pending {
            let path = vehicles[index].path;

            let conflicts_locked = locked.iter().any(|&other| self.conflict(path, other));
            // an older waiting car keeps its priority - nobody younger is
            // allowed to sneak through ahead of it, same lane included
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
            // cars in the same lane just follow each other - the safety
            // distance logic in vehicle.rs already handles that, so a
            // whole convoy can be in the box together, no problem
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

        // both ask in the same instant, right before the box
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

        // a northbound straight is already in the box, left turn is waiting
        let mut inside = vehicle_at(1, north, 10.0, &paths);
        inside.granted = true;
        let waiting_left = vehicle_at(2, south_left, -30.0, &paths);
        let mut vehicles = vec![inside, waiting_left];
        manager.update(&mut vehicles, &paths, 1.0);
        assert!(!vehicles[1].granted, "left turn must wait for the box");

        // a younger conflicting straight shows up too - it must NOT cut
        // ahead of the left turn that's been waiting longer
        let newcomer = vehicle_at(3, north, -80.0, &paths);
        vehicles.push(newcomer);
        manager.update(&mut vehicles, &paths, 2.0);
        assert!(!vehicles[2].granted, "newcomer may not starve the left turn");

        // box finally clears - the waiting left turn should go first
        vehicles[0].s = paths[north].exit_s + 60.0;
        manager.update(&mut vehicles, &paths, 3.0);
        assert!(vehicles[1].granted);
        assert!(!vehicles[2].granted);
    }
}
