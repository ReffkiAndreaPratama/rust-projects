//! Racing Pack GUI — balapan top-down dengan sprite mobil CC0 Kenney
//! Racing Pack (car_blue dst.) + objek cone. Hindari lalu lintas, tahan gas.
//! Kontrol: ←/→ atau A/D · ↑ gas · ↓ rem. Contoh: racing-pack-gui [--smoke]

use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, Rng};

const W: f32 = 640.0;
const H: f32 = 560.0;
const ROAD_X0: f32 = 110.0;
const ROAD_X1: f32 = 530.0;
const LANES: [f32; 4] = [165.0, 275.0, 385.0, 475.0];

const CAR_BLUE: &[u8] = include_bytes!("../assets/car-blue.png");
const CAR_RED: &[u8] = include_bytes!("../assets/car-red.png");
const CAR_GREEN: &[u8] = include_bytes!("../assets/car-green.png");
const CAR_YELLOW: &[u8] = include_bytes!("../assets/car-yellow.png");
const CAR_BLACK: &[u8] = include_bytes!("../assets/car-black.png");
const CONE_PNG: &[u8] = include_bytes!("../assets/cone_straight.png");

#[derive(Clone)]
struct TrafficCar {
    x: f32,
    y: f32,
    speed: f32,
    kind: usize,
}

#[derive(Clone, Copy, Default)]
struct Input {
    left: bool,
    right: bool,
    up: bool,
    down: bool,
}

struct Game {
    player_x: f32,
    player_y: f32,
    speed: f32,
    distance_m: f64,
    score: i64,
    lives: i32,
    crashes: usize,
    cars: Vec<TrafficCar>,
    scroll: f32,
    spawn_timer: f32,
    invuln: f32,
    rng: Rng,
    over: bool,
}

impl Game {
    fn new(seed: u64) -> Self {
        Game {
            player_x: W / 2.0,
            player_y: H - 90.0,
            speed: 0.0,
            distance_m: 0.0,
            score: 0,
            lives: 3,
            crashes: 0,
            cars: Vec::new(),
            scroll: 0.0,
            spawn_timer: 0.8,
            invuln: 0.0,
            rng: Rng::new(seed),
            over: false,
        }
    }
    fn step(&mut self, dt: f32, input: Input) {
        if self.over {
            return;
        }
        if self.invuln > 0.0 {
            self.invuln -= dt;
        }
        if input.up {
            self.speed += 260.0 * dt;
        } else if input.down {
            self.speed -= 380.0 * dt;
        } else {
            self.speed -= 60.0 * dt;
        }
        self.speed = self.speed.clamp(0.0, 640.0);
        let steer = 320.0 * dt * (0.35 + self.speed / 640.0 * 0.85);
        if input.left {
            self.player_x -= steer;
        }
        if input.right {
            self.player_x += steer;
        }
        self.player_x = self.player_x.clamp(ROAD_X0 + 26.0, ROAD_X1 - 26.0);
        self.distance_m += self.speed as f64 * dt as f64 * 0.045;
        self.score += (self.speed * dt * 0.02) as i64;
        self.scroll = (self.scroll + self.speed * dt) % 72.0;
        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 && self.speed > 40.0 {
            self.spawn_timer = 0.9 + (self.rng.next_u64() % 100) as f32 / 120.0;
            let lane = LANES[self.rng.below(LANES.len())];
            let blocked = self.cars.iter().any(|c| (c.x - lane).abs() < 30.0 && c.y < 90.0);
            if !blocked {
                self.cars.push(TrafficCar {
                    x: lane + (self.rng.next_u64() % 21) as f32 - 10.0,
                    y: -70.0,
                    speed: 70.0 + (self.rng.next_u64() % 90) as f32,
                    kind: self.rng.below(4),
                });
            }
        }
        let mut i = 0;
        while i < self.cars.len() {
            self.cars[i].y += (self.speed - self.cars[i].speed) * dt;
            if self.cars[i].y > H + 80.0 {
                self.cars.remove(i);
                continue;
            }
            i += 1;
        }
        if self.invuln <= 0.0 {
            let hit = self.cars.iter().any(|c| (c.x - self.player_x).abs() < 44.0 && (c.y - self.player_y).abs() < 80.0);
            if hit {
                self.crashes += 1;
                self.lives -= 1;
                self.speed = 60.0;
                self.invuln = 1.5;
                if self.lives <= 0 {
                    self.lives = 0;
                    self.over = true;
                }
            }
        }
    }
    fn kmh(&self) -> i32 {
        (self.speed * 0.28) as i32
    }
}

fn load_tex(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory(bytes).ok()?;
    let rgba = img.to_rgba8();
    let color = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], &rgba.into_raw());
    Some(ctx.load_texture(name, color, egui::TextureOptions::default()))
}

struct RacingApp {
    game: Game,
    playing: bool,
    last_frame: Instant,
    tex_player: Option<egui::TextureHandle>,
    tex_traffic: Vec<Option<egui::TextureHandle>>,
    tex_cone: Option<egui::TextureHandle>,
}

impl eframe::App for RacingApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.tex_player.is_none() {
            self.tex_player = load_tex(ctx, "car-blue", CAR_BLUE);
            self.tex_traffic = vec![
                load_tex(ctx, "car-red", CAR_RED),
                load_tex(ctx, "car-green", CAR_GREEN),
                load_tex(ctx, "car-yellow", CAR_YELLOW),
                load_tex(ctx, "car-black", CAR_BLACK),
            ];
            self.tex_cone = load_tex(ctx, "cone", CONE_PNG);
        }
        let mut input = Input::default();
        ctx.input(|i| {
            input.left = i.key_down(egui::Key::ArrowLeft) || i.key_down(egui::Key::A);
            input.right = i.key_down(egui::Key::ArrowRight) || i.key_down(egui::Key::D);
            input.up = i.key_down(egui::Key::ArrowUp) || i.key_down(egui::Key::W);
            input.down = i.key_down(egui::Key::ArrowDown) || i.key_down(egui::Key::S);
        });
        if self.playing {
            let dt = self.last_frame.elapsed().as_secs_f32().min(0.05);
            self.last_frame = Instant::now();
            self.game.step(dt, input);
            if self.game.over {
                self.playing = false;
            }
            ctx.request_repaint_after(Duration::from_millis(16));
        } else {
            self.last_frame = Instant::now();
        }
        let (score, dist, kmh, lives, crashes, over) = (
            self.game.score,
            self.game.distance_m,
            self.game.kmh(),
            self.game.lives,
            self.game.crashes,
            self.game.over,
        );
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🏎️ Racing Pack");
                ui.label(format!("Skor: {score}"));
                ui.label(format!("Jarak: {dist:.0} m"));
                ui.label(format!("Kecepatan: {kmh} km/h"));
                ui.label(format!("Nyawa: {}", "♥".repeat(lives.max(0) as usize)));
                ui.label(format!("Tabrakan: {crashes}"));
                if ui.button(if self.playing { "⏸ Jeda" } else { "▶ Jalan" }).clicked() && !over {
                    self.playing = !self.playing;
                    self.last_frame = Instant::now();
                }
                if ui.button("🎲 Ulang").clicked() {
                    self.game = Game::new(self.game.rng.0.wrapping_add(77));
                    self.playing = false;
                }
            });
            if over {
                ui.label(egui::RichText::new("💥 GAME OVER — klik Ulang.").color(egui::Color32::RED).strong());
            } else {
                ui.label("Mobil: Kenney Racing Pack (CC0). Tahan ↑ gas · ←/→ belok · ↓ rem.");
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(W, H), egui::Sense::hover());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(35, 120, 55));
                let road = egui::Rect::from_min_max(
                    rect.min + egui::vec2(ROAD_X0, 0.0),
                    rect.min + egui::vec2(ROAD_X1, H),
                );
                painter.rect_filled(road, 0.0, egui::Color32::from_rgb(50, 50, 56));
                for lane_x in [LANES[0] - 55.0, LANES[1] - 55.0, LANES[2] - 55.0, LANES[3] - 55.0] {
                    let mut y = -36.0 + self.game.scroll;
                    while y < H {
                        painter.line_segment(
                            [rect.min + egui::vec2(lane_x, y), rect.min + egui::vec2(lane_x, y + 36.0)],
                            egui::Stroke::new(4.0, egui::Color32::from_rgb(235, 235, 210)),
                        );
                        y += 72.0;
                    }
                }
                // cones dekoratif di bahu jalan
                if let Some(cone) = &self.tex_cone {
                    let mut y = -20.0 + self.game.scroll;
                    while y < H {
                        for cx in [ROAD_X0 - 26.0, ROAD_X1 + 26.0] {
                            let dest = egui::Rect::from_center_size(rect.min + egui::vec2(cx, y), egui::vec2(28.0, 28.0));
                            painter.image(cone.id(), dest, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                        }
                        y += 72.0;
                    }
                }
                let draw_car = |tex: &Option<egui::TextureHandle>, cx: f32, cy: f32, fallback: egui::Color32| {
                    match tex {
                        Some(t) => {
                            let dest = egui::Rect::from_center_size(rect.min + egui::vec2(cx, cy), egui::vec2(54.0, 100.0));
                            painter.image(t.id(), dest, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                        }
                        None => {
                            painter.rect_filled(egui::Rect::from_center_size(rect.min + egui::vec2(cx, cy), egui::vec2(48.0, 88.0)), 10.0, fallback);
                        }
                    }
                };
                for c in &self.game.cars {
                    let tex = self.tex_traffic.get(c.kind).and_then(|t| t.as_ref());
                    match tex {
                        Some(t) => {
                            let dest = egui::Rect::from_center_size(rect.min + egui::vec2(c.x, c.y), egui::vec2(54.0, 100.0));
                            painter.image(t.id(), dest, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                        }
                        None => draw_car(&None, c.x, c.y, egui::Color32::RED),
                    }
                }
                if !(self.game.invuln > 0.0 && (self.game.invuln * 10.0) as i64 % 2 == 0) {
                    draw_car(&self.tex_player, self.game.player_x, self.game.player_y, egui::Color32::from_rgb(70, 200, 255));
                }
                ui.horizontal(|ui| {
                    if ui.button("◀").clicked() {
                        self.game.step(0.08, Input { up: true, left: true, ..Default::default() });
                    }
                    if ui.button("🚀 Gas").clicked() {
                        self.game.step(0.08, Input { up: true, ..Default::default() });
                    }
                    if ui.button("▶").clicked() {
                        self.game.step(0.08, Input { up: true, right: true, ..Default::default() });
                    }
                });
            });
        });
    }
}

fn main() {
    let a = args();
    let seed: u64 = flag_value(&a, "--seed").and_then(|v| v.parse().ok()).unwrap_or(12);
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("racing-pack-gui [--seed N] — balap sprite mobil Kenney CC0. --smoke simulasi.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut g = Game::new(seed);
        for _ in 0..240 {
            g.step(1.0 / 30.0, Input { up: true, ..Default::default() });
            if g.over {
                break;
            }
        }
        println!(
            "smoke: skor {} jarak {:.0}m {}km/h nyawa {} tabrakan {} mobil {}",
            g.score,
            g.distance_m,
            g.kmh(),
            g.lives,
            g.crashes,
            g.cars.len()
        );
        return;
    }
    let app = RacingApp {
        game: Game::new(seed),
        playing: false,
        last_frame: Instant::now(),
        tex_player: None,
        tex_traffic: Vec::new(),
        tex_cone: None,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([780.0, 760.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Racing Pack", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accelerates() {
        let mut g = Game::new(1);
        for _ in 0..60 {
            g.step(1.0 / 30.0, Input { up: true, ..Default::default() });
        }
        assert!(g.speed > 100.0);
    }
}
