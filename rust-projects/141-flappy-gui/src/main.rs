//! Flappy GUI — game burung egui: gravitasi, pipa, skor. Space/klik untuk mengepak.
//! Contoh: flappy-gui [--smoke]

use std::time::{Duration, Instant};
use tools_shared::args;

const W: f32 = 480.0;
const H: f32 = 620.0;
const GROUND_H: f32 = 56.0;
const PIPE_W: f32 = 68.0;
const GAP: f32 = 150.0;

struct Flappy {
    bird_y: f32,
    vel: f32,
    pipes: Vec<(f32, f32)>, // x, gap_center_y
    score: u32,
    alive: bool,
    started: bool,
    rng: tools_shared::Rng,
    last: Instant,
}

impl Flappy {
    fn new(seed: u64) -> Self {
        Flappy {
            bird_y: H / 2.0,
            vel: 0.0,
            pipes: Vec::new(),
            score: 0,
            alive: true,
            started: false,
            rng: tools_shared::Rng::new(seed),
            last: Instant::now(),
        }
    }
    fn reset(&mut self) {
        self.bird_y = H / 2.0;
        self.vel = 0.0;
        self.pipes.clear();
        self.score = 0;
        self.alive = true;
        self.started = false;
        self.last = Instant::now();
    }
    fn flap(&mut self) {
        if !self.alive {
            return;
        }
        self.started = true;
        self.vel = -520.0;
    }
    fn step(&mut self, dt: f32) {
        if !self.alive || !self.started {
            return;
        }
        self.vel += 1500.0 * dt;
        self.bird_y += self.vel * dt;
        if self.bird_y < 14.0 || self.bird_y > H - GROUND_H - 14.0 {
            self.alive = false;
            return;
        }
        let speed = 185.0;
        for p in self.pipes.iter_mut() {
            p.0 -= speed * dt;
        }
        if let Some(last) = self.pipes.last() {
            if last.0 < W - 230.0 {
                let gap_y = 130.0 + self.rng.below(320) as f32 * 1.0 + self.rng.below(40) as f32;
                self.pipes.push((W + 20.0, gap_y.min(H - GROUND_H - GAP / 2.0 - 20.0)));
            }
        } else {
            self.pipes.push((W + 60.0, H / 2.0));
        }
        // skor saat pipa melewati burung (x=90)
        retain_and_score(&mut self.pipes, &mut self.score);
        // tabrakan
        let (bx, by, br) = (90.0f32, self.bird_y, 14.0f32);
        for &(px, gap_c) in &self.pipes {
            let in_x = bx + br > px && bx - br < px + PIPE_W;
            let in_gap = by > gap_c - GAP / 2.0 && by < gap_c + GAP / 2.0;
            if in_x && !in_gap {
                self.alive = false;
                break;
            }
        }
        self.pipes.retain(|&(x, _)| x > -PIPE_W - 20.0);
    }
}

fn retain_and_score(pipes: &mut Vec<(f32, f32)>, score: &mut u32) {
    for p in pipes.iter_mut() {
        if p.0 + PIPE_W < 90.0 && p.0 + PIPE_W > 88.0 {
            *score += 1;
        }
    }
}

impl eframe::App for Flappy {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dt = self.last.elapsed().as_secs_f32().min(0.05);
        self.last = Instant::now();
        if ctx.input(|i| i.key_pressed(egui::Key::Space)) {
            self.flap();
        }
        self.step(dt);
        if self.alive {
            ctx.request_repaint_after(Duration::from_millis(16));
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Flappy");
                ui.label(format!("Skor: {}", self.score));
                if ui.button("🔄 Ulang").clicked() {
                    self.reset();
                }
                if !self.alive {
                    ui.label(egui::RichText::new("GAME OVER — klik Ulang").strong().color(egui::Color32::RED));
                } else if !self.started {
                    ui.label("Tekan Space / klik untuk mulai mengepak.");
                }
            });
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(W, H), egui::Sense::click());
            if resp.clicked() {
                self.flap();
            }
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, egui::Rounding::ZERO, egui::Color32::from_rgb(120, 200, 240));
            // tanah
            let ground = egui::Rect::from_min_size(
                egui::pos2(rect.min.x, rect.min.y + H - GROUND_H),
                egui::vec2(W, GROUND_H),
            );
            painter.rect_filled(ground, egui::Rounding::ZERO, egui::Color32::from_rgb(90, 180, 80));
            // pipa
            for &(px, gap_c) in &self.pipes {
                let top_h = gap_c - GAP / 2.0;
                let bot_y = gap_c + GAP / 2.0;
                let top = egui::Rect::from_min_size(egui::pos2(rect.min.x + px, rect.min.y), egui::vec2(PIPE_W, top_h));
                let bot = egui::Rect::from_min_size(
                    egui::pos2(rect.min.x + px, rect.min.y + bot_y),
                    egui::vec2(PIPE_W, H - GROUND_H - bot_y),
                );
                painter.rect_filled(top, egui::Rounding::ZERO, egui::Color32::from_rgb(50, 170, 70));
                painter.rect_filled(bot, egui::Rounding::ZERO, egui::Color32::from_rgb(50, 170, 70));
            }
            // burung
            let center = egui::pos2(rect.min.x + 90.0, rect.min.y + self.bird_y);
            painter.circle_filled(center, 15.0, egui::Color32::from_rgb(250, 200, 60));
            painter.circle_filled(center + egui::vec2(6.0, -3.0), 3.0, egui::Color32::BLACK);
            ui.label("Space / klik area permainan untuk mengepak.");
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("flappy-gui — Flappy Bird egui (Space/klik mengepak). --smoke untuk tes simulasi.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut g = Flappy::new(7);
        g.flap();
        for _i in 0..120 {
            if g.bird_y > 380.0 {
                g.flap();
            }
            g.step(1.0 / 60.0);
            if !g.alive {
                break;
            }
        }
        println!("smoke: skor={} hidup={} burung_y={:.0}", g.score, g.alive, g.bird_y);
        return;
    }
    let app = Flappy::new(tools_shared::Rng::from_system().next_u64());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([560.0, 700.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Flappy",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
