//! Racing GUI — balap top-down endless: hindari mobil lain, jaga kecepatan.
//! Kontrol: ←/→ atau A/D belok · ↑/W gas · ↓/S rem (atau tombol layar).
//! Contoh: racing-gui [--smoke]

use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, Rng};

const W: f32 = 640.0;
const H: f32 = 560.0;
const ROAD_X0: f32 = 110.0;
const ROAD_X1: f32 = 530.0;
const LANES: [f32; 4] = [165.0, 275.0, 385.0, 475.0];

#[derive(Clone)]
struct TrafficCar {
    x: f32,
    y: f32,
    speed: f32, // px/s ke bawah relatif layar
    color_idx: usize,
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
    speed: f32, // px/s 0..640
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
    fn reset(&mut self) {
        *self = Game::new(self.rng.next_u64());
    }
    fn step(&mut self, dt: f32, input: Input) {
        if self.over {
            return;
        }
        if self.invuln > 0.0 {
            self.invuln -= dt;
        }
        // akselerasi/rem
        if input.up {
            self.speed += 260.0 * dt;
        } else if input.down {
            self.speed -= 380.0 * dt;
        } else {
            self.speed -= 60.0 * dt; // drag alami
        }
        self.speed = self.speed.clamp(0.0, 640.0);
        // kemudi makin responsif di kecepatan rendah (boleh jalan pelan)
        let steer = 320.0 * dt * (0.35 + self.speed / 640.0 * 0.85);
        if input.left {
            self.player_x -= steer;
        }
        if input.right {
            self.player_x += steer;
        }
        self.player_x = self.player_x.clamp(ROAD_X0 + 26.0, ROAD_X1 - 26.0);
        self.distance_m += self.speed as f64 * dt as f64 * 0.045; // skala meter
        self.score += (self.speed * dt * 0.02) as i64;
        self.scroll = (self.scroll + self.speed * dt) % 72.0;

        // spawn mobil lalu lintas di lane acak di atas layar
        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 && self.speed > 40.0 {
            self.spawn_timer = 0.9 + (self.rng.next_u64() % 100) as f32 / 120.0;
            let lane = LANES[self.rng.below(LANES.len())];
            let blocked = self.cars.iter().any(|c| (c.x - lane).abs() < 30.0 && c.y < 90.0);
            if !blocked {
                self.cars.push(TrafficCar {
                    x: lane + (self.rng.next_u64() % 21) as f32 - 10.0,
                    y: -60.0,
                    speed: 70.0 + (self.rng.next_u64() % 90) as f32,
                    color_idx: self.rng.below(5),
                });
            }
        }
        // mobil lain bergerak ke bawah relatif (kecepatan pemain - kecepatan mereka)
        let mut i = 0;
        while i < self.cars.len() {
            self.cars[i].y += (self.speed - self.cars[i].speed) * dt;
            if self.cars[i].y > H + 70.0 {
                self.cars.remove(i);
                continue;
            }
            i += 1;
        }
        // tabrakan
        if self.invuln <= 0.0 {
            let hit = self.cars.iter().any(|c| {
                (c.x - self.player_x).abs() < 44.0 && (c.y - self.player_y).abs() < 74.0
            });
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

struct RacingApp {
    game: Game,
    playing: bool,
    last_frame: Instant,
}

impl eframe::App for RacingApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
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
                ui.heading("🏎️ Racing");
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
                    self.game.reset();
                    self.playing = false;
                }
            });
            if over {
                ui.label(egui::RichText::new("💥 GAME OVER — klik Ulang untuk balapan lagi.").color(egui::Color32::RED).strong());
            } else {
                ui.label("Tahan ↑ untuk gas, ←/→ belok, ↓ rem. Hindari mobil lain!");
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(W, H), egui::Sense::hover());
                let painter = ui.painter_at(rect);
                // rumput
                painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(35, 95, 45));
                // jalan
                let road = egui::Rect::from_min_max(
                    rect.min + egui::vec2(ROAD_X0, 0.0),
                    rect.min + egui::vec2(ROAD_X1, H),
                );
                painter.rect_filled(road, 0.0, egui::Color32::from_rgb(45, 46, 52));
                // bahu jalan
                for side_x in [ROAD_X0 + 6.0, ROAD_X1 - 6.0] {
                    painter.line_segment(
                        [rect.min + egui::vec2(side_x, 0.0), rect.min + egui::vec2(side_x, H)],
                        egui::Stroke::new(4.0, egui::Color32::from_rgb(230, 90, 90)),
                    );
                }
                // garis lajur putus-putus bergerak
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
                // mobil lalu lintas
                let traffic_colors = [
                    egui::Color32::from_rgb(220, 90, 80),
                    egui::Color32::from_rgb(90, 140, 230),
                    egui::Color32::from_rgb(240, 200, 90),
                    egui::Color32::from_rgb(170, 120, 230),
                    egui::Color32::from_rgb(120, 210, 170),
                ];
                for c in &self.game.cars {
                    draw_car(&painter, rect, c.x, c.y, traffic_colors[c.color_idx % traffic_colors.len()], false);
                }
                // mobil pemain
                let blink = self.game.invuln > 0.0 && (self.game.invuln * 10.0) as i64 % 2 == 0;
                if !blink {
                    draw_car(&painter, rect, self.game.player_x, self.game.player_y, egui::Color32::from_rgb(70, 200, 255), true);
                }
                ui.horizontal(|ui| {
                    if ui.button("◀").clicked() {
                        self.game.step(0.08, Input { left: true, ..Default::default() });
                    }
                    if ui.button("🚀 Gas").clicked() {
                        self.game.step(0.08, Input { up: true, ..Default::default() });
                    }
                    if ui.button("🛑 Rem").clicked() {
                        self.game.step(0.08, Input { down: true, ..Default::default() });
                    }
                    if ui.button("▶").clicked() {
                        self.game.step(0.08, Input { right: true, ..Default::default() });
                    }
                });
            });
        });
    }
}

fn draw_car(painter: &egui::Painter, rect: egui::Rect, cx: f32, cy: f32, color: egui::Color32, player: bool) {
    let top = rect.min + egui::vec2(cx - 24.0, cy - 42.0);
    let body = egui::Rect::from_min_size(top, egui::vec2(48.0, 84.0));
    painter.rect_filled(body, 10.0, color);
    // atap/kaca
    let cabin = egui::Rect::from_min_size(top + egui::vec2(6.0, 22.0), egui::vec2(36.0, 34.0));
    painter.rect_filled(cabin, 6.0, egui::Color32::from_rgb(25, 30, 45));
    // lampu
    let lamp_y = if player { top.y + 4.0 } else { top.y + 72.0 };
    painter.circle_filled(egui::pos2(top.x + 9.0, lamp_y), 4.0, egui::Color32::from_rgb(255, 245, 180));
    painter.circle_filled(egui::pos2(top.x + 39.0, lamp_y), 4.0, egui::Color32::from_rgb(255, 245, 180));
    // roda
    for (wx, wy) in [(top.x - 3.0, top.y + 10.0), (top.x + 45.0, top.y + 10.0), (top.x - 3.0, top.y + 66.0), (top.x + 45.0, top.y + 66.0)] {
        painter.rect_filled(egui::Rect::from_min_size(egui::pos2(wx, wy), egui::vec2(6.0, 14.0)), 2.0, egui::Color32::BLACK);
    }
}

fn main() {
    let a = args();
    let seed: u64 = flag_value(&a, "--seed").and_then(|v| v.parse().ok()).unwrap_or(5);
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("racing-gui [--seed N] — balap endless hindari lalu lintas. --smoke simulasi jalan.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut g = Game::new(seed);
        for _ in 0..240 {
            let input = Input { up: true, left: g.distance_m as usize % 3 == 0, ..Default::default() };
            g.step(1.0 / 30.0, input);
            if g.over {
                break;
            }
        }
        println!(
            "smoke: skor {} jarak {:.0}m kecepatan {}km/h nyawa {} tabrakan {} mobil {} gameover={}",
            g.score,
            g.distance_m,
            g.kmh(),
            g.lives,
            g.crashes,
            g.cars.len(),
            g.over
        );
        return;
    }
    let app = RacingApp {
        game: Game::new(seed),
        playing: false,
        last_frame: Instant::now(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([780.0, 760.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Racing", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accelerates_and_moves() {
        let mut g = Game::new(2);
        for _ in 0..60 {
            g.step(1.0 / 30.0, Input { up: true, ..Default::default() });
        }
        assert!(g.speed > 100.0);
        assert!(g.distance_m > 10.0);
    }
}
