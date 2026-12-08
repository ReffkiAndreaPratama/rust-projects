//! Tetris GUI — Tetris modern dengan painter egui: 7 tetromino, rotasi,
//! hard drop, skor & level, papan berikutnya tidak ditampilkan (fokus inti).
//! Kontrol: ←/→ bergerak, ↓ turun cepat, ↑/X rotasi, Space hard drop, P pause.
//! Contoh: tetris-gui [--smoke]

use std::time::{Duration, Instant};
use tools_shared::{args, Rng};

const W: usize = 10;
const H: usize = 20;

fn base_cells(id: usize) -> Vec<(i32, i32)> {
    match id {
        0 => vec![(0, 1), (1, 1), (2, 1), (3, 1)], // I
        1 => vec![(1, 0), (2, 0), (1, 1), (2, 1)], // O
        2 => vec![(1, 0), (0, 1), (1, 1), (2, 1)], // T
        3 => vec![(1, 0), (2, 0), (0, 1), (1, 1)], // S
        4 => vec![(0, 0), (1, 0), (1, 1), (2, 1)], // Z
        5 => vec![(0, 0), (0, 1), (1, 1), (2, 1)], // J
        _ => vec![(2, 0), (0, 1), (1, 1), (2, 1)], // L
    }
}

fn piece_cells(id: usize, rot: usize) -> Vec<(i32, i32)> {
    let mut cells = base_cells(id);
    for _ in 0..(rot % 4) {
        cells = cells.iter().map(|&(x, y)| (y, -x)).collect();
    }
    let min_x = cells.iter().map(|c| c.0).min().unwrap_or(0);
    let min_y = cells.iter().map(|c| c.1).min().unwrap_or(0);
    cells.iter().map(|&(x, y)| (x - min_x, y - min_y)).collect()
}

fn piece_color(id: usize) -> egui::Color32 {
    match id {
        0 => egui::Color32::from_rgb(0, 220, 220),
        1 => egui::Color32::from_rgb(250, 210, 60),
        2 => egui::Color32::from_rgb(190, 90, 230),
        3 => egui::Color32::from_rgb(80, 210, 90),
        4 => egui::Color32::from_rgb(240, 80, 80),
        5 => egui::Color32::from_rgb(80, 120, 240),
        _ => egui::Color32::from_rgb(250, 150, 50),
    }
}

struct Tetris {
    board: [[Option<usize>; W]; H],
    active: Option<(usize, usize, i32, i32)>, // id, rot, x, y
    bag: Vec<usize>,
    score: u64,
    lines: u64,
    over: bool,
    rng: Rng,
}

impl Tetris {
    fn new(seed: u64) -> Self {
        let mut t = Tetris {
            board: [[None; W]; H],
            active: None,
            bag: Vec::new(),
            score: 0,
            lines: 0,
            over: false,
            rng: Rng::new(seed),
        };
        t.spawn();
        t
    }
    fn level(&self) -> u64 {
        self.lines / 10 + 1
    }
    fn drop_interval_ms(&self) -> u64 {
        (800u64.saturating_sub((self.level() - 1) * 60)).max(80)
    }
    fn collides(&self, id: usize, rot: usize, x: i32, y: i32) -> bool {
        piece_cells(id, rot).iter().any(|&(cx, cy)| {
            let (bx, by) = (x + cx, y + cy);
            bx < 0 || bx >= W as i32 || by >= H as i32 || (by >= 0 && self.board[by as usize][bx as usize].is_some())
        })
    }
    fn spawn(&mut self) {
        if self.bag.is_empty() {
            self.bag = (0..7).collect();
            let bag = &mut self.bag;
            self.rng.shuffle(bag);
        }
        let id = self.bag.pop().unwrap_or(0);
        let (x, y) = (3, 0);
        if self.collides(id, 0, x, y) {
            self.over = true;
            self.active = None;
        } else {
            self.active = Some((id, 0, x, y));
        }
    }
    fn try_move(&mut self, dx: i32) -> bool {
        if let Some((id, rot, x, y)) = self.active {
            if !self.collides(id, rot, x + dx, y) {
                self.active = Some((id, rot, x + dx, y));
                return true;
            }
        }
        false
    }
    fn try_rotate(&mut self) {
        if let Some((id, rot, x, y)) = self.active {
            let nrot = (rot + 1) % 4;
            for kick in [0, -1, 1, -2, 2] {
                if !self.collides(id, nrot, x + kick, y) {
                    self.active = Some((id, nrot, x + kick, y));
                    return;
                }
            }
        }
    }
    /// turun satu langkah; True bila terkunci di tempat
    fn step_down(&mut self) -> bool {
        if let Some((id, rot, x, y)) = self.active {
            if !self.collides(id, rot, x, y + 1) {
                self.active = Some((id, rot, x, y + 1));
                return false;
            }
            // kunci
            for (cx, cy) in piece_cells(id, rot) {
                let (bx, by) = (x + cx, y + cy);
                if by >= 0 && by < H as i32 && bx >= 0 && bx < W as i32 {
                    self.board[by as usize][bx as usize] = Some(id);
                }
            }
            self.active = None;
            self.clear_lines();
            self.spawn();
            return true;
        }
        true
    }
    fn hard_drop(&mut self) {
        let mut dist = 0u64;
        loop {
            let Some((id, rot, x, y)) = self.active else { break };
            if self.collides(id, rot, x, y + 1) {
                break;
            }
            self.active = Some((id, rot, x, y + 1));
            dist += 1;
        }
        self.score += dist * 2;
        self.step_down();
    }
    fn clear_lines(&mut self) {
        let mut cleared = 0u64;
        let mut y = H as i32 - 1;
        while y >= 0 {
            if self.board[y as usize].iter().all(|c| c.is_some()) {
                cleared += 1;
                for yy in (1..=y as usize).rev() {
                    self.board[yy] = self.board[yy - 1];
                }
                self.board[0] = [None; W];
            } else {
                y -= 1;
            }
        }
        if cleared > 0 {
            let points = [0u64, 100, 300, 500, 800][cleared as usize] * self.level();
            self.score += points;
            self.lines += cleared;
        }
    }
}

struct TetrisApp {
    game: Tetris,
    last_drop: Instant,
    paused: bool,
}

impl eframe::App for TetrisApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // input keyboard
        ctx.input(|i| {
            if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::A) {
                self.game.try_move(-1);
            }
            if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::D) {
                self.game.try_move(1);
            }
            if i.key_pressed(egui::Key::ArrowDown) || i.key_pressed(egui::Key::S) {
                self.game.step_down();
                self.last_drop = Instant::now();
            }
            if i.key_pressed(egui::Key::ArrowUp) || i.key_pressed(egui::Key::X) || i.key_pressed(egui::Key::W) {
                self.game.try_rotate();
            }
            if i.key_pressed(egui::Key::Space) {
                self.game.hard_drop();
                self.last_drop = Instant::now();
            }
            if i.key_pressed(egui::Key::P) {
                self.paused = !self.paused;
            }
        });

        if !self.paused && !self.game.over {
            if self.last_drop.elapsed() >= Duration::from_millis(self.game.drop_interval_ms()) {
                self.game.step_down();
                self.last_drop = Instant::now();
            }
            ctx.request_repaint_after(Duration::from_millis(50));
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Tetris");
                if ui.button("🔄 Ulang").clicked() {
                    self.game = Tetris::new(self.game.rng.next_u64());
                    self.paused = false;
                    self.last_drop = Instant::now();
                }
                if ui.button(if self.paused { "▶ Lanjut" } else { "⏸ Jeda (P)" }).clicked() {
                    self.paused = !self.paused;
                }
                ui.label(format!("Skor: {} · Baris: {} · Level: {}", self.game.score, self.game.lines, self.game.level()));
            });
            if self.game.over {
                ui.label(egui::RichText::new("GAME OVER — klik Ulang untuk main lagi").strong().color(egui::Color32::RED));
            }
            if self.paused {
                ui.label("Dijeda — tekan P atau tombol Lanjut.");
            }

            let cell = 24.0f32;
            let (rect, _) = ui.allocate_exact_size(egui::vec2(W as f32 * cell, H as f32 * cell), egui::Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(rect, egui::Rounding::ZERO, egui::Color32::from_rgb(14, 16, 22));
            let draw_cell = |painter: &egui::Painter, gx: usize, gy: usize, color: egui::Color32| {
                let r = egui::Rect::from_min_size(
                    egui::pos2(rect.min.x + gx as f32 * cell + 1.0, rect.min.y + gy as f32 * cell + 1.0),
                    egui::vec2(cell - 2.0, cell - 2.0),
                );
                painter.rect_filled(r, egui::Rounding::same(3.0), color);
            };
            for y in 0..H {
                for x in 0..W {
                    if let Some(id) = self.game.board[y][x] {
                        draw_cell(&painter, x, y, piece_color(id));
                    }
                }
            }
            if let Some((id, rot, ax, ay)) = self.game.active {
                for (cx, cy) in piece_cells(id, rot) {
                    let (bx, by) = (ax + cx, ay + cy);
                    if by >= 0 && bx >= 0 && bx < W as i32 && by < H as i32 {
                        draw_cell(&painter, bx as usize, by as usize, piece_color(id));
                    }
                }
            }
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("tetris-gui — Tetris modern egui. Kontrol: panah/WASD bergerak, ↑/X rotasi, Space jatuh keras, P jeda. --smoke untuk tes logika.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut g = Tetris::new(42);
        for _ in 0..5 {
            g.hard_drop();
            if g.over {
                break;
            }
        }
        let filled = g.board.iter().flatten().filter(|c| c.is_some()).count();
        println!("smoke: skor={} baris={} sel_terisi={} game_over={}", g.score, g.lines, filled, g.over);
        return;
    }
    let app = TetrisApp {
        game: Tetris::new(tools_shared::Rng::from_system().next_u64()),
        last_drop: Instant::now(),
        paused: false,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([420.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Tetris",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_logic() {
        let mut g = Tetris::new(42);
        for _ in 0..5 {
            g.hard_drop();
        }
        let filled = g.board.iter().flatten().filter(|c| c.is_some()).count();
        assert!(filled >= 20);
    }
}
