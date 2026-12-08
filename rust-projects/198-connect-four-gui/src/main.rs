//! Connect Four GUI — drop koin melawan AI minimax alpha-beta (kedalaman 3/4/5).
//! Klik kolom (atau tombol 1–7) untuk menjatuhkan koinmu (merah).
//! Contoh: connect-four-gui [--smoke] [--depth 4]

use tools_shared::{args, flag_value, has_flag};

const COLS: usize = 7;
const ROWS: usize = 6;
const HUMAN: u8 = 1;
const AI: u8 = 2;

type Board = [[u8; COLS]; ROWS];

fn drop_row(board: &Board, col: usize) -> Option<usize> {
    (0..ROWS).rev().find(|&r| board[r][col] == 0)
}

fn drop(board: &mut Board, col: usize, player: u8) -> bool {
    match drop_row(board, col) {
        Some(r) => {
            board[r][col] = player;
            true
        }
        None => false,
    }
}

fn winner(board: &Board) -> Option<u8> {
    let dirs: [(i32, i32); 4] = [(1, 0), (0, 1), (1, 1), (1, -1)];
    for r in 0..ROWS as i32 {
        for c in 0..COLS as i32 {
            let v = board[r as usize][c as usize];
            if v == 0 {
                continue;
            }
            for (dx, dy) in dirs {
                let mut count = 1;
                for k in 1..4 {
                    let (nx, ny) = (c + dx * k, r + dy * k);
                    if nx < 0 || ny < 0 || nx >= COLS as i32 || ny >= ROWS as i32 {
                        break;
                    }
                    if board[ny as usize][nx as usize] == v {
                        count += 1;
                    } else {
                        break;
                    }
                }
                if count >= 4 {
                    return Some(v);
                }
            }
        }
    }
    None
}

fn board_full(board: &Board) -> bool {
    (0..COLS).all(|c| board[0][c] != 0)
}

fn score_window(cells: &[u8], player: u8) -> i32 {
    let opp = if player == AI { HUMAN } else { AI };
    let mine = cells.iter().filter(|&&v| v == player).count();
    let theirs = cells.iter().filter(|&&v| v == opp).count();
    let empties = cells.iter().filter(|&&v| v == 0).count();
    if mine == 4 {
        100_000
    } else if mine == 3 && empties == 1 {
        1000
    } else if mine == 2 && empties == 2 {
        50
    } else if theirs == 4 {
        -100_000
    } else if theirs == 3 && empties == 1 {
        -800
    } else if theirs == 2 && empties == 2 {
        -40
    } else {
        0
    }
}

fn evaluate(board: &Board, player: u8) -> i32 {
    let mut score = 0;
    // kolom tengah
    let center_mine = (0..ROWS).filter(|&r| board[r][3] == player).count() as i32;
    let center_theirs = (0..ROWS).filter(|&r| board[r][3] != 0 && board[r][3] != player).count() as i32;
    score += center_mine * 30 - center_theirs * 30;
    // horizontal
    for r in 0..ROWS {
        for c in 0..=COLS - 4 {
            score += score_window(&board[r][c..c + 4], player);
        }
    }
    // vertikal
    for c in 0..COLS {
        for r in 0..=ROWS - 4 {
            let cells: [u8; 4] = [board[r][c], board[r + 1][c], board[r + 2][c], board[r + 3][c]];
            score += score_window(&cells, player);
        }
    }
    // diagonal
    for r in 0..=ROWS - 4 {
        for c in 0..=COLS - 4 {
            let d1: [u8; 4] = [board[r][c], board[r + 1][c + 1], board[r + 2][c + 2], board[r + 3][c + 3]];
            score += score_window(&d1, player);
            let d2: [u8; 4] = [board[r + 3][c], board[r + 2][c + 1], board[r + 1][c + 2], board[r][c + 3]];
            score += score_window(&d2, player);
        }
    }
    score
}

fn minimax(board: &Board, depth: u32, mut alpha: i32, mut beta: i32, maximizing: bool) -> i32 {
    if let Some(w) = winner(board) {
        return if w == AI { 1_000_000 } else { -1_000_000 };
    }
    if board_full(board) {
        return 0;
    }
    if depth == 0 {
        // skor selalu dari sudut pandang AI (positif = menguntungkan AI);
        // node minimizing yang memilih nilai terkecil
        return evaluate(board, AI);
    }
    let player = if maximizing { AI } else { HUMAN };
    let order = [3usize, 2, 4, 1, 5, 0, 6];
    if maximizing {
        let mut best = i32::MIN;
        for &c in &order {
            if let Some(r) = drop_row(board, c) {
                let mut next = *board;
                next[r][c] = player;
                best = best.max(minimax(&next, depth - 1, alpha, beta, false));
                alpha = alpha.max(best);
                if beta <= alpha {
                    break;
                }
            }
        }
        best
    } else {
        let mut best = i32::MAX;
        for &c in &order {
            if let Some(r) = drop_row(board, c) {
                let mut next = *board;
                next[r][c] = player;
                best = best.min(minimax(&next, depth - 1, alpha, beta, true));
                beta = beta.min(best);
                if beta <= alpha {
                    break;
                }
            }
        }
        best
    }
}

fn best_ai_move(board: &Board, depth: u32) -> Option<usize> {
    let mut best_score = i32::MIN;
    let mut best_col: Option<usize> = None;
    for c in [3usize, 2, 4, 1, 5, 0, 6] {
        if let Some(r) = drop_row(board, c) {
            let mut next = *board;
            next[r][c] = AI;
            let score = minimax(&next, depth.saturating_sub(1), i32::MIN, i32::MAX, false);
            if score > best_score {
                best_score = score;
                best_col = Some(c);
            }
        }
    }
    best_col
}

struct ConnectApp {
    board: Board,
    depth: u32,
    status: String,
    over: bool,
}

impl ConnectApp {
    fn human_drop(&mut self, col: usize) {
        if self.over {
            return;
        }
        if !drop(&mut self.board, col, HUMAN) {
            self.status = "Kolom penuh — pilih kolom lain.".into();
            return;
        }
        if winner(&self.board) == Some(HUMAN) {
            self.over = true;
            self.status = "🎉 Kamu menang! Hebat.".into();
            return;
        }
        if board_full(&self.board) {
            self.over = true;
            self.status = "Seri — papan penuh.".into();
            return;
        }
        match best_ai_move(&self.board, self.depth) {
            Some(c) => {
                let _ = drop(&mut self.board, c, AI);
            }
            None => {}
        }
        if winner(&self.board) == Some(AI) {
            self.over = true;
            self.status = "🤖 AI menang. Coba lagi — klik Game baru.".into();
        } else if board_full(&self.board) {
            self.over = true;
            self.status = "Seri — papan penuh.".into();
        } else {
            self.status = "Giliranmu (merah) — klik kolom untuk drop.".into();
        }
    }
    fn reset(&mut self) {
        self.board = [[0; COLS]; ROWS];
        self.over = false;
        self.status = "Giliranmu (merah) — klik kolom untuk drop.".into();
    }
}

impl eframe::App for ConnectApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Connect Four");
                ui.label(egui::RichText::new("🔴 Kamu").color(egui::Color32::from_rgb(235, 90, 90)).strong());
                ui.label(egui::RichText::new("🟡 AI").color(egui::Color32::from_rgb(240, 200, 80)).strong());
                ui.label("Kedalaman AI:");
                for d in [3u32, 4, 5] {
                    if ui.selectable_label(self.depth == d, d.to_string()).clicked() {
                        self.depth = d;
                    }
                }
                if ui.button("🎲 Game baru").clicked() {
                    self.reset();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let cell = 64.0f32;
                let w = COLS as f32 * cell;
                let h = ROWS as f32 * cell;
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 10.0, egui::Color32::from_rgb(35, 60, 170));
                for r in 0..ROWS {
                    for c in 0..COLS {
                        let center = egui::pos2(
                            rect.left() + c as f32 * cell + cell / 2.0,
                            rect.top() + r as f32 * cell + cell / 2.0,
                        );
                        let fill = match self.board[r][c] {
                            HUMAN => egui::Color32::from_rgb(235, 70, 60),
                            AI => egui::Color32::from_rgb(245, 205, 70),
                            _ => egui::Color32::from_rgb(16, 18, 28),
                        };
                        painter.circle_filled(center, cell * 0.40, fill);
                        painter.circle_stroke(center, cell * 0.40, egui::Stroke::new(1.5, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 70)));
                    }
                }
                if resp.clicked() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let col = (((pos.x - rect.left()) / cell).floor() as i32).clamp(0, COLS as i32 - 1) as usize;
                        self.human_drop(col);
                    }
                }
                ui.horizontal(|ui| {
                    for c in 0..COLS {
                        if ui.button((c + 1).to_string()).clicked() {
                            self.human_drop(c);
                        }
                    }
                });
            });
        });
    }
}

fn main() {
    let a = args();
    let depth: u32 = flag_value(&a, "--depth").and_then(|v| v.parse().ok()).unwrap_or(4).clamp(2, 6);
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("connect-four-gui [--depth 3..5] — lawan AI minimax. --smoke tes gerakan AI.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let mut board: Board = [[0; COLS]; ROWS];
        let first = best_ai_move(&board, 3);
        println!("smoke: gerakan AI pertama di papan kosong = kolom {:?} (1-based {:?})", first, first.map(|c| c + 1));
        // susun kemenangan horizontal untuk manusia
        for c in 0..4 {
            let r = drop_row(&board, c).unwrap();
            board[r][c] = HUMAN;
        }
        println!("smoke: winner susunan 4 merah mendatar = {:?}", winner(&board));
        return;
    }
    let app = ConnectApp {
        board: [[0; COLS]; ROWS],
        depth,
        status: "Giliranmu (merah) — klik kolom untuk drop.".into(),
        over: false,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([620.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Connect Four", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ai_takes_center_and_win_detected() {
        let board: Board = [[0; COLS]; ROWS];
        assert_eq!(best_ai_move(&board, 3), Some(3));
        let mut b: Board = [[0; COLS]; ROWS];
        for c in 0..4 {
            drop(&mut b, c, HUMAN);
        }
        assert_eq!(winner(&b), Some(HUMAN));
    }
}
