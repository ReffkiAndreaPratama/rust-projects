//! Asteroids GUI — kapal luar angkasa vektor: putar, dorong, tembak asteroid.
//! Asteroid besar pecah jadi dua yang lebih kecil. Kontrol: ←/→ putar,
//! ↑ dorong, SPACE tembak (atau tombol layar). Contoh: asteroids-gui [--smoke]

use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, Rng};

const W: f32 = 760.0;
const H: f32 = 560.0;

#[derive(Clone)]
struct Bullet {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
}

#[derive(Clone)]
struct Rock {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    radius: f32,
    seed: u64,
}

fn wrap(v: f32, max: f32) -> f32 {
    ((v % max) + max) % max
}

struct Game {
    ship_x: f32,
    ship_y: f32,
    ship_vx: f32,
    ship_vy: f32,
    angle: f32, // radian, 0 = ke atas
    bullets: Vec<Bullet>,
    rocks: Vec<Rock>,
    score: i64,
    lives: i32,
    wave: u32,
    shots: usize,
    invuln: f32,
    rng: Rng,
    over: bool,
}

impl Clone for Game {
    fn clone(&self) -> Self {
        Game {
            ship_x: self.ship_x,
            ship_y: self.ship_y,
            ship_vx: self.ship_vx,
            ship_vy: self.ship_vy,
            angle: self.angle,
            bullets: self.bullets.clone(),
            rocks: self.rocks.clone(),
            score: self.score,
            lives: self.lives,
            wave: self.wave,
            shots: self.shots,
            invuln: self.invuln,
            rng: Rng(self.rng.0),
            over: self.over,
        }
    }
}

impl Game {
    fn new(seed: u64) -> Self {
        let mut g = Game {
            ship_x: W / 2.0,
            ship_y: H / 2.0,
            ship_vx: 0.0,
            ship_vy: 0.0,
            angle: 0.0,
            bullets: Vec::new(),
            rocks: Vec::new(),
            score: 0,
            lives: 3,
            wave: 0,
            shots: 0,
            invuln: 0.0,
            rng: Rng::new(seed),
            over: false,
        };
        g.next_wave();
        g
    }
    fn next_wave(&mut self) {
        self.wave += 1;
        let count = 3 + self.wave as usize;
        for _ in 0..count {
            // spawn di tepi, jauh dari kapal
            let edge = self.rng.below(4);
            let (mut x, mut y) = (0.0f32, 0.0f32);
            match edge {
                0 => { x = self.rng.next_u64() as f32 % W; y = 30.0; }
                1 => { x = self.rng.next_u64() as f32 % W; y = H - 30.0; }
                2 => { x = 30.0; y = self.rng.next_u64() as f32 % H; }
                _ => { x = W - 30.0; y = self.rng.next_u64() as f32 % H; }
            }
            if ((x - self.ship_x).powi(2) + (y - self.ship_y).powi(2)).sqrt() < 140.0 {
                x = (x + 220.0) % W;
            }
            let speed = 35.0 + (self.rng.next_u64() % 40) as f32 + self.wave as f32 * 6.0;
            let ang = (self.rng.next_u64() % 360) as f32 * std::f32::consts::PI / 180.0;
            self.rocks.push(Rock {
                x,
                y,
                vx: ang.cos() * speed,
                vy: ang.sin() * speed,
                radius: 34.0,
                seed: self.rng.next_u64(),
            });
        }
    }
    fn dir(&self) -> (f32, f32) {
        (self.angle.sin(), -self.angle.cos())
    }
    fn rotate(&mut self, d: f32) {
        self.angle += d;
    }
    fn thrust(&mut self, dt: f32) {
        let (dx, dy) = self.dir();
        self.ship_vx += dx * 240.0 * dt;
        self.ship_vy += dy * 240.0 * dt;
    }
    fn shoot(&mut self) {
        if self.over {
            return;
        }
        self.shots += 1;
        let (dx, dy) = self.dir();
        self.bullets.push(Bullet {
            x: self.ship_x + dx * 16.0,
            y: self.ship_y + dy * 16.0,
            vx: self.ship_vx + dx * 420.0,
            vy: self.ship_vy + dy * 420.0,
            life: 1.1,
        });
    }
    fn reset_ship(&mut self) {
        self.ship_x = W / 2.0;
        self.ship_y = H / 2.0;
        self.ship_vx = 0.0;
        self.ship_vy = 0.0;
        self.angle = 0.0;
        self.invuln = 2.0;
    }
    fn step(&mut self, dt: f32) {
        if self.over {
            return;
        }
        if self.invuln > 0.0 {
            self.invuln -= dt;
        }
        self.ship_x = wrap(self.ship_x + self.ship_vx * dt, W);
        self.ship_y = wrap(self.ship_y + self.ship_vy * dt, H);
        // gesekan lembut
        self.ship_vx *= 0.995;
        self.ship_vy *= 0.995;
        for b in &mut self.bullets {
            b.x = wrap(b.x + b.vx * dt, W);
            b.y = wrap(b.y + b.vy * dt, H);
            b.life -= dt;
        }
        self.bullets.retain(|b| b.life > 0.0);
        for r in &mut self.rocks {
            r.x = wrap(r.x + r.vx * dt, W);
            r.y = wrap(r.y + r.vy * dt, H);
        }
        // peluru vs asteroid (dengan wrap-aware sederhana: pakai jarak langsung)
        let mut bi = 0usize;
        while bi < self.bullets.len() {
            let (bx, by) = (self.bullets[bi].x, self.bullets[bi].y);
            let mut hit: Option<usize> = None;
            for (ri, r) in self.rocks.iter().enumerate() {
                let d = ((bx - r.x).powi(2) + (by - r.y).powi(2)).sqrt();
                if d < r.radius {
                    hit = Some(ri);
                    break;
                }
            }
            if let Some(ri) = hit {
                let rock = self.rocks.remove(ri);
                self.score += if rock.radius > 28.0 { 20 } else if rock.radius > 16.0 { 50 } else { 100 };
                if rock.radius > 16.0 {
                    for s in [-1.0f32, 1.0f32] {
                        let ang = (rock.vx.atan2(rock.vy)) + s * 0.9;
                        let spd = (rock.vx.powi(2) + rock.vy.powi(2)).sqrt() * 1.35 + 12.0;
                        self.rocks.push(Rock {
                            x: rock.x,
                            y: rock.y,
                            vx: ang.cos() * spd,
                            vy: ang.sin() * spd,
                            radius: rock.radius * 0.55,
                            seed: self.rng.next_u64(),
                        });
                    }
                }
                self.bullets.remove(bi);
            } else {
                bi += 1;
            }
        }
        // kapal vs asteroid
        if self.invuln <= 0.0 {
            let crashed = self.rocks.iter().any(|r| {
                ((r.x - self.ship_x).powi(2) + (r.y - self.ship_y).powi(2)).sqrt() < r.radius + 12.0
            });
            if crashed {
                self.lives -= 1;
                if self.lives <= 0 {
                    self.lives = 0;
                    self.over = true;
                } else {
                    self.reset_ship();
                }
            }
        }
        if self.rocks.is_empty() && !self.over {
            self.next_wave();
        }
    }
}

fn rock_points(r: &Rock) -> Vec<egui::Pos2> {
    let mut rng = Rng::new(r.seed);
    let n = 9usize;
    let mut out = Vec::new();
    for i in 0..n {
        let ang = i as f32 / n as f32 * std::f32::consts::TAU;
        let jitter = 0.75 + (rng.next_u64() % 45) as f32 / 100.0;
        out.push(egui::pos2(
            r.x + ang.cos() * r.radius * jitter,
            r.y + ang.sin() * r.radius * jitter,
        ));
    }
    out
}

struct AsteroidsApp {
    game: Game,
    playing: bool,
    thrusting: bool,
    last_frame: Instant,
}

impl eframe::App for AsteroidsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut rotate = 0.0f32;
        let mut thrust = false;
        ctx.input(|i| {
            if i.key_down(egui::Key::ArrowLeft) || i.key_down(egui::Key::A) {
                rotate -= 1.0;
            }
            if i.key_down(egui::Key::ArrowRight) || i.key_down(egui::Key::D) {
                rotate += 1.0;
            }
            thrust = i.key_down(egui::Key::ArrowUp) || i.key_down(egui::Key::W);
            if i.key_pressed(egui::Key::Space) {
                self.game.shoot();
            }
        });
        self.game.rotate(rotate * 3.4 * 0.016);
        if thrust {
            self.game.thrust(0.016);
        }
        self.thrusting = thrust;
        if self.playing {
            let dt = self.last_frame.elapsed().as_secs_f32().min(0.05);
            self.last_frame = Instant::now();
            self.game.step(dt);
            if self.game.over {
                self.playing = false;
            }
            ctx.request_repaint_after(Duration::from_millis(16));
        } else {
            self.last_frame = Instant::now();
        }

        let score_now = self.game.score;
        let wave_now = self.game.wave;
        let lives_now = self.game.lives;
        let rocks_now = self.game.rocks.len();
        let is_over = self.game.over;
        let mut do_reset = false;
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("☄️ Asteroids");
                ui.label(format!("Skor: {score_now}"));
                ui.label(format!("Gelombang: {wave_now}"));
                ui.label(format!("Nyawa: {}", "♥".repeat(lives_now.max(0) as usize)));
                ui.label(format!("Asteroid: {rocks_now}"));
                if ui.button(if self.playing { "⏸ Jeda" } else { "▶ Jalan" }).clicked() && !is_over {
                    self.playing = !self.playing;
                    self.last_frame = Instant::now();
                }
                if ui.button("🎲 Ulang").clicked() {
                    do_reset = true;
                }
            });
            if is_over {
                ui.label(egui::RichText::new("💀 GAME OVER — klik Ulang.").color(egui::Color32::RED).strong());
            } else {
                ui.label("←/→ putar · ↑ dorong · SPACE tembak · asteroid besar pecah jadi dua.");
            }
        });
        if do_reset {
            self.game = Game::new(21);
            self.playing = false;
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            let g = self.game.clone();
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(W, H), egui::Sense::hover());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(8, 10, 22));
                for i in 0..60usize {
                    let sx = ((i * 131) % 740) as f32 + 10.0;
                    let sy = ((i * 89) % 540) as f32 + 10.0;
                    painter.circle_filled(rect.min + egui::vec2(sx, sy), 1.2, egui::Color32::from_rgb(100, 110, 150));
                }
                for r in &g.rocks {
                    let pts: Vec<egui::Pos2> = rock_points(r).iter().map(|p| rect.min + egui::vec2(p.x, p.y)).collect();
                    for w in pts.windows(2) {
                        painter.line_segment([w[0], w[1]], egui::Stroke::new(2.0, egui::Color32::from_rgb(190, 170, 150)));
                    }
                    if let (Some(first), Some(last)) = (pts.first(), pts.last()) {
                        painter.line_segment([*last, *first], egui::Stroke::new(2.0, egui::Color32::from_rgb(190, 170, 150)));
                    }
                }
                for b in &g.bullets {
                    painter.circle_filled(rect.min + egui::vec2(b.x, b.y), 3.0, egui::Color32::from_rgb(255, 240, 150));
                }
                // kapal: segitiga menghadap angle
                let (dx, dy) = g.dir();
                let px = -dy;
                let py = dx;
                let nose = rect.min + egui::vec2(g.ship_x + dx * 18.0, g.ship_y + dy * 18.0);
                let left = rect.min + egui::vec2(g.ship_x - dx * 13.0 + px * 11.0, g.ship_y - dy * 13.0 + py * 11.0);
                let right = rect.min + egui::vec2(g.ship_x - dx * 13.0 - px * 11.0, g.ship_y - dy * 13.0 - py * 11.0);
                let ship_col = if g.invuln > 0.0 && (g.invuln * 8.0) as i64 % 2 == 0 {
                    egui::Color32::from_rgb(120, 200, 255)
                } else {
                    egui::Color32::WHITE
                };
                painter.line_segment([nose, left], egui::Stroke::new(2.0, ship_col));
                painter.line_segment([left, right], egui::Stroke::new(2.0, ship_col));
                painter.line_segment([right, nose], egui::Stroke::new(2.0, ship_col));
                if self.thrusting && !g.over {
                    let flame_end = rect.min + egui::vec2(g.ship_x - dx * 26.0, g.ship_y - dy * 26.0);
                    let mid_back = rect.min + egui::vec2(g.ship_x - dx * 13.0, g.ship_y - dy * 13.0);
                    painter.line_segment([mid_back, flame_end], egui::Stroke::new(3.0, egui::Color32::from_rgb(255, 150, 60)));
                }
                ui.horizontal(|ui| {
                    if ui.button("↺ Putar").clicked() {
                        self.game.rotate(-0.25);
                    }
                    if ui.button("🚀 Dorong").clicked() {
                        self.game.thrust(0.12);
                    }
                    if ui.button("🔥 TEMBAK").clicked() {
                        self.game.shoot();
                    }
                    if ui.button("↻ Putar").clicked() {
                        self.game.rotate(0.25);
                    }
                });
            });
        });
    }
}

fn main() {
    let a = args();
    let seed: u64 = flag_value(&a, "--seed").and_then(|v| v.parse().ok()).unwrap_or(21);
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("asteroids-gui [--seed N] — kapal vektor vs asteroid. --smoke simulasi dorong+tembak.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut g = Game::new(seed);
        let rocks0 = g.rocks.len();
        for _ in 0..40 {
            g.thrust(0.05);
            g.step(0.05);
        }
        g.shoot();
        for _ in 0..40 {
            g.step(0.05);
        }
        println!(
            "smoke: gelombang {} mulai {} asteroid, kini {} asteroid, skor {}, nyawa {}, tembakan {}, gameover={}",
            g.wave, rocks0, g.rocks.len(), g.score, g.lives, g.shots, g.over
        );
        return;
    }
    let app = AsteroidsApp {
        game: Game::new(seed),
        playing: false,
        thrusting: false,
        last_frame: Instant::now(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([860.0, 760.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Asteroids", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thrust_moves_ship() {
        let mut g = Game::new(3);
        let (x0, y0) = (g.ship_x, g.ship_y);
        for _ in 0..30 {
            g.thrust(0.05);
            g.step(0.05);
        }
        assert!(g.ship_y < y0 - 5.0 || g.ship_x != x0);
        assert!(!g.rocks.is_empty());
    }
}
