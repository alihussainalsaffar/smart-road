mod config;
mod intersection;
mod path;
mod stats;
mod vehicle;

use macroquad::prelude::*;

use config::*;
use intersection::Manager;
use path::{build_paths, conflict_matrix, Direction, Path, ROUTES};
use stats::Stats;
use vehicle::Vehicle;

fn window_conf() -> Conf {
    Conf {
        window_title: "Smart Road".to_string(),
        window_width: WINDOW as i32,
        window_height: WINDOW as i32,
        window_resizable: false,
        ..Default::default()
    }
}

enum Screen {
    Simulation,
    Statistics,
}

struct Game {
    paths: Vec<Path>,
    manager: Manager,
    vehicles: Vec<Vehicle>,
    stats: Stats,
    next_id: u32,
    auto_spawn: bool,
    last_auto_spawn: f64,
    last_key_spawn: f64,
}

impl Game {
    fn new() -> Self {
        let paths = build_paths();
        let manager = Manager::new(conflict_matrix(&paths));
        Self {
            paths,
            manager,
            vehicles: Vec::new(),
            stats: Stats::new(),
            next_id: 1,
            auto_spawn: false,
            last_auto_spawn: 0.0,
            last_key_spawn: 0.0,
        }
    }

    /// Spawn a vehicle with a random route from the given approach, unless
    /// the lane start is still occupied (prevents stacking when spamming).
    fn spawn(&mut self, direction: Direction, now: f64) {
        let route = ROUTES[rand::gen_range(0, ROUTES.len())];
        let path = self
            .paths
            .iter()
            .position(|p| p.direction == direction && p.route == route)
            .expect("path exists");

        let lane_blocked = self
            .vehicles
            .iter()
            .any(|v| v.path == path && v.s < SPAWN_CLEAR);
        if lane_blocked {
            return;
        }

        let color = rand::gen_range(0, 5);
        self.vehicles
            .push(Vehicle::new(self.next_id, path, color, now));
        self.next_id += 1;
    }

    fn handle_input(&mut self, now: f64) {
        let cooled = now - self.last_key_spawn >= KEY_COOLDOWN;
        let mut spawn_from = None;
        if is_key_pressed(KeyCode::Up) {
            spawn_from = Some(Direction::South);
        } else if is_key_pressed(KeyCode::Down) {
            spawn_from = Some(Direction::North);
        } else if is_key_pressed(KeyCode::Right) {
            spawn_from = Some(Direction::West);
        } else if is_key_pressed(KeyCode::Left) {
            spawn_from = Some(Direction::East);
        }
        if let Some(direction) = spawn_from {
            if cooled {
                self.spawn(direction, now);
                self.last_key_spawn = now;
            }
        }

        if is_key_pressed(KeyCode::R) {
            self.auto_spawn = !self.auto_spawn;
        }
        if self.auto_spawn && now - self.last_auto_spawn >= AUTO_INTERVAL {
            let direction = path::DIRECTIONS[rand::gen_range(0, 4)];
            self.spawn(direction, now);
            self.last_auto_spawn = now;
        }
    }

    fn update(&mut self, dt: f32, now: f64) {
        // The smart intersection decides who may enter the box.
        self.manager.update(&mut self.vehicles, &self.paths, now);

        // Distance to the vehicle ahead in the same lane, for every vehicle.
        let gaps: Vec<(f32, f32)> = self
            .vehicles
            .iter()
            .map(|vehicle| {
                let mut best = (f32::INFINITY, 0.0);
                for other in &self.vehicles {
                    if other.id != vehicle.id
                        && other.path == vehicle.path
                        && other.s > vehicle.s
                    {
                        let gap = other.s - vehicle.s - CAR_LEN;
                        if gap < best.0 {
                            best = (gap, other.v);
                        }
                    }
                }
                best
            })
            .collect();

        for (vehicle, gap) in self.vehicles.iter_mut().zip(gaps) {
            vehicle.step(&self.paths[vehicle.path], gap, dt);
            self.stats.record_velocity(vehicle.v);
        }

        // Close calls: two vehicle centers closer than the safe threshold.
        for i in 0..self.vehicles.len() {
            for j in (i + 1)..self.vehicles.len() {
                let (a, b) = (&self.vehicles[i], &self.vehicles[j]);
                let (pa, _) = self.paths[a.path].at(a.s);
                let (pb, _) = self.paths[b.path].at(b.s);
                if pa.distance(pb) < CLOSE_CALL_DIST {
                    self.stats.record_close_call(a.id, b.id);
                }
            }
        }

        // Remove vehicles that left the canvas and record their timing.
        let paths = &self.paths;
        let stats = &mut self.stats;
        self.vehicles.retain(|vehicle| {
            if vehicle.done(&paths[vehicle.path]) {
                stats.record_crossing(now - vehicle.spawned_at);
                false
            } else {
                true
            }
        });
    }

    fn draw(&self, textures: &Textures) {
        draw_texture(&textures.road, 0.0, 0.0, WHITE);

        for vehicle in &self.vehicles {
            let (position, heading) = self.paths[vehicle.path].at(vehicle.s);
            let texture = &textures.cars[vehicle.color];
            draw_texture_ex(
                texture,
                position.x - CAR_LEN / 2.0,
                position.y - CAR_WID / 2.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(CAR_LEN, CAR_WID)),
                    rotation: heading,
                    ..Default::default()
                },
            );
        }

        // HUD
        let hud = format!(
            "vehicles: {}   passed: {}   close calls: {}   auto [R]: {}",
            self.vehicles.len(),
            self.stats.passed,
            self.stats.close_calls(),
            if self.auto_spawn { "on" } else { "off" },
        );
        draw_rectangle(0.0, 0.0, WINDOW, 26.0, Color::new(0.0, 0.0, 0.0, 0.55));
        draw_text(&hud, 10.0, 18.0, 20.0, WHITE);
        draw_text(
            "arrows: spawn   R: auto   Esc: statistics",
            10.0,
            WINDOW - 10.0,
            18.0,
            Color::new(1.0, 1.0, 1.0, 0.75),
        );
    }
}

struct Textures {
    road: Texture2D,
    cars: Vec<Texture2D>,
}

async fn load_textures() -> Textures {
    let road = load_texture("assets/road.png")
        .await
        .expect("assets/road.png missing - run `cargo run --bin gen_assets`");
    let mut cars = Vec::new();
    for name in ["red", "blue", "green", "yellow", "purple"] {
        let texture = load_texture(&format!("assets/car_{name}.png"))
            .await
            .expect("car texture missing - run `cargo run --bin gen_assets`");
        texture.set_filter(FilterMode::Nearest);
        cars.push(texture);
    }
    Textures { road, cars }
}

fn draw_statistics(stats: &Stats) {
    draw_rectangle(0.0, 0.0, WINDOW, WINDOW, Color::new(0.05, 0.06, 0.08, 1.0));
    let title = "Simulation statistics";
    let size = measure_text(title, None, 40, 1.0);
    draw_text(title, (WINDOW - size.width) / 2.0, 220.0, 40.0, WHITE);

    for (i, line) in stats.lines().iter().enumerate() {
        draw_text(line, 260.0, 300.0 + i as f32 * 46.0, 28.0, WHITE);
    }
    draw_text(
        "Esc: quit    Space: back to the simulation",
        260.0,
        640.0,
        24.0,
        Color::new(1.0, 1.0, 1.0, 0.7),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fifty simulated seconds of dense random traffic: no two vehicles may
    /// ever get close enough to touch, and traffic must keep flowing.
    #[test]
    fn no_collisions_under_heavy_random_traffic() {
        rand::srand(42);
        let mut game = Game::new();
        let dt = 1.0 / 60.0;
        let mut now = 0.0_f64;

        for step in 0..3000 {
            if step % 12 == 0 {
                let direction = path::DIRECTIONS[rand::gen_range(0, 4)];
                game.spawn(direction, now);
            }
            game.update(dt, now);
            now += dt as f64;

            for i in 0..game.vehicles.len() {
                for j in (i + 1)..game.vehicles.len() {
                    let (a, b) = (&game.vehicles[i], &game.vehicles[j]);
                    let (pa, _) = game.paths[a.path].at(a.s);
                    let (pb, _) = game.paths[b.path].at(b.s);
                    let distance = pa.distance(pb);
                    assert!(
                        distance >= 28.0,
                        "vehicles {} and {} are {distance:.1}px apart at t={now:.2}",
                        a.id,
                        b.id
                    );
                }
            }
        }

        assert_eq!(game.stats.close_calls(), 0, "safe distance was violated");
        assert!(
            game.stats.passed > 100,
            "traffic is congested: only {} vehicles passed",
            game.stats.passed
        );
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);
    let textures = load_textures().await;
    let mut game = Game::new();
    let mut screen = Screen::Simulation;

    loop {
        let now = get_time();
        match screen {
            Screen::Simulation => {
                if is_key_pressed(KeyCode::Escape) {
                    screen = Screen::Statistics;
                } else {
                    game.handle_input(now);
                    game.update(get_frame_time().min(0.05), now);
                }
                game.draw(&textures);
            }
            Screen::Statistics => {
                if is_key_pressed(KeyCode::Escape) {
                    break;
                }
                if is_key_pressed(KeyCode::Space) {
                    screen = Screen::Simulation;
                }
                draw_statistics(&game.stats);
            }
        }
        next_frame().await;
    }
}
