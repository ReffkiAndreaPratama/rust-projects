//! Chess vs AI — lawan mesin minimax alpha-beta (kedalaman bisa dipilih).
//! Aturan lengkap: castling, en passant, promosi ratu otomatis, undo.
//! Contoh: chess-vs-ai [--depth 3] [--smoke]

use tools_shared::{args, flag_value, Rng};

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
    castling: u32,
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
        State { board, white_turn: true, castling: 0b1111, ep: None }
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
        self.king_pos(white).map(|k| self.attacked(k, !white)).unwrap_or(false)
    }

    fn pseudo_moves(&self, white: bool) -> Vec<Move> {
        let mut moves = Vec::new();
        for from in 0..64 {
            let Some(piece) = self.board[from] else { continue };
            if piece.white != white {
                continue;
            }
            let (x, y) = ((from % 8) as i32, (from / 8) as i32);
            let mut push = |to: usize, promo_queen: bool, castle: bool, ep: bool, dbl: bool| {
                moves.push(Move { from, to, promo_queen, castle, ep_capture: ep, double_push: dbl });
            };
            match piece.kind {
                Kind::Pawn => {
                    let dir: i32 = if white { -1 } else { 1 };
                    let start_row: i32 = if white { 6 } else { 1 };
                    let promo_row: i32 = if white { 0 } else { 7 };
                    let one_y = y + dir;
                    if (0..8).contains(&one_y) && self.board[idx(x as usize, one_y as usize)].is_none() {
                        push(idx(x as usize, one_y as usize), one_y == promo_row, false, false, false);
                        let two_y = y + 2 * dir;
                        if y == start_row && self.board[idx(x as usize, two_y as usize)].is_none() {
                            push(idx(x as usize, two_y as usize), false, false, false, true);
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
                            push(to, ny == promo_row, false, false, false);
                        } else if self.ep == Some(to) {
                            push(to, false, false, true, false);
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
                            None => push(to, false, false, false, false),
                            Some(t) if t.white != white => push(to, false, false, false, false),
                            _ => {}
                        }
                    }
                    if piece.kind == Kind::King {
                        let row = if white { 7usize } else { 0usize };
                        if from == idx(4, row) {
                            let sides = [
                                (if white { 1u32 } else { 4u32 }, 7usize, [5usize, 6]),
                                (if white { 2u32 } else { 8u32 }, 0usize, [3, 2]),
                            ];
                            for (bit, rook_x, pass) in sides {
                                if self.castling & bit == 0 {
                                    continue;
                                }
                                if pass.iter().any(|&sq| self.board[idx(sq, row)].is_some()) {
                                    continue;
                                }
                                if self.board[idx(rook_x, row)] != Some(Piece { kind: Kind::Rook, white }) {
                                    continue;
                                }
                                let through = [idx(4, row), idx(pass[0], row), idx(pass[1], row)];
                                if through.iter().any(|&sq| self.attacked(sq, !white)) {
                                    continue;
                                }
                                push(idx(pass[1], row), false, true, false, false);
                            }
                        }
                    }
                }
                Kind::Bishop | Kind::Rook | Kind::Queen => {
                    let mut dirs: Vec<(i32, i32)> = Vec::new();
                    if piece.kind == Kind::Bishop || piece.kind == Kind::Queen {
                        dirs.extend([(1, 1), (1, -1), (-1, 1), (-1, -1)]);
                    }
                    if piece.kind == Kind::Rook || piece.kind == Kind::Queen {
                        dirs.extend([(1, 0), (-1, 0), (0, 1), (0, -1)]);
                    }
                    for (dx, dy) in dirs {
                        let (mut nx, mut ny) = (x + dx, y + dy);
                        while (0..8).contains(&nx) && (0..8).contains(&ny) {
                            let to = idx(nx as usize, ny as usize);
                            match self.board[to] {
                                None => push(to, false, false, false, false),
                                Some(t) => {
                                    if t.white != white {
                                        push(to, false, false, false, false);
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
            next.board[idx(mv.to % 8, mv.from / 8)] = None;
        }
        next.board[mv.to] = Some(if mv.promo_queen {
            Piece { kind: Kind::Queen, white: piece.white }
        } else {
            piece
        });
        if mv.castle {
            let row = mv.from / 8;
            let (rf, rt) = if mv.to % 8 == 6 { (row * 8 + 7, row * 8 + 5) } else { (row * 8, row * 8 + 3) };
            next.board[rt] = next.board[rf];
            next.board[rf] = None;
        }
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
        next.ep = if mv.double_push { Some((mv.from + mv.to) / 2) } else { None };
        next.white_turn = !self.white_turn;
        next
    }

    fn legal_moves(&self) -> Vec<Move> {
        self.pseudo_moves(self.white_turn)
            .into_iter()
            .filter(|&mv| !self.apply(mv).in_check(self.white_turn))
            .collect()
    }
}

fn evaluate(state: &State) -> i32 {
    // positif = putih unggul
    let mut score = 0i32;
    for (i, p) in state.board.iter().enumerate() {
        let Some(piece) = p else { continue };
        let x = (i % 8) as i32;
        let y = (i / 8) as i32;
        let center_bonus = match piece.kind {
            Kind::Pawn => (6 - (y - 3).abs()).max(0) * 2,
            Kind::Knight => (3 - (x - 3).abs()).max(0) + (3 - (y - 3).abs()).max(0),
            _ => 0,
        };
        let val = match piece.kind {
            Kind::Pawn => 100,
            Kind::Knight => 320,
            Kind::Bishop => 330,
            Kind::Rook => 500,
            Kind::Queen => 900,
            Kind::King => 20000,
        } + center_bonus;
        score += if piece.white { val } else { -val };
    }
    score
}

fn minimax(state: &State, depth: u32, mut alpha: i32, mut beta: i32, maximizing_white: bool) -> i32 {
    let moves = state.legal_moves();
    if moves.is_empty() {
        if state.in_check(state.white_turn) {
            return if state.white_turn { -1_000_000 } else { 1_000_000 };
        }
        return 0;
    }
    if depth == 0 {
        return evaluate(state);
    }
    if state.white_turn == maximizing_white {
        let mut best = i32::MIN;
        for mv in moves {
            best = best.max(minimax(&state.apply(mv), depth - 1, alpha, beta, maximizing_white));
            alpha = alpha.max(best);
            if beta <= alpha {
                break;
            }
        }
        best
    } else {
        let mut best = i32::MAX;
        for mv in moves {
            best = best.min(minimax(&state.apply(mv), depth - 1, alpha, beta, maximizing_white));
            beta = beta.min(best);
            if beta <= alpha {
                break;
            }
        }
        best
    }
}

fn best_move(state: &State, depth: u32, rng: &mut Rng) -> Option<Move> {
    let moves = state.legal_moves();
    if moves.is_empty() {
        return None;
    }
    let maximizing_white = state.white_turn;
    let mut best_score = if maximizing_white { i32::MIN } else { i32::MAX };
    let mut best_moves: Vec<Move> = Vec::new();
    for mv in moves {
        let score = minimax(&state.apply(mv), depth.saturating_sub(1), i32::MIN, i32::MAX, maximizing_white);
        let better = if maximizing_white { score > best_score } else { score < best_score };
        let equal = score == best_score;
        if better || best_moves.is_empty() {
            best_score = score;
            best_moves = vec![mv];
        } else if equal {
            best_moves.push(mv);
        }
    }
    Some(best_moves[rng.below(best_moves.len())])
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

struct ChessAiApp {
    state: State,
    history: Vec<(State, String)>,
    selected: Option<usize>,
    player_white: bool,
    depth: u32,
    rng: Rng,
    ai_due: Option<std::time::Instant>,
}

impl ChessAiApp {
    fn notation(mv: Move) -> String {
        format!("{}→{}", sq_name(mv.from), sq_name(mv.to))
    }
    fn do_move(&mut self, mv: Move) {
        let n = Self::notation(mv);
        self.history.push((self.state.clone(), n));
        self.state = self.state.apply(mv);
        self.selected = None;
        if self.state.legal_moves().is_empty() {
            self.ai_due = None;
        } else if self.state.white_turn != self.player_white {
            self.ai_due = Some(std::time::Instant::now() + std::time::Duration::from_millis(350));
        } else {
            self.ai_due = None;
        }
    }
    fn reset(&mut self, player_white: bool) {
        self.state = State::initial();
        self.history.clear();
        self.selected = None;
        self.player_white = player_white;
        self.ai_due = if player_white {
            None
        } else {
            Some(std::time::Instant::now() + std::time::Duration::from_millis(350))
        };
    }
}

impl eframe::App for ChessAiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // giliran AI
        if let Some(due) = self.ai_due {
            if std::time::Instant::now() >= due {
                self.ai_due = None;
                if self.state.white_turn != self.player_white {
                    if let Some(mv) = best_move(&self.state, self.depth, &mut self.rng) {
                        self.do_move(mv);
                    }
                }
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
        }

        let legal = self.state.legal_moves();
        let in_check = self.state.in_check(self.state.white_turn);
        let game_over = legal.is_empty();
        let status = if game_over {
            if in_check {
                if self.state.white_turn == self.player_white {
                    "Skakmat — kamu kalah!".to_string()
                } else {
                    "Skakmat — kamu MENANG! 🎉".to_string()
                }
            } else {
                "Stalemate — seri!".to_string()
            }
        } else if self.state.white_turn == self.player_white {
            format!("Giliranmu ({}){}", if self.player_white { "Putih" } else { "Hitam" }, if in_check { " — SKAK!" } else { "" })
        } else {
            "Mesin berpikir…".to_string()
        };

        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Chess vs AI");
                ui.label(egui::RichText::new(&status).strong());
                if ui.button("Main sebagai Putih").clicked() {
                    self.reset(true);
                }
                if ui.button("Main sebagai Hitam").clicked() {
                    self.reset(false);
                }
                ui.label("Kedalaman:");
                for d in [1u32, 2, 3] {
                    if ui.selectable_label(self.depth == d, d.to_string()).clicked() {
                        self.depth = d;
                    }
                }
                if ui.button("↩ Undo").clicked() {
                    // undo dua langkah (gerakanmu + balasan mesin) bila memungkinkan
                    for _ in 0..2 {
                        if let Some((prev, _)) = self.history.pop() {
                            self.state = prev;
                        }
                    }
                    self.selected = None;
                    self.ai_due = None;
                }
            });
        });
        egui::SidePanel::right("moves").default_width(210.0).show(ctx, |ui| {
            ui.heading("Langkah");
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, (_, n)) in self.history.iter().enumerate() {
                    ui.label(format!("{}. {n}", i + 1));
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let human_turn = self.state.white_turn == self.player_white && !game_over;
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
                        if ui.add_enabled(human_turn, btn).clicked() {
                            if let Some(sel) = self.selected {
                                if let Some(mv) = legal.iter().copied().find(|m| m.from == sel && m.to == i) {
                                    self.do_move(mv);
                                    continue;
                                }
                            }
                            match self.state.board[i] {
                                Some(p) if p.white == self.state.white_turn => self.selected = Some(i),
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
    let depth: u32 = flag_value(&a, "--depth")
        .and_then(|v| v.parse().ok())
        .unwrap_or(2)
        .clamp(1, 3);
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("chess-vs-ai — lawan mesin minimax alpha-beta. --depth 1..3, --smoke self-play.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut state = State::initial();
        let mut rng = Rng::new(5);
        let mut plies = 0usize;
        while plies < 16 {
            let Some(mv) = best_move(&state, 1, &mut rng) else { break };
            state = state.apply(mv);
            plies += 1;
        }
        println!(
            "smoke: AI vs AI depth1 — {} plies, sisa gerakan legal {}",
            plies,
            state.legal_moves().len()
        );
        return;
    }
    let app = ChessAiApp {
        state: State::initial(),
        history: Vec::new(),
        selected: None,
        player_white: true,
        depth,
        rng: Rng::from_system(),
        ai_due: None,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([880.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Chess vs AI",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_moves_20_and_ai_picks() {
        let state = State::initial();
        assert_eq!(state.legal_moves().len(), 20);
        let mut rng = Rng::new(1);
        let mv = best_move(&state, 1, &mut rng).expect("ada gerakan");
        assert!(state.legal_moves().iter().any(|m| m.from == mv.from && m.to == mv.to));
    }
}
