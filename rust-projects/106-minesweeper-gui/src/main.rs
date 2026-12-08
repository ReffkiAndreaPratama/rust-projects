//! Minesweeper GUI — klik kiri buka, klik kanan pasang flag. Ranjau
//! ditempatkan setelah klik pertama (sel pertama selalu aman).
//! Contoh: minesweeper-gui [--smoke]

use tools_shared::{args, Rng};

struct Game {
    w: usize,
    h: usize,
    mine_total: usize,
    mines: Vec<bool>,
    revealed: Vec<bool>,
    flagged: Vec<bool>,
    placed: bool,
    over: bool,
    won: bool,
}

impl Game {
    fn new(w: usize, h: usize, mine_total: usize) -> Self {
        Game {
            w,
            h,
            mine_total,
            mines: vec![false; w * h],
            revealed: vec![false; w * h],
            flagged: vec![false; w * h],
            placed: false,
            over: false,
            won: false,
        }
    }
    fn neighbors(&self, x: usize, y: usize) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if nx >= 0 && ny >= 0 && (nx as usize) < self.w && (ny as usize) < self.h {
                    out.push((nx as usize, ny as usize));
                }
            }
        }
        out
    }
    fn place_mines(&mut self, rng: &mut Rng, safe: usize) {
        let (sx, sy) = (safe % self.w, safe / self.w);
        let mut placed = 0;
        while placed < self.mine_total {
            let i = rng.below(self.w * self.h);
            let (x, y) = (i % self.w, i / self.w);
            let near_safe = x.abs_diff(sx) <= 1 && y.abs_diff(sy) <= 1;
            if near_safe || self.mines[i] {
                continue;
            }
            self.mines[i] = true;
            placed += 1;
        }
        self.placed = true;
    }
    fn count(&self, x: usize, y: usize) -> usize {
        self.neighbors(x, y)
            .iter()
            .filter(|&&(nx, ny)| self.mines[ny * self.w + nx])
            .count()
    }
    fn reveal(&mut self, x: usize, y: usize, rng: &mut Rng) {
        if self.over || self.won {
            return;
        }
        let i = y * self.w + x;
        if self.flagged[i] || self.revealed[i] {
            return;
        }
        if !self.placed {
            self.place_mines(rng, i);
        }
        if self.mines[i] {
            self.revealed[i] = true;
            self.over = true;
            return;
        }
        let mut stack = vec![(x, y)];
        while let Some((cx, cy)) = stack.pop() {
            let ci = cy * self.w + cx;
            if self.revealed[ci] || self.flagged[ci] {
                continue;
            }
            self.revealed[ci] = true;
            if self.count(cx, cy) == 0 {
                for (nx, ny) in self.neighbors(cx, cy) {
                    if !self.revealed[ny * self.w + nx] {
                        stack.push((nx, ny));
                    }
                }
            }
        }
        let opened = self.revealed.iter().filter(|&&r| r).count();
        if opened == self.w * self.h - self.mine_total {
            self.won = true;
        }
    }
    fn toggle_flag(&mut self, x: usize, y: usize) {
        if self.over || self.won {
            return;
        }
        let i = y * self.w + x;
        if !self.revealed[i] {
            self.flagged[i] = !self.flagged[i];
        }
    }
    fn flags_used(&self) -> usize {
        self.flagged.iter().filter(|&&f| f).count()
    }
}

struct MsApp {
    game: Game,
    rng: Rng,
    difficulty: usize, // 0 easy, 1 medium, 2 hard
}

impl MsApp {
    fn reset(&mut self) {
        let (w, h, m) = match self.difficulty {
            1 => (16, 16, 40),
            2 => (30, 16, 99),
            _ => (9, 9, 10),
        };
        self.game = Game::new(w, h, m);
    }
}

impl eframe::App for MsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Minesweeper");
                if ui.button("Mudah 9x9").clicked() {
                    self.difficulty = 0;
                    self.reset();
                }
                if ui.button("Sedang 16x16").clicked() {
                    self.difficulty = 1;
                    self.reset();
                }
                if ui.button("Sulit 30x16").clicked() {
                    self.difficulty = 2;
                    self.reset();
                }
                let remaining = self.game.mine_total as i64 - self.game.flags_used() as i64;
                ui.label(format!("💣 sisa: {remaining}"));
                if ui.button("🔄 Ulang").clicked() {
                    self.reset();
                }
                if self.game.won {
                    ui.label(egui::RichText::new("🎉 Menang!").strong().color(egui::Color32::GREEN));
                } else if self.game.over {
                    ui.label(egui::RichText::new("💥 Kena ranjau!").strong().color(egui::Color32::RED));
                }
            });
            ui.label("Klik kiri buka sel · Klik kanan pasang flag 🚩");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let (w, h) = (self.game.w, self.game.h);
            for y in 0..h {
                ui.horizontal(|ui| {
                    for x in 0..w {
                        let i = y * w + x;
                        let (label, enabled) = if self.game.over && self.game.mines[i] {
                            ("💣".to_string(), false)
                        } else if self.game.flagged[i] && !self.game.revealed[i] {
                            ("🚩".to_string(), true)
                        } else if self.game.revealed[i] {
                            let c = self.game.count(x, y);
                            (if c == 0 { "·".to_string() } else { c.to_string() }, false)
                        } else {
                            ("".to_string(), true)
                        };
                        let btn = egui::Button::new(label).min_size(egui::vec2(26.0, 26.0));
                        let resp = ui.add_enabled(enabled, btn);
                        if resp.clicked_by(egui::PointerButton::Secondary) {
                            self.game.toggle_flag(x, y);
                        } else if resp.clicked() {
                            let rng = &mut self.rng;
                            self.game.reveal(x, y, rng);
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
        println!("minesweeper-gui — Minesweeper modern (klik kiri buka, kanan flag). --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut rng = Rng::new(7);
        let mut g = Game::new(9, 9, 10);
        g.reveal(4, 4, &mut rng);
        let opened = g.revealed.iter().filter(|&&r| r).count();
        println!("smoke: klik pertama membuka {opened} sel, kena_ranjau={}", g.over);
        return;
    }
    let app = MsApp {
        game: Game::new(9, 9, 10),
        rng: Rng::from_system(),
        difficulty: 0,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([760.0, 560.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Minesweeper",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
