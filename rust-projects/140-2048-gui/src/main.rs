//! 2048 GUI — papan geser modern egui dengan skor tertinggi tersimpan.
//! Kontrol: tombol panah / WASD. Contoh: 2048-gui [--smoke]

use std::fs;
use std::path::Path;
use tools_shared::{args, read_lines, write_lines, Rng};

type Board = [[u32; 4]; 4];

fn spawn(board: &mut Board, rng: &mut Rng) {
    let mut empties: Vec<(usize, usize)> = Vec::new();
    for y in 0..4 {
        for x in 0..4 {
            if board[y][x] == 0 {
                empties.push((x, y));
            }
        }
    }
    if empties.is_empty() {
        return;
    }
    let (x, y) = empties[rng.below(empties.len())];
    board[y][x] = if rng.below(10) == 0 { 4 } else { 2 };
}

fn slide_left(line: [u32; 4]) -> ([u32; 4], u32) {
    let compact: Vec<u32> = line.into_iter().filter(|v| *v != 0).collect();
    let mut out = [0u32; 4];
    let mut gain = 0u32;
    let mut i = 0;
    let mut j = 0;
    while i < compact.len() {
        if i + 1 < compact.len() && compact[i] == compact[i + 1] {
            out[j] = compact[i] * 2;
            gain += out[j];
            i += 2;
        } else {
            out[j] = compact[i];
            i += 1;
        }
        j += 1;
    }
    (out, gain)
}

fn get_line(board: &Board, dir: char, i: usize) -> [u32; 4] {
    match dir {
        'l' => board[i],
        'r' => [board[i][3], board[i][2], board[i][1], board[i][0]],
        'u' => [board[0][i], board[1][i], board[2][i], board[3][i]],
        'd' => [board[3][i], board[2][i], board[1][i], board[0][i]],
        _ => board[i],
    }
}

fn set_line(board: &mut Board, dir: char, i: usize, val: [u32; 4]) {
    match dir {
        'l' => board[i] = val,
        'r' => board[i] = [val[3], val[2], val[1], val[0]],
        'u' => {
            for y in 0..4 {
                board[y][i] = val[y];
            }
        }
        'd' => {
            for y in 0..4 {
                board[y][i] = val[3 - y];
            }
        }
        _ => {}
    }
}

fn move_dir(board: &mut Board, dir: char) -> (bool, u32) {
    let before = *board;
    let mut gain = 0u32;
    for i in 0..4 {
        let (new_line, g) = slide_left(get_line(board, dir, i));
        gain += g;
        set_line(board, dir, i, new_line);
    }
    (*board != before, gain)
}

fn has_moves(board: &Board) -> bool {
    for y in 0..4 {
        for x in 0..4 {
            if board[y][x] == 0 {
                return true;
            }
            if x < 3 && board[y][x] == board[y][x + 1] {
                return true;
            }
            if y < 3 && board[y][x] == board[y + 1][x] {
                return true;
            }
        }
    }
    false
}

fn tile_color(v: u32) -> egui::Color32 {
    match v {
        0 => egui::Color32::from_rgb(205, 193, 180),
        2 => egui::Color32::from_rgb(238, 228, 218),
        4 => egui::Color32::from_rgb(237, 224, 200),
        8 => egui::Color32::from_rgb(242, 177, 121),
        16 => egui::Color32::from_rgb(245, 149, 99),
        32 => egui::Color32::from_rgb(246, 124, 95),
        64 => egui::Color32::from_rgb(246, 94, 59),
        128 => egui::Color32::from_rgb(237, 207, 114),
        256 => egui::Color32::from_rgb(237, 204, 97),
        512 => egui::Color32::from_rgb(237, 200, 80),
        1024 => egui::Color32::from_rgb(237, 197, 63),
        2048 => egui::Color32::from_rgb(237, 194, 46),
        _ => egui::Color32::from_rgb(60, 58, 50),
    }
}

const HS_FILE: &str = "2048-gui-highscore.txt";

fn load_high() -> u32 {
    read_lines(Path::new(HS_FILE))
        .first()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

struct Game2048 {
    board: Board,
    score: u32,
    high: u32,
    rng: Rng,
}

impl Game2048 {
    fn new(seed: u64) -> Self {
        let mut g = Game2048 {
            board: [[0; 4]; 4],
            score: 0,
            high: load_high(),
            rng: Rng::new(seed),
        };
        spawn(&mut g.board, &mut g.rng);
        spawn(&mut g.board, &mut g.rng);
        g
    }
    fn do_move(&mut self, dir: char) {
        let (moved, gain) = move_dir(&mut self.board, dir);
        if moved {
            self.score += gain;
            spawn(&mut self.board, &mut self.rng);
            if self.score > self.high {
                self.high = self.score;
                let _ = write_lines(Path::new(HS_FILE), &[self.high.to_string()]);
            }
        }
    }
    fn reset(&mut self) {
        self.board = [[0; 4]; 4];
        self.score = 0;
        spawn(&mut self.board, &mut self.rng);
        spawn(&mut self.board, &mut self.rng);
    }
}

impl eframe::App for Game2048 {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut mv: Option<char> = None;
        ctx.input(|i| {
            if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::A) {
                mv = Some('l');
            } else if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::D) {
                mv = Some('r');
            } else if i.key_pressed(egui::Key::ArrowUp) || i.key_pressed(egui::Key::W) {
                mv = Some('u');
            } else if i.key_pressed(egui::Key::ArrowDown) || i.key_pressed(egui::Key::S) {
                mv = Some('d');
            }
        });
        if let Some(d) = mv {
            self.do_move(d);
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("2048");
                ui.label(format!("Skor: {} · Tertinggi: {}", self.score, self.high));
                if ui.button("🔄 Baru").clicked() {
                    self.reset();
                }
            });
            let over = !has_moves(&self.board);
            let won = self.board.iter().flatten().any(|v| *v >= 2048);
            if over {
                ui.label(egui::RichText::new("Game over — tidak ada gerakan tersisa.").strong().color(egui::Color32::RED));
            } else if won {
                ui.label(egui::RichText::new("🎉 Kamu mencapai 2048! Terus bermain.").strong().color(egui::Color32::from_rgb(240, 200, 60)));
            }
            for y in 0..4 {
                ui.horizontal(|ui| {
                    for x in 0..4 {
                        let v = self.board[y][x];
                        let text = if v == 0 { String::new() } else { v.to_string() };
                        let text_color = if v <= 4 {
                            egui::Color32::from_rgb(119, 110, 101)
                        } else {
                            egui::Color32::WHITE
                        };
                        let btn = egui::Button::new(
                            egui::RichText::new(text).size(24.0).strong().color(text_color),
                        )
                        .fill(tile_color(v))
                        .min_size(egui::vec2(72.0, 72.0));
                        ui.add(btn);
                    }
                });
            }
            ui.label("Kontrol: tombol panah atau WASD");
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("2048-gui — 2048 modern egui (panah/WASD). --smoke untuk tes logika.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut g = Game2048::new(7);
        let mut rng = Rng::new(99);
        for _ in 0..20 {
            let d = ['l', 'r', 'u', 'd'][rng.below(4)];
            g.do_move(d);
        }
        let max_tile = g.board.iter().flatten().max().copied().unwrap_or(0);
        println!("smoke: skor={} ubin_maks={max_tile}", g.score);
        return;
    }
    let app = Game2048::new(Rng::from_system().next_u64());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([520.0, 560.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "2048",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
    let _ = fs::metadata("");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slide_and_move() {
        assert_eq!(slide_left([2, 2, 2, 0]), ([4, 2, 0, 0], 4));
        let mut g = Game2048::new(3);
        g.do_move('l');
        assert!(g.board.iter().flatten().filter(|v| **v != 0).count() >= 2);
    }
}
