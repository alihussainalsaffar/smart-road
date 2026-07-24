// the 12 lanes of the intersection (4 approaches x 3 routes each), stored
// as densely sampled polylines. positions/headings come from a lookup by
// travelled distance - that's the trick that makes the turning animation
// work without any extra code

use crate::config::*;
use macroquad::math::Vec2;

pub const PATH_COUNT: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    South,
    East,
    North,
    West,
}

pub const DIRECTIONS: [Direction; 4] =
    [Direction::South, Direction::East, Direction::North, Direction::West];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Right,
    Straight,
    Left,
}

pub const ROUTES: [Route; 3] = [Route::Right, Route::Straight, Route::Left];

pub struct Path {
    pub direction: Direction,
    pub route: Route,
    points: Vec<Vec2>,
    // running total of distance up to each point, same length as points
    cumulative: Vec<f32>,
    pub total: f32,
    // travelled distance where this lane enters/leaves the box
    pub entry_s: f32,
    pub exit_s: f32,
}

impl Path {
    // where is the car, and which way is it facing, after walking `s`
    // pixels along this lane
    pub fn at(&self, s: f32) -> (Vec2, f32) {
        let s = s.clamp(0.0, self.total);
        // binary search for the segment that contains s - cumulative is
        // sorted since distance only grows, so this works fine
        let mut low = 0;
        let mut high = self.cumulative.len() - 1;
        while low + 1 < high {
            let mid = (low + high) / 2;
            if self.cumulative[mid] <= s {
                low = mid;
            } else {
                high = mid;
            }
        }
        let a = self.points[low];
        let b = self.points[high];
        let span = self.cumulative[high] - self.cumulative[low];
        let t = if span > 0.0 {
            (s - self.cumulative[low]) / span
        } else {
            0.0
        };
        let position = a + (b - a) * t;
        let tangent = b - a;
        (position, tangent.y.atan2(tangent.x))
    }

    // just the points that fall inside the box - all conflict_matrix
    // actually needs
    fn points_inside_box(&self) -> Vec<Vec2> {
        self.points
            .iter()
            .copied()
            .filter(|p| inside_box(*p))
            .collect()
    }
}

fn inside_box(p: Vec2) -> bool {
    p.x >= BOX_MIN && p.x <= BOX_MAX && p.y >= BOX_MIN && p.y <= BOX_MAX
}

// builds all 12 lanes. only the 3 south-approach ones are hand written,
// the rest come from rotating those 90 degrees at a time - saves typing
// out 4 near-identical sets of coordinates and keeps them consistent
pub fn build_paths() -> Vec<Path> {
    let mut paths = Vec::with_capacity(PATH_COUNT);
    for (turns, direction) in DIRECTIONS.iter().enumerate() {
        for route in ROUTES {
            let mut points = base_path(route);
            for point in &mut points {
                *point = rotate_times(*point, turns);
            }
            paths.push(finish(points, *direction, route));
        }
    }
    paths
}

// rotates a point 90deg around the window center, `times` times. one
// rotation turns "south approach" into "east approach", and so on
fn rotate_times(mut p: Vec2, times: usize) -> Vec2 {
    for _ in 0..times {
        p = Vec2::new(p.y, 2.0 * CENTER - p.x);
    }
    p
}

// the south approach (cars driving up the screen). lane centers are
// 520 for left, 560 straight, 600 right
fn base_path(route: Route) -> Vec<Vec2> {
    let mut points = Vec::new();
    match route {
        Route::Straight => {
            sample_segment(&mut points, v(560.0, WINDOW + 40.0), v(560.0, -40.0));
        }
        Route::Left => {
            // straight up to the box, wide arc to the west, then out
            sample_segment(&mut points, v(520.0, WINDOW + 40.0), v(520.0, BOX_MAX));
            sample_arc(
                &mut points,
                v(BOX_MIN, BOX_MAX),
                140.0,
                0.0,
                -std::f32::consts::FRAC_PI_2,
            );
            sample_segment(&mut points, v(BOX_MIN, 480.0), v(-40.0, 480.0));
        }
        Route::Right => {
            // tight corner clip to the east - barely enters the box at all
            sample_segment(&mut points, v(600.0, WINDOW + 40.0), v(600.0, BOX_MAX));
            sample_arc(
                &mut points,
                v(BOX_MAX, BOX_MAX),
                20.0,
                std::f32::consts::PI,
                1.5 * std::f32::consts::PI,
            );
            sample_segment(&mut points, v(BOX_MAX, 600.0), v(WINDOW + 40.0, 600.0));
        }
    }
    points
}

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

const STEP: f32 = 2.0;

fn sample_segment(out: &mut Vec<Vec2>, from: Vec2, to: Vec2) {
    let length = from.distance(to);
    let steps = (length / STEP).ceil().max(1.0) as usize;
    for i in 0..=steps {
        out.push(from + (to - from) * (i as f32 / steps as f32));
    }
}

fn sample_arc(out: &mut Vec<Vec2>, center: Vec2, radius: f32, from: f32, to: f32) {
    let length = radius * (to - from).abs();
    let steps = (length / STEP).ceil().max(2.0) as usize;
    for i in 0..=steps {
        let angle = from + (to - from) * (i as f32 / steps as f32);
        out.push(center + radius * Vec2::new(angle.cos(), angle.sin()));
    }
}

fn finish(points: Vec<Vec2>, direction: Direction, route: Route) -> Path {
    let mut cumulative = Vec::with_capacity(points.len());
    let mut total = 0.0;
    for (i, point) in points.iter().enumerate() {
        if i > 0 {
            total += point.distance(points[i - 1]);
        }
        cumulative.push(total);
    }

    // where does this lane first/last touch the box - derived from the
    // actual points instead of typed in by hand, so it can't drift out
    // of sync if the geometry above changes
    let entry_s = points
        .iter()
        .position(|p| inside_box(*p))
        .map(|i| cumulative[i])
        .unwrap_or(total);
    let exit_s = points
        .iter()
        .rposition(|p| inside_box(*p))
        .map(|i| cumulative[i])
        .unwrap_or(total);

    Path {
        direction,
        route,
        points,
        cumulative,
        total,
        entry_s,
        exit_s,
    }
}

// works out, purely from geometry, which lane pairs could actually hit
// each other inside the box. two lanes conflict if any of their in-box
// points come within a car diagonal of each other. same-approach lanes
// are just parallel neighbors and get skipped - never a conflict
pub fn conflict_matrix(paths: &[Path]) -> Vec<Vec<bool>> {
    const CONFLICT_DIST: f32 = 36.0;

    let inside: Vec<Vec<Vec2>> = paths.iter().map(|p| p.points_inside_box()).collect();
    let mut matrix = vec![vec![false; paths.len()]; paths.len()];

    for i in 0..paths.len() {
        for j in (i + 1)..paths.len() {
            if paths[i].direction == paths[j].direction {
                continue;
            }
            let close = inside[i].iter().any(|a| {
                inside[j]
                    .iter()
                    .any(|b| a.distance_squared(*b) < CONFLICT_DIST * CONFLICT_DIST)
            });
            matrix[i][j] = close;
            matrix[j][i] = close;
        }
    }
    matrix
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(paths: &[Path], direction: Direction, route: Route) -> usize {
        paths
            .iter()
            .position(|p| p.direction == direction && p.route == route)
            .unwrap()
    }

    #[test]
    fn twelve_paths_with_box_crossings() {
        let paths = build_paths();
        assert_eq!(paths.len(), 12);
        for path in &paths {
            assert!(path.entry_s > 0.0, "path must start outside the box");
            assert!(path.exit_s > path.entry_s);
            assert!(path.total > path.exit_s);
        }
    }

    #[test]
    fn exits_are_unique_lanes() {
        let paths = build_paths();
        let mut exits: Vec<(i32, i32)> = paths
            .iter()
            .map(|p| {
                let (pos, _) = p.at(p.total);
                ((pos.x / 20.0) as i32, (pos.y / 20.0) as i32)
            })
            .collect();
        exits.sort();
        exits.dedup();
        assert_eq!(exits.len(), 12, "two paths merge into the same exit lane");
    }

    #[test]
    fn opposite_straights_do_not_conflict() {
        let paths = build_paths();
        let matrix = conflict_matrix(&paths);
        let south = find(&paths, Direction::South, Route::Straight);
        let north = find(&paths, Direction::North, Route::Straight);
        assert!(!matrix[south][north]);
    }

    #[test]
    fn crossing_straights_conflict() {
        let paths = build_paths();
        let matrix = conflict_matrix(&paths);
        let south = find(&paths, Direction::South, Route::Straight);
        let east = find(&paths, Direction::East, Route::Straight);
        assert!(matrix[south][east]);
    }

    #[test]
    fn left_turn_conflicts_with_oncoming_straight() {
        let paths = build_paths();
        let matrix = conflict_matrix(&paths);
        let south_left = find(&paths, Direction::South, Route::Left);
        let north_straight = find(&paths, Direction::North, Route::Straight);
        assert!(matrix[south_left][north_straight]);
    }

    #[test]
    fn right_turns_never_conflict_with_each_other() {
        let paths = build_paths();
        let matrix = conflict_matrix(&paths);
        for a in DIRECTIONS {
            for b in DIRECTIONS {
                if a == b {
                    continue;
                }
                let i = find(&paths, a, Route::Right);
                let j = find(&paths, b, Route::Right);
                assert!(!matrix[i][j], "{a:?} right vs {b:?} right");
            }
        }
    }

    #[test]
    fn heading_follows_the_turn() {
        let paths = build_paths();
        let left = &paths[find(&paths, Direction::South, Route::Left)];
        let (_, heading_before) = left.at(left.entry_s - 50.0);
        let (_, heading_after) = left.at(left.total - 10.0);
        // heading up the screen first (-pi/2), then west (pi) after the turn
        assert!((heading_before + std::f32::consts::FRAC_PI_2).abs() < 0.05);
        assert!(heading_after.abs() > 3.0);
    }
}
