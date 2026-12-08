//! Chess GUI — catur lengkap egui: gerakan legal, check/checkmate/stalemate,
//! castling, en passant, promosi otomatis jadi ratu, undo. Terinspirasi chess.com/lichess.
//! Contoh: chess-gui [--smoke]

use tools_shared::{args, Rng};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

#[derive(Clone, Copy, PartialEq)]
struct Piece {
    kind: Kind,
    white: bool,
}

#[derive(Clone, Copy)]
struct Move {
    from: usize,
    to: usize,
    promo_queen: bool,
    castle: bool,
    ep_capture: bool,
    double_push: bool,
}

#[derive(Clone)]
struct State {
    board: [Option<Piece>; 64],
    white_turn: bool,
    castling: u32, // bit0 WK, bit1 WQ, bit2 BK, bit3 BQ
    ep: Option<usize>,
}

fn idx(x: usize, y: usize) -> usize {
    y * 8 + x
}
fn sq_name(i: usize) -> String {
    format!("{}{}", (b'a' + (i % 8) as u8) as char, 8 - (i / 8) as u8)
}

impl State {
    fn initial() -> Self {
        let mut board: [Option<Piece>; 64] = [None; 64];
        let back = [
            Kind::Rook,
            Kind::Knight,
            Kind::Bishop,
            Kind::Queen,
            Kind::King,
            Kind::Bishop,
            Kind::Knight,
            Kind::Rook,
        ];
        for x in 0..8 {
            board[idx(x, 0)] = Some(Piece { kind: back[x], white: false });
            board[idx(x, 1)] = Some(Piece { kind: Kind::Pawn, white: false });
            board[idx(x, 6)] = Some(Piece { kind: Kind::Pawn, white: true });
            board[idx(x, 7)] = Some(Piece { kind: back[x], white: true });
        }
        State {
            board,
            white_turn: true,
            castling: 0b1111,
            ep: None,
        }
    }
    fn king_pos(&self, white: bool) -> Option<usize> {
        self.board.iter().position(|p| *p == Some(Piece { kind: Kind::King, white }))
    }
    fn attacked(&self, sq: usize, by_white: bool) -> bool {
        let (x, y) = ((sq % 8) as i32, (sq / 8) as i32);
        let at = |xx: i32, yy: i32| -> Option<Piece> {
            if xx < 0 || xx > 7 || yy < 0 || yy > 7 {
                None
            } else {
                self.board[(yy * 8 + xx) as usize]
            }
        };
        // pion penyerang (pion putih menyerang dari bawah target: y+1)
        let pawn_y = if by_white { y + 1 } else { y - 1 };
        for dx in [-1, 1] {
            if at(x + dx, pawn_y) == Some(Piece { kind: Kind::Pawn, white: by_white }) {
                return true;
            }
        }
        for (dx, dy) in [(1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2)] {
            if at(x + dx, y + dy) == Some(Piece { kind: Kind::Knight, white: by_white }) {
                return true;
            }
        }
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                if at(x + dx, y + dy) == Some(Piece { kind: Kind::King, white: by_white }) {
                    return true;
                }
            }
        }
        let slide = |dirs: &[(i32, i32)], kinds: &[Kind]| -> bool {
            for &(dx, dy) in dirs {
                let (mut nx, mut ny) = (x + dx, y + dy);
                while (0..8).contains(&nx) && (0..8).contains(&ny) {
                    if let Some(p) = at(nx, ny) {
                        if p.white == by_white && kinds.contains(&p.kind) {
                            return true;
                        }
                        break;
                    }
                    nx += dx;
                    ny += dy;
                }
            }
            false
        };
        slide(&[(1, 0), (-1, 0), (0, 1), (0, -1)], &[Kind::Rook, Kind::Queen])
            || slide(&[(1, 1), (1, -1), (-1, 1), (-1, -1)], &[Kind::Bishop, Kind::Queen])
    }
    fn in_check(&self, white: bool) -> bool {
        self.king_pos(white)
            .map(|k| self.attacked(k, !white))
            .unwrap_or(false)
    }

    fn pseudo_moves(&self, white: bool) -> Vec<Move> {
        let mut moves = Vec::new();
        for from in 0..64 {
            let Some(piece) = self.board[from] else { continue };
            if piece.white != white {
                continue;
            }
            let (x, y) = ((from % 8) as i32, (from / 8) as i32);
            let push = |moves: &mut Vec<Move>, to: usize, promo_queen: bool, castle: bool, ep: bool, dbl: bool| {
                moves.push(Move {
                    from,
                    to,
                    promo_queen,
                    castle,
                    ep_capture: ep,
                    double_push: dbl,
                });
            };
            match piece.kind {
                Kind::Pawn => {
                    let dir: i32 = if white { -1 } else { 1 };
                    let start_row: i32 = if white { 6 } else { 1 };
                    let promo_row: i32 = if white { 0 } else { 7 };
                    let one_y = y + dir;
                    if (0..8).contains(&one_y) && self.board[idx(x as usize, one_y as usize)].is_none() {
                        push(&mut moves, idx(x as usize, one_y as usize), one_y == promo_row, false, false, false);
                        let two_y = y + 2 * dir;
                        if y == start_row && self.board[idx(x as usize, two_y as usize)].is_none() {
                            push(&mut moves, idx(x as usize, two_y as usize), false, false, false, true);
                        }
                    }
                    for dx in [-1, 1] {
                        let (nx, ny) = (x + dx, y + dir);
                        if !(0..8).contains(&nx) || !(0..8).contains(&ny) {
                            continue;
                        }
                        let to = idx(nx as usize, ny as usize);
                        let target = self.board[to];
                        if target.map(|t| t.white != white).unwrap_or(false) {
                            push(&mut moves, to, ny == promo_row, false, false, false);
                        } else if self.ep == Some(to) {
                            push(&mut moves, to, false, false, true, false);
                        }
                    }
                }
                Kind::Knight | Kind::King => {
                    let offsets: &[(i32, i32)] = if piece.kind == Kind::Knight {
                        &[(1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2)]
                    } else {
                        &[(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)]
                    };
                    for &(dx, dy) in offsets {
                        let (nx, ny) = (x + dx, y + dy);
                        if !(0..8).contains(&nx) || !(0..8).contains(&ny) {
                            continue;
                        }
                        let to = idx(nx as usize, ny as usize);
                        match self.board[to] {
                            None => push(&mut moves, to, false, false, false, false),
                            Some(t) if t.white != white => {
                                push(&mut moves, to, false, false, false, false)
                            }
                            _ => {}
                        }
                    }
                    if piece.kind == Kind::King {
                        let (rights, rook_x, squares) = if white {
                            if from == idx(4, 7) {
                                (
                                    [(1u32, 7usize, [5usize, 6]), (2, 0, [3, 2])],
                                    [7usize, 0],
                                    [[5usize, 6], [3, 2]],
                                )
                            } else {
                                ([(0, 0, [0, 0]); 2], [0, 0], [[0, 0], [0, 0]])
                            }
                        } else if from == idx(4, 0) {
                            (
                                [(4u32, 7, [5, 6]), (8, 0, [3, 2])],
                                [7, 0],
                                [[5, 6], [3, 2]],
                            )
                        } else {
                            ([(0, 0, [0, 0]); 2], [0, 0], [[0, 0], [0, 0]])
                        };
                        let _ = squares;
                        for (side, &(bit, rook_x, ref pass)) in rights.iter().enumerate() {
                            if self.castling & bit == 0 {
                                continue;
                            }
                            let row = if white { 7 } else { 0 };
                            let between: Vec<usize> = if side == 0 {
                                vec![idx(5, row), idx(6, row)]
                            } else {
                                vec![idx(3, row), idx(2, row)]
                            };
                            let _ = pass;
                            if between.iter().any(|&sq| self.board[sq].is_some()) {
                                continue;
                            }
                            if self.board[idx(rook_x, row)] != Some(Piece { kind: Kind::Rook, white }) {
                                continue;
                            }
                            let through = [idx(4, row), between[0], between[1]];
                            if through.iter().any(|&sq| self.attacked(sq, !white)) {
                                continue;
                            }
                            let to = between[1];
                            push(&mut moves, to, false, true, false, false);
                        }
                    }
                }
                Kind::Bishop | Kind::Rook | Kind::Queen => {
                    let mut dirs: Vec<(i32, i32)> = Vec::new();
                    if piece.kind != Kind::Knight {
                        if piece.kind == Kind::Bishop || piece.kind == Kind::Queen {
                            dirs.extend([(1, 1), (1, -1), (-1, 1), (-1, -1)]);
                        }
                        if piece.kind == Kind::Rook || piece.kind == Kind::Queen {
                            dirs.extend([(1, 0), (-1, 0), (0, 1), (0, -1)]);
                        }
                    }
                    for (dx, dy) in dirs {
                        let (mut nx, mut ny) = (x + dx, y + dy);
                        while (0..8).contains(&nx) && (0..8).contains(&ny) {
                            let to = idx(nx as usize, ny as usize);
                            match self.board[to] {
                                None => push(&mut moves, to, false, false, false, false),
                                Some(t) => {
                                    if t.white != white {
                                        push(&mut moves, to, false, false, false, false);
                                    }
                                    break;
                                }
                            }
                            nx += dx;
                            ny += dy;
                        }
                    }
                }
            }
        }
        moves
    }

    fn apply(&self, mv: Move) -> State {
        let mut next = self.clone();
        let piece = next.board[mv.from].expect("piece ada");
        next.board[mv.from] = None;
        if mv.ep_capture {
            let cap_sq = idx(mv.to % 8, mv.from / 8);
            next.board[cap_sq] = None;
        }
        next.board[mv.to] = Some(if mv.promo_queen {
            Piece { kind: Kind::Queen, white: piece.white }
        } else {
            piece
        });
        if mv.castle {
            let row = mv.from / 8;
            let (rook_from, rook_to) = if mv.to % 8 == 6 { (row * 8 + 7, row * 8 + 5) } else { (row * 8, row * 8 + 3) };
            next.board[rook_to] = next.board[rook_from];
            next.board[rook_from] = None;
        }
        // hak castling
        let clear = |rights: &mut u32, sq: usize| match sq {
            4 => *rights &= !(0b0011),
            60 => *rights &= !(0b1100),
            0 => *rights &= !2,
            7 => *rights &= !1,
            56 => *rights &= !8,
            63 => *rights &= !4,
            _ => {}
        };
        clear(&mut next.castling, mv.from);
        clear(&mut next.castling, mv.to);
        next.ep = if mv.double_push {
            Some((mv.from + mv.to) / 2)
        } else {
            None
        };
        next.white_turn = !self.white_turn;
        next
    }

    fn legal_moves(&self) -> Vec<Move> {
        self.pseudo_moves(self.white_turn)
            .into_iter()
            .filter(|&mv| {
                let next = self.apply(mv);
                !next.in_check(self.white_turn)
            })
            .collect()
    }
}

fn glyph(p: Piece) -> &'static str {
    match (p.kind, p.white) {
        (Kind::King, true) => "♔",
        (Kind::Queen, true) => "♕",
        (Kind::Rook, true) => "♖",
        (Kind::Bishop, true) => "♗",
        (Kind::Knight, true) => "♘",
        (Kind::Pawn, true) => "♙",
        (Kind::King, false) => "♚",
        (Kind::Queen, false) => "♛",
        (Kind::Rook, false) => "♜",
        (Kind::Bishop, false) => "♝",
        (Kind::Knight, false) => "♞",
        (Kind::Pawn, false) => "♟",
    }
}

struct ChessApp {
    state: State,
    history: Vec<(State, String)>,
    selected: Option<usize>,
}

impl ChessApp {
    fn do_move(&mut self, mv: Move) {
        let notation = format!("{}→{}", sq_name(mv.from), sq_name(mv.to));
        self.history.push((self.state.clone(), notation));
        self.state = self.state.apply(mv);
        self.selected = None;
    }
}

impl eframe::App for ChessApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let legal = self.state.legal_moves();
        let in_check = self.state.in_check(self.state.white_turn);
        let status = if legal.is_empty() {
            if in_check {
                format!("SKAKMAT — {} kalah!", if self.state.white_turn { "Putih" } else { "Hitam" })
            } else {
                "STALEMATE — seri!".to_string()
            }
        } else if in_check {
            format!("Giliran {} — SKAK!", if self.state.white_turn { "Putih" } else { "Hitam" })
        } else {
            format!("Giliran {}", if self.state.white_turn { "Putih ♔" } else { "Hitam ♚" })
        };

        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Chess");
                ui.label(egui::RichText::new(&status).strong());
                if ui.button("🔄 Game baru").clicked() {
                    *self = ChessApp {
                        state: State::initial(),
                        history: Vec::new(),
                        selected: None,
                    };
                }
                if ui.button("↩ Undo").clicked() {
                    if let Some((prev, _)) = self.history.pop() {
                        self.state = prev;
                        self.selected = None;
                    }
                }
            });
            ui.label("Klik bidakmu lalu petak tujuan (promosi otomatis jadi Ratu).");
        });
        egui::SidePanel::right("moves").default_width(220.0).show(ctx, |ui| {
            ui.heading("Langkah");
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, (_, n)) in self.history.iter().enumerate() {
                    ui.label(format!("{}. {n}", i + 1));
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            for y in 0..8 {
                ui.horizontal(|ui| {
                    for x in 0..8 {
                        let i = idx(x, y);
                        let dark = (x + y) % 2 == 1;
                        let mut fill = if dark {
                            egui::Color32::from_rgb(181, 136, 99)
                        } else {
                            egui::Color32::from_rgb(240, 217, 181)
                        };
                        if self.selected == Some(i) {
                            fill = egui::Color32::from_rgb(140, 200, 120);
                        }
                        let is_target = self.selected.is_some()
                            && legal.iter().any(|m| m.from == self.selected.unwrap() && m.to == i);
                        let label = match self.state.board[i] {
                            Some(p) => glyph(p).to_string(),
                            None => {
                                if is_target {
                                    "•".to_string()
                                } else {
                                    String::new()
                                }
                            }
                        };
                        let btn = egui::Button::new(egui::RichText::new(label).size(30.0))
                            .fill(fill)
                            .min_size(egui::vec2(56.0, 52.0));
                        if ui.add(btn).clicked() {
                            if let Some(sel) = self.selected {
                                if let Some(mv) = legal
                                    .iter()
                                    .copied()
                                    .find(|m| m.from == sel && m.to == i)
                                {
                                    self.do_move(mv);
                                    continue;
                                }
                            }
                            match self.state.board[i] {
                                Some(p) if p.white == self.state.white_turn => {
                                    self.selected = Some(i)
                                }
                                _ => self.selected = None,
                            }
                        }
                    }
                });
            }
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("chess-gui — catur GUI lengkap (legal moves, castling, en passant, undo). --smoke: self-play acak.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut state = State::initial();
        let mut rng = Rng::new(11);
        let mut plies = 0usize;
        loop {
            let moves = state.legal_moves();
            if moves.is_empty() || plies >= 24 {
                break;
            }
            let mv = moves[rng.below(moves.len())];
            state = state.apply(mv);
            plies += 1;
        }
        println!(
            "smoke: {} plies dimainkan, giliran {}, skak={}, gerakan legal tersisa={}",
            plies,
            if state.white_turn { "putih" } else { "hitam" },
            state.in_check(state.white_turn),
            state.legal_moves().len()
        );
        return;
    }
    let app = ChessApp {
        state: State::initial(),
        history: Vec::new(),
        selected: None,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([860.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Chess",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_moves_20() {
        let state = State::initial();
        assert_eq!(state.legal_moves().len(), 20);
    }
}
