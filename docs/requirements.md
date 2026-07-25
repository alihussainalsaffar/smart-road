# Smart Road — Requirements

This document restates the official project requirements
([01-edu / subjects / smart-road](https://github.com/01-edu/public/tree/master/subjects/smart-road))
and maps each one to where it is implemented in this repository. It is the
reference used to build the [audit checklist](audit-checklist.md).

---

## Objective

Build a traffic-control **strategy and simulation** for a cross intersection
**without traffic lights**. All vehicles are autonomous (AVs). The smart
intersection algorithm must let vehicles cross **without any collision** and
with **minimum traffic congestion**.

---

## Functional requirements

### 1. Intersection

- A **cross intersection** with four approaches.
- Each approach has three routes, one per lane:
  - `r` — turn right
  - `s` — go straight
  - `l` — turn left
- Each lane has exactly one outgoing direction (the route is implied by the lane).

> **In this project:** 4 approaches × 3 routes = **12 lanes**, built in
> [`src/path.rs`](../src/path.rs) as densely sampled polylines. The three
> south-approach lanes are hand-defined and the other nine are 90° rotations.

### 2. Vehicles (physics)

1. A vehicle follows the route of its lane and **cannot change lane or route**.
2. Vehicles have **at least 3 different velocities**; the smart system controls them.
3. Vehicles keep a **safety distance** (a strictly positive value) and must never collide.
4. Emergency/other vehicles are out of scope.
5. Physics uses `velocity = distance / time`; each vehicle tracks `time`,
   `distance` and `velocity`.

> **In this project:** [`src/vehicle.rs`](../src/vehicle.rs) integrates
> position each frame. Cruise velocities live in
> [`src/config.rs`](../src/config.rs): `V_FAST = 240`, `V_MED = 140`,
> `V_TURN = 110` px/s, plus `0` when yielding — well over three levels. A
> `SAFE_GAP` of 15 px is enforced by a following model that caps speed so a car
> can always brake to the speed of the car ahead.

### 3. Animation

- Vehicles are rendered from assets and **animated while moving**.
- A turning vehicle must **rotate** so it faces its direction of travel
  (a right-turning car may not stay facing "down" through the corner).

> **In this project:** each lane sample stores a tangent; `Path::at(s)` returns
> both a position and a heading, and [`src/main.rs`](../src/main.rs) draws the
> sprite rotated to that heading, so cars visibly steer through curves.

### 4. Commands

| Key | Requirement |
| --- | ----------- |
| `Arrow Up` | generate a vehicle from **south → north** |
| `Arrow Down` | generate a vehicle from **north → south** |
| `Arrow Right` | generate a vehicle from **west → east** |
| `Arrow Left` | generate a vehicle from **east → west** |
| `R` | continuously generate random vehicles via the game loop |
| `Esc` | end the simulation and open the statistics window |

- Each generated vehicle gets a **random route**.
- **Spamming** a key must not stack vehicles on top of each other.

> **In this project:** `handle_input` in [`src/main.rs`](../src/main.rs) maps the
> keys exactly as above and assigns a random route. Spam is prevented two ways:
> a per-key cooldown (`KEY_COOLDOWN = 0.25 s`) and a lane-clear check
> (`SPAWN_CLEAR`) that refuses a spawn while the lane start is still occupied.

### 5. Statistics (shown on `Esc`)

The statistics window must display:

- Max number of vehicles that passed the intersection
- Max velocity of all vehicles
- Min velocity of all vehicles
- Max time taken to pass the intersection
- Min time taken to pass the intersection
  - Time counts **from detection by the smart algorithm until the vehicle
    leaves the canvas**.
- Close calls (a safe-distance violation between two vehicles)

> **In this project:** [`src/stats.rs`](../src/stats.rs) tracks all of these.
> Crossing time is measured from `spawned_at` (the algorithm sees the car the
> moment it appears) until the vehicle is removed from the canvas. Close calls
> are counted once per unique vehicle pair.

---

## Bonus features

| Bonus | Status in this project |
| ----- | ---------------------- |
| Create your own assets | ✅ [`src/bin/gen_assets.rs`](../src/bin/gen_assets.rs) draws the road and all 5 car sprites and writes them as PNGs with a hand-written, dependency-free PNG encoder. |
| Add more statistics | ✅ Live HUD shows current vehicle count, passed count, close calls and auto-spawn state every frame. |
| Acceleration / deceleration | ✅ Vehicles accelerate (`ACCEL = 260`) and brake (`BRAKE = 420`) at finite rates instead of snapping between speeds. |
| Real-life applicability | Reservation-based intersection management mirrors real AV research (first-come-first-served slot reservation with a conflict graph). |

---

## Tooling notes

- **Language:** Rust (2021 edition).
- **Rendering:** [`macroquad`](https://github.com/not-fl3/macroquad). The subject
  lists `sdl2` as a learning outcome; `macroquad` is an equivalent pure-Rust
  windowing/rendering crate and the audit checklist does not test a specific
  library. See the audit-prep notes if you want to discuss this with the auditor.
- **Tests:** `cargo test` runs 12 unit/integration tests, including a 50-second
  randomized stress test asserting **zero collisions, zero close calls, no
  same-lane overlap and traffic still flowing** (~100 vehicles cross in 50 s).

## How to run

```bash
cargo run --release          # run the simulation
cargo run --bin gen_assets   # regenerate the sprites in assets/
cargo test                   # run the test suite
```
