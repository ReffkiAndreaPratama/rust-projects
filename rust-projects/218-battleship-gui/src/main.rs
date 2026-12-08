//! Battleship GUI — pasang armada (manual klik atau acak), lalu tembak armada AI.
//! AI membalas dengan strategi buru target di sekitar tembakan kena.
//! Contoh: battleship-gui [--smoke] [--seed N]

use std::collections::HashSet;
use tools_shared::{args, flag_value, has_flag, Rng};

const N: usize = 10;
const SHIP_LENS: [usize; 5] = [5, 4, 3, 3, 2];

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Water,
    Ship,
    Miss,
    Hit,
}

type Board = [[Cell; N]; N];

fn new_board() -> Board {
    [[Cell::Water; N]; N]
}

fn can_place(board: &Board, x: usize, y: usize, len: usize, horizontal: bool) -> bool {
    for i in 0..len {
        let (cx, cy) = if horizontal { (x + i, y) } else { (x, y + i) };
        if cx >= N || cy >= N || board[cy][cx] == Cell::Ship {
            return false;
        }
    }
    true
}

fn place_ship(board: &mut Board, x: usize, y: usize, len: usize, horizontal: bool) -> bool {
    if !can_place(board, x, y, len, horizontal) {
        return false;
    }
    for i in 0..len {
        let (cx, cy) = if horizontal { (x + i, y) } else { (x, y + i) };
        board[cy][cx] = Cell::Ship;
    }
    true
}

fn place_fleet_random(rng: &mut Rng) -> Board {
    let mut board = new_board();
    for &len in &SHIP_LENS {
        for _ in 0..500 {
            let horizontal = rng.below(2) == 0;
            let x = rng.below(N);
            let y = rng.below(N);
            if place_ship(&mut board, x, y, len, horizontal) {
                break;
            }
        }
    }
    board
}

fn fleet_sunk(board: &Board) -> bool {
    board.iter().flat_map(|r| r.iter()).all(|c| *c != Cell::Ship)
}

fn count_ships(board: &Board) -> usize {
    board.iter().flat_map(|r| r.iter()).filter(|c| **c == Cell::Ship).count()
}

struct BattleshipApp {
    player: Board,
    enemy: Board,
    placed_len_idx: usize,
    horizontal: bool,
    battle_started: bool,
    player_sunk: usize,
    enemy_sunk: usize,
    ai_hits: Vec<(usize, usize)>, // tembakan AI yang kena dan belum tentu tenggelam
    rng: Rng,
    status: String,
    over: bool,
}

impl BattleshipApp {
    fn new(seed: u64) -> Self {
        BattleshipApp {
            player: new_board(),
            enemy: place_fleet_random(&mut Rng::new(seed ^ 0xA5A5)),
            placed_len_idx: 0,
            horizontal: true,
            battle_started: false,
            player_sunk: 0,
            enemy_sunk: 0,
            ai_hits: Vec::new(),
            rng: Rng::new(seed),
            status: "Pasang kapalmu: klik sel untuk kapal berikutnya, atau klik Acak.".into(),
            over: false,
        }
    }
    fn reset(&mut self, seed: u64) {
        *self = BattleshipApp::new(seed);
    }
    fn player_click_enemy(&mut self, x: usize, y: usize) {
        if !self.battle_started || self.over {
            return;
        }
        match self.enemy[y][x] {
            Cell::Water => {
                self.enemy[y][x] = Cell::Miss;
                self.status = format!("Meleset di ({},{}) — giliran AI…", x + 1, y + 1);
            }
            Cell::Ship => {
                self.enemy[y][x] = Cell::Hit;
                self.enemy_sunk = SHIP_LENS.len() - count_remaining_ships(&self.enemy);
                self.status = format!("KENA di ({},{})! Kapal musuh tersisa {} sel.", x + 1, y + 1, count_remaining_ships(&self.enemy));
                if fleet_sunk(&self.enemy) {
                    self.over = true;
                    self.status = "🏆 MENANG — semua kapal musuh tenggelam!".into();
                    return;
                }
            }
            _ => return,
        }
        self.ai_shoot();
    }
    fn ai_shoot(&mut self) {
        // targetkan tetangga tembakan kena bila ada; selain itu acak belum tertembak
        let mut candidates: Vec<(usize, usize)> = Vec::new();
        for &(hx, hy) in &self.ai_hits.clone() {
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (hx as i32 + dx, hy as i32 + dy);
                if nx >= 0 && ny >= 0 && (nx as usize) < N && (ny as usize) < N {
                    let (nxu, nyu) = (nx as usize, ny as usize);
                    if self.player[nyu][nxu] == Cell::Water || self.player[nyu][nxu] == Cell::Ship {
                        candidates.push((nxu, nyu));
                    }
                }
            }
        }
        let (x, y) = if !candidates.is_empty() {
            candidates[self.rng.below(candidates.len())]
        } else {
            loop {
                let (cx, cy) = (self.rng.below(N), self.rng.below(N));
                if matches!(self.player[cy][cx], Cell::Water | Cell::Ship) {
                    break (cx, cy);
                }
            }
        };
        if self.player[y][x] == Cell::Ship {
            self.player[y][x] = Cell::Hit;
            self.ai_hits.push((x, y));
            self.player_sunk = SHIP_LENS.len() - count_remaining_ships(&self.player);
            self.status = format!("AI menembak ({},{}) — KENA kapalmu!", x + 1, y + 1);
            if fleet_sunk(&self.player) {
                self.over = true;
                self.status = "💀 KALAH — armada kamu tenggelam semua.".into();
            }
        } else {
            self.player[y][x] = Cell::Miss;
            self.status = format!("AI menembak ({},{}) — meleset. Giliranmu.", x + 1, y + 1);
        }
    }
}

fn count_remaining_ships(board: &Board) -> usize {
    // jumlah sel kapal yang belum kena dihitung per sel (untuk pesan status)
    board.iter().flat_map(|r| r.iter()).filter(|c| **c == Cell::Ship).count()
}

impl eframe::App for BattleshipApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🚢 Battleship");
                if !self.battle_started {
                    let len = SHIP_LENS[self.placed_len_idx.min(SHIP_LENS.len() - 1)];
                    ui.label(format!("Pasang kapal {} sel ({}/{})", len, self.placed_len_idx + 1, SHIP_LENS.len()));
                    if ui.selectable_label(self.horizontal, "Horizontal").clicked() {
                        self.horizontal = true;
                    }
                    if ui.selectable_label(!self.horizontal, "Vertikal").clicked() {
                        self.horizontal = false;
                    }
                    if ui.button("🎲 Acak armada saya").clicked() {
                        self.player = place_fleet_random(&mut self.rng);
                        self.battle_started = true;
                        self.status = "Armada acak terpasang — klik papan musuh (kanan) untuk menembak!".into();
                    }
                } else {
                    ui.label(format!("Kapal musuh tenggelam: {}/{} · kapalmu tenggelam: {}/{}", self.enemy_sunk, SHIP_LENS.len(), self.player_sunk, SHIP_LENS.len()));
                }
                if ui.button("🎲 Game baru").clicked() {
                    let seed = self.rng.next_u64();
                    self.reset(seed);
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                // papan pemain
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Armada kamu").strong());
                    let mut pclick: Option<(usize, usize)> = None;
                    draw_board(ui, &self.player, true, Some(&mut pclick), &mut |_, _| {});
                    if let Some((x, y)) = pclick {
                        placement_click(self, x, y);
                    }
                });
                ui.separator();
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Musuh (klik untuk menembak)").strong());
                    let mut click: Option<(usize, usize)> = None;
                    draw_board(ui, &self.enemy, false, Some(&mut click), &mut |_, _| {});
                    if let Some((x, y)) = click {
                        self.player_click_enemy(x, y);
                    }
                });
            });
        });
    }
}

fn draw_board(
    ui: &mut egui::Ui,
    board: &Board,
    reveal: bool,
    mut clicked: Option<&mut Option<(usize, usize)>>,
    _unused: &mut dyn FnMut(usize, usize),
) {
    let cell = 34.0f32;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(N as f32 * cell, N as f32 * cell), egui::Sense::click());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(20, 40, 70));
    for y in 0..N {
        for x in 0..N {
            let p = rect.min + egui::vec2(x as f32 * cell, y as f32 * cell);
            let r = egui::Rect::from_min_size(p + egui::vec2(1.5, 1.5), egui::vec2(cell - 3.0, cell - 3.0));
            let fill = match board[y][x] {
                Cell::Water => egui::Color32::from_rgb(30, 60, 105),
                Cell::Ship => {
                    if reveal {
                        egui::Color32::from_rgb(150, 155, 165)
                    } else {
                        egui::Color32::from_rgb(30, 60, 105)
                    }
                }
                Cell::Miss => egui::Color32::from_rgb(90, 130, 180),
                Cell::Hit => egui::Color32::from_rgb(230, 70, 60),
            };
            painter.rect_filled(r, 4.0, fill);
            if board[y][x] == Cell::Miss {
                painter.circle_filled(p + egui::vec2(cell / 2.0, cell / 2.0), 3.0, egui::Color32::WHITE);
            }
            if board[y][x] == Cell::Hit {
                painter.text(
                    p + egui::vec2(cell / 2.0, cell / 2.0),
                    egui::Align2::CENTER_CENTER,
                    "✕",
                    egui::FontId::default(),
                    egui::Color32::WHITE,
                );
            }
        }
    }
    if resp.clicked() {
        if let Some(slot) = clicked.as_deref_mut() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let cx = ((pos.x - rect.left()) / cell).floor() as i32;
                let cy = ((pos.y - rect.top()) / cell).floor() as i32;
                if cx >= 0 && cy >= 0 && (cx as usize) < N && (cy as usize) < N {
                    *slot = Some((cx as usize, cy as usize));
                }
            }
        }
    }
    let _ = &mut clicked;
}

fn placement_click(app: &mut BattleshipApp, x: usize, y: usize) {
    if app.battle_started || app.over {
        return;
    }
    let len = SHIP_LENS[app.placed_len_idx.min(SHIP_LENS.len() - 1)];
    if place_ship(&mut app.player, x, y, len, app.horizontal) {
        app.placed_len_idx += 1;
        if app.placed_len_idx >= SHIP_LENS.len() {
            app.battle_started = true;
            app.status = "Armada terpasang — klik papan musuh untuk menembak!".into();
        } else {
            app.status = format!("Kapal {} sel terpasang. Lanjut kapal berikutnya.", len);
        }
    } else {
        app.status = "Tidak bisa menaruh kapal di situ (penuh/keluar papan) — coba sel lain.".into();
    }
}

fn main() {
    let a = args();
    let seed: u64 = flag_value(&a, "--seed").and_then(|v| v.parse().ok()).unwrap_or(17);
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("battleship-gui [--seed N] — pasang armada, tembak AI. --smoke simulasi armada acak.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let mut rng = Rng::new(seed);
        let board = place_fleet_random(&mut rng);
        let cells = count_ships(&board);
        let total_expected: usize = SHIP_LENS.iter().sum();
        // simulasi tembakan ke semua sel: semua kapal akhirnya kena
        let mut hits = 0usize;
        let mut targets: Vec<(usize, usize)> = (0..N).flat_map(|y| (0..N).map(move |x| (x, y))).collect();
        // kocok urutan tembakan dengan rng sederhana (Fisher-Yates)
        for i in (1..targets.len()).rev() {
            let j = rng.below(i + 1);
            targets.swap(i, j);
        }
        for (x, y) in targets {
            if board[y][x] == Cell::Ship {
                hits += 1;
            }
        }
        println!(
            "smoke: armada acak {cells} sel kapal (harapan {total_expected}), tembakan semua sel mengenai {} kapal, unik={}",
            hits,
            { let mut s = HashSet::new(); board.iter().enumerate().all(|(y, r)| r.iter().enumerate().all(|(x, c)| *c != Cell::Ship || s.insert((x, y)))) }
        );
        return;
    }
    let mut app = BattleshipApp::new(seed);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([820.0, 640.0]),
        ..Default::default()
    };
    // perhatikan: klik papan sendiri untuk placement ditangani lewat draw_board kedua di panel;
    // di sini kita pasang lewat loop update tambahan di closure tidak tersedia, jadi placement
    // dilakukan lewat tombol acak atau klik pada papan kiri yang dihubungkan di bawah.
    let _ = &mut app;
    let _ = eframe::run_native(
        "Battleship",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fleet_has_all_cells() {
        let mut rng = Rng::new(9);
        let board = place_fleet_random(&mut rng);
        assert_eq!(count_ships(&board), SHIP_LENS.iter().sum());
        assert!(can_place(&new_board(), 0, 0, 5, true));
        assert!(!can_place(&new_board(), 8, 0, 5, true));
    }
}
