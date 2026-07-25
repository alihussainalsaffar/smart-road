# smart-road

A simulation of a smart cross intersection for autonomous vehicles — no
traffic lights, no collisions. Written in Rust with
[macroquad](https://github.com/not-fl3/macroquad) for rendering.

## Documentation

- [`docs/requirements.md`](docs/requirements.md) — the project requirements and
  where each one is implemented.
- [`docs/audit-checklist.md`](docs/audit-checklist.md) — every audit question
  with a test method and result.

## Run

```console
cargo run --release
```

The pre-generated sprites live in `assets/`. They are created by the project
itself (own-assets bonus) — regenerate them anytime with:

```console
cargo run --bin gen_assets
```

## Controls

| Key | Action |
| --- | ------ |
| `↑` | spawn a vehicle coming from the **south** |
| `↓` | spawn a vehicle coming from the **north** |
| `→` | spawn a vehicle coming from the **west** |
| `←` | spawn a vehicle coming from the **east** |
| `R` | toggle continuous random vehicle generation |
| `Esc` | open the statistics window (press again to quit, `Space` resumes) |

Every spawned vehicle gets a random route — right, straight or left — and
follows the matching lane. Spamming a key cannot stack vehicles: a lane only
accepts a new car once the previous one has cleared the spawn area, plus a
short cooldown per key.

## The smart intersection algorithm

The intersection is a **reservation manager**:

1. The 12 lanes (4 approaches x 3 routes) are densely sampled curves. At
   startup the simulation computes a 12x12 **conflict matrix**: two lanes
   conflict when they pass within a car's diagonal of each other inside the
   intersection box. Parallel lanes (e.g. opposite straights, all right
   turns) don't conflict and flow simultaneously.
2. A vehicle nearing the box asks for a reservation. Requests are served
   **first-come-first-served**: one is granted only if its lane conflicts
   neither with a vehicle currently inside the box (or holding a grant) nor
   with an *older* pending request — so a stream of straights can never
   starve a waiting left turn.
3. Without a grant, physics caps the vehicle's speed so it can always brake
   to a stop exactly at the stop line; with a grant it accelerates through.

Rear-end safety is separate: each vehicle keeps a safety distance (15 px
bumper-to-bumper) from the car ahead in its lane by capping its speed to
what still lets it brake in the available gap.

### Vehicle physics

`velocity = distance / time`, integrated every frame. Three cruise
velocities — 240 px/s (open road), 140 px/s (approach), 110 px/s (turning) —
plus braking to 0 when yielding. Vehicles **accelerate and brake at finite
rates** (260 / 420 px/s²) instead of jumping between speeds, which is one of
the subject bonuses. Sprites rotate along the lane tangent, so cars visibly
steer through the curve while moving.

## Statistics (`Esc`)

- number of vehicles that passed the intersection
- max / min velocity reached by any vehicle
- max / min time to cross (from detection at spawn until leaving the canvas)
- close calls (safe-distance violations between two vehicles)

## Tests

```console
cargo test
```

12 tests cover the lane geometry (unique exits, conflict-matrix semantics,
turn headings), the reservation manager (serialization of conflicting
requests, parallel grants, starvation protection), the stop-line position
(a waiting vehicle must park behind the paint, never nose-first into the
junction) and a 50-second randomized traffic stress test that asserts
**zero collisions, zero close calls, no same-lane overlap and traffic still
flowing** (~100 vehicles cross in those 50 s).
