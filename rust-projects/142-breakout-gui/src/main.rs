//! Breakout GUI — pantulkan bola hancurkan batu bata. Gerakkan paddle
//! dengan mouse (di atas area main) atau tombol panah/A-D.
//! Contoh: breakout-gui [--smoke]

use std::time::{Duration, Instant};
use tools_shared::args;

const W: f32 = 800.0;
const H: f32 = 600.0;
const COLS: usize = 8;
const ROWS: usize = 5;

struct Breakout {
    paddle_x: f32, // tengah, koordinat logis
    ball: (f32, f32),
    vel: (f32, f32),
    bricks: [[bool; COLS]; ROWS],
    score: u32,
    lives: i32,
    running: bool,
    last: Instant,
}

impl Breakout {
    fn new() -> Self {
        let mut b = Breakout {
            paddle_x: W / 2.0,
            ball: (W / 2.0, H - 120.0),
            vel: (220.0, -260.0),
            bricks: [[true; COLS]; ROWS],
            score: 0,
            lives: 3,
            running: false,
            last: Instant::now(),
        };
        b.reset_ball();
        b
    }
    fn reset_ball(&mut self) {
        self.ball = (self.paddle_x, H - 70.0);
        self.vel = (220.0, -260.0);
        self.running = false;
    }
    fn step(&mut self, dt: f32) {
        if !self.running || self.lives <= 0 {
            return;
        }
        let (mut x, mut y) = self.ball;
        let (mut vx, mut vy) = self.vel;
        x += vx * dt;
        y += vy * dt;
        let r = 9.0f32;
        if x < r {
            x = r;
            vx = vx.abs();
        }
        if x > W - r {
            x = W - r;
            vx = -vx.abs();
        }
        if y < r {
            y = r;
            vy = vy.abs();
        }
        if y > H + 20.0 {
            self.lives -= 1;
            if self.lives > 0 {
                self.reset_ball();
            }
            self.ball = (x, y);
            self.vel = (vx, vy);
            return;
        }
        // paddle
        let paddle_y = H - 32.0;
        if vy > 0.0 && y + r >= paddle_y && y - r <= paddle_y + 14.0 && x >= self.paddle_x - 55.0 && x <= self.paddle_x + 55.0 {
            let offset = (x - self.paddle_x) / 55.0;
            let speed = (vx * vx + vy * vy).sqrt();
            let angle = offset * 1.1; // radian dari vertikal
            vx = speed * angle.sin();
            vy = -speed * angle.cos();
            y = paddle_y - r - 1.0;
        }
        // batu bata
        let bw = W / COLS as f32;
        let bh = 24.0f32;
        let bx = (x / bw) as usize;
        let by = ((y - 60.0) / bh) as i32;
        if by >= 0 && (by as usize) < ROWS && bx < COLS && self.bricks[by as usize][bx] {
            self.bricks[by as usize][bx] = false;
            self.score += 10;
            vy = -vy;
        }
        self.ball = (x, y);
        self.vel = (vx, vy);
    }
    fn bricks_left(&self) -> usize {
        self.bricks.iter().flatten().filter(|&&b| b).count()
    }
}

impl eframe::App for Breakout {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dt = self.last.elapsed().as_secs_f32().min(0.033);
        self.last = Instant::now();

        // input keyboard paddle
        ctx.input(|i| {
            if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::A) {
                self.paddle_x = (self.paddle_x - 42.0).max(55.0);
            }
            if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::D) {
                self.paddle_x = (self.paddle_x + 42.0).min(W - 55.0);
            }
            if i.key_pressed(egui::Key::Space) && !self.running && self.lives > 0 && self.bricks_left() > 0 {
                self.running = true;
            }
        });
        self.step(dt);
        if self.running {
            ctx.request_repaint_after(Duration::from_millis(16));
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Breakout");
                ui.label(format!("Skor: {} · Nyawa: {} · Bata tersisa: {}", self.score, self.lives, self.bricks_left()));
                if ui.button("🔄 Ulang").clicked() {
                    *self = Breakout::new();
                }
                if self.bricks_left() == 0 {
                    ui.label(egui::RichText::new("🎉 MENANG!").strong().color(egui::Color32::GREEN));
                } else if self.lives <= 0 {
                    ui.label(egui::RichText::new("GAME OVER — klik Ulang").strong().color(egui::Color32::RED));
                } else if !self.running {
                    ui.label("Tekan Space untuk meluncurkan bola.");
                }
            });
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(W, H), egui::Sense::click_and_drag());
            if resp.is_pointer_button_down_on() {
                if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                    if rect.contains(pos) {
                        let local_x = (pos.x - rect.min.x) / rect.width() * W;
                        self.paddle_x = local_x.clamp(55.0, W - 55.0);
                        if !self.running && self.lives > 0 {
                            self.running = true;
                        }
                    }
                }
            }
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, egui::Rounding::ZERO, egui::Color32::from_rgb(16, 18, 26));
            let scale_x = rect.width() / W;
            let scale_y = rect.height() / H;
            let row_colors = [
                egui::Color32::from_rgb(240, 90, 90),
                egui::Color32::from_rgb(245, 150, 60),
                egui::Color32::from_rgb(240, 210, 80),
                egui::Color32::from_rgb(90, 210, 110),
                egui::Color32::from_rgb(80, 140, 245),
            ];
            let bw = (W / COLS as f32) * scale_x;
            for row in 0..ROWS {
                for col in 0..COLS {
                    if self.bricks[row][col] {
                        let r = egui::Rect::from_min_size(
                            egui::pos2(rect.min.x + col as f32 * bw + 2.0, rect.min.y + (60.0 + row as f32 * 26.0) * scale_y),
                            egui::vec2(bw - 4.0, 20.0 * scale_y),
                        );
                        painter.rect_filled(r, egui::Rounding::same(4.0), row_colors[row]);
                    }
                }
            }
            let paddle = egui::Rect::from_min_size(
                egui::pos2(
                    rect.min.x + (self.paddle_x - 55.0) * scale_x,
                    rect.min.y + (H - 32.0) * scale_y,
                ),
                egui::vec2(110.0 * scale_x, 14.0 * scale_y),
            );
            painter.rect_filled(paddle, egui::Rounding::same(6.0), egui::Color32::WHITE);
            painter.circle_filled(
                egui::pos2(rect.min.x + self.ball.0 * scale_x, rect.min.y + self.ball.1 * scale_y),
                9.0 * scale_x.min(scale_y).max(0.4),
                egui::Color32::from_rgb(255, 210, 80),
            );
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("breakout-gui — Breakout egui (mouse/panah, Space meluncurkan). --smoke untuk tes simulasi.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut b = Breakout::new();
        b.running = true;
        for _ in 0..600 {
            b.paddle_x = b.ball.0.clamp(55.0, W - 55.0);
            b.step(1.0 / 60.0);
            if b.lives <= 0 {
                break;
            }
        }
        println!(
            "smoke: skor={} nyawa={} bata_tersisa={}",
            b.score,
            b.lives,
            b.bricks_left()
        );
        return;
    }
    let app = Breakout::new();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([860.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Breakout",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
