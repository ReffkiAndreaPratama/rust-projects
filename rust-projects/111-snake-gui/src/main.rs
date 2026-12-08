//! Snake GUI — ular modern egui dengan painter canvas, skor tertinggi tersimpan.
//! Kontrol: ↑/↓/←/→ atau WASD, tombol Ulang. Terinspirasi Google Snake.
//! Contoh: snake-gui [--smoke]

use std::collections::VecDeque;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};
use tools_shared::{args, read_lines, write_lines, Rng};

const W: i32 = 20;
const H: i32 = 20;

#[derive(Clone, Copy, PartialEq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}
impl Dir {
    fn delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }
    fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

struct Game {
    snake: VecDeque<(i32, i32)>,
    dir: Dir,
    pending: Dir,
    food: (i32, i32),
    score: u32,
    alive: bool,
    rng: Rng,
}

impl Game {
    fn new(seed: u64) -> Self {
        let mut g = Game {
            snake: VecDeque::from([(10, 10), (9, 10), (8, 10)]),
            dir: Dir::Right,
            pending: Dir::Right,
            food: (15, 10),
            score: 0,
            alive: true,
            rng: Rng::new(seed),
        };
        g.spawn_food();
        g
    }
    fn spawn_food(&mut self) {
        loop {
            let x = self.rng.below(W as usize) as i32;
            let y = self.rng.below(H as usize) as i32;
            if !self.snake.contains(&(x, y)) {
                self.food = (x, y);
                return;
            }
        }
    }
    fn step(&mut self) {
        if !self.alive {
            return;
        }
        if self.pending != self.dir.opposite() {
            self.dir = self.pending;
        }
        let (dx, dy) = self.dir.delta();
        let (hx, hy) = *self.snake.front().unwrap();
        let head = (hx + dx, hy + dy);
        if head.0 < 0 || head.0 >= W || head.1 < 0 || head.1 >= H || self.snake.contains(&head) {
            self.alive = false;
            return;
        }
        self.snake.push_front(head);
        if head == self.food {
            self.score += 10;
            self.spawn_food();
        } else {
            self.snake.pop_back();
        }
    }
}

const HS_FILE: &str = "snake-gui-highscore.txt";

fn load_high() -> u32 {
    read_lines(Path::new(HS_FILE))
        .first()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

struct SnakeApp {
    game: Game,
    last_tick: Instant,
    high: u32,
}

impl SnakeApp {
    fn reset(&mut self) {
        self.game = Game::new(self.game.rng.next_u64());
        self.last_tick = Instant::now();
    }
}

impl eframe::App for SnakeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.input(|i| {
            let set = |app: &mut SnakeApp, d: Dir| {
                if d != app.game.dir.opposite() {
                    app.game.pending = d;
                }
            };
            if i.key_pressed(egui::Key::ArrowUp) || i.key_pressed(egui::Key::W) {
                set(self, Dir::Up);
            }
            if i.key_pressed(egui::Key::ArrowDown) || i.key_pressed(egui::Key::S) {
                set(self, Dir::Down);
            }
            if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::A) {
                set(self, Dir::Left);
            }
            if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::D) {
                set(self, Dir::Right);
            }
        });

        if self.game.alive {
            let interval_ms = (150u64.saturating_sub((self.game.score / 50) as u64 * 10)).max(70);
            if self.last_tick.elapsed() >= Duration::from_millis(interval_ms) {
                self.game.step();
                self.last_tick = Instant::now();
                if !self.game.alive && self.game.score > self.high {
                    self.high = self.game.score;
                    let _ = write_lines(Path::new(HS_FILE), &[self.high.to_string()]);
                }
            }
            ctx.request_repaint_after(Duration::from_millis(30));
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Snake");
                ui.label(format!("Skor: {} · Tertinggi: {}", self.game.score, self.high));
                if ui.button("🔄 Ulang").clicked() {
                    self.reset();
                }
                if !self.game.alive {
                    ui.label(egui::RichText::new("GAME OVER — klik Ulang").strong().color(egui::Color32::RED));
                }
            });
            let cell = 24.0f32;
            let (rect, _) = ui.allocate_exact_size(egui::vec2(W as f32 * cell, H as f32 * cell), egui::Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(rect, egui::Rounding::ZERO, egui::Color32::from_rgb(16, 20, 16));
            // makanan
            let fc = rect.min + egui::vec2((self.game.food.0 as f32 + 0.5) * cell, (self.game.food.1 as f32 + 0.5) * cell);
            painter.circle_filled(fc, cell * 0.38, egui::Color32::from_rgb(235, 70, 60));
            for (i, &(x, y)) in self.game.snake.iter().enumerate() {
                let r = egui::Rect::from_min_size(
                    egui::pos2(rect.min.x + x as f32 * cell + 1.0, rect.min.y + y as f32 * cell + 1.0),
                    egui::vec2(cell - 2.0, cell - 2.0),
                );
                let color = if i == 0 {
                    egui::Color32::from_rgb(120, 255, 140)
                } else {
                    egui::Color32::from_rgb(60, 200, 90)
                };
                painter.rect_filled(r, egui::Rounding::same(5.0), color);
            }
            ui.label("Kontrol: tombol panah / WASD");
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("snake-gui — Snake egui modern (panah/WASD). --smoke untuk tes logika.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut g = Game::new(42);
        for _ in 0..10 {
            g.step();
        }
        println!(
            "smoke: kepala={:?} skor={} hidup={}",
            g.snake.front(),
            g.score,
            g.alive
        );
        return;
    }
    let app = SnakeApp {
        game: Game::new(tools_shared::Rng::from_system().next_u64()),
        last_tick: Instant::now(),
        high: load_high(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([560.0, 620.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Snake",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
    let _ = fs::metadata("");
}
