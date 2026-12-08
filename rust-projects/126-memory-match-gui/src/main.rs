//! Memory Match GUI — balik kartu emoji, cocokkan 8 pasangan.
//! Contoh: memory-match-gui [--seed N] [--smoke]

use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, has_flag, Rng};

const SYMBOLS: [char; 8] = ['🐶', '🐱', '🐭', '🐹', '🐰', '🦊', '🐻', '🐼'];

struct MemoryApp {
    deck: Vec<char>,
    matched: Vec<bool>,
    first: Option<usize>,
    open_pair: Option<(usize, usize)>,
    mismatch_until: Option<Instant>,
    moves: usize,
    pairs: usize,
    rng: Rng,
}

impl MemoryApp {
    fn new_game(&mut self) {
        let mut deck: Vec<char> = Vec::new();
        for &s in &SYMBOLS {
            deck.push(s);
            deck.push(s);
        }
        self.rng.shuffle(&mut deck);
        self.deck = deck;
        self.matched = vec![false; 16];
        self.first = None;
        self.open_pair = None;
        self.mismatch_until = None;
        self.moves = 0;
        self.pairs = 0;
    }
}

fn perfect_moves(deck: &[char]) -> usize {
    // hitung pasangan unik (simulasi pemain sempurna)
    let mut seen: Vec<char> = Vec::new();
    for &c in deck {
        if !seen.contains(&c) {
            seen.push(c);
        }
    }
    seen.len()
}

impl eframe::App for MemoryApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(until) = self.mismatch_until {
            if Instant::now() >= until {
                self.open_pair = None;
                self.mismatch_until = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(50));
            }
        }

        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Memory Match");
                ui.label(format!("Gerakan: {} · Pasangan: {}/8", self.moves, self.pairs));
                if ui.button("🔄 Game baru").clicked() {
                    self.new_game();
                }
                if self.pairs == 8 {
                    ui.label(egui::RichText::new("🎉 Semua cocok!").strong().color(egui::Color32::GREEN));
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            for row in 0..4 {
                ui.horizontal(|ui| {
                    for col in 0..4 {
                        let i = row * 4 + col;
                        let face_up = self.matched[i]
                            || self.first == Some(i)
                            || self.open_pair.map(|(a, b)| a == i || b == i).unwrap_or(false);
                        let label = if face_up {
                            self.deck[i].to_string()
                        } else {
                            "🂠".to_string()
                        };
                        let mut btn = egui::Button::new(egui::RichText::new(label).size(28.0))
                            .min_size(egui::vec2(72.0, 72.0));
                        if self.matched[i] {
                            btn = btn.fill(egui::Color32::from_rgb(40, 90, 50));
                        }
                        let resp = ui.add_enabled(!self.matched[i] && self.mismatch_until.is_none(), btn);
                        if resp.clicked() {
                            match self.first {
                                None => self.first = Some(i),
                                Some(first) if first != i => {
                                    self.moves += 1;
                                    if self.deck[first] == self.deck[i] {
                                        self.matched[first] = true;
                                        self.matched[i] = true;
                                        self.pairs += 1;
                                        self.first = None;
                                    } else {
                                        self.open_pair = Some((first, i));
                                        self.mismatch_until = Some(Instant::now() + Duration::from_millis(700));
                                        self.first = None;
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                });
            }
            ui.label("Klik dua kartu untuk membalik. Pasangan yang cocok tetap terbuka.");
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("memory-match-gui — cocokkan pasangan kartu emoji. --seed N, --smoke untuk tes.");
        return;
    }
    let seed: u64 = flag_value(&a, "--seed")
        .and_then(|v| v.parse().ok())
        .unwrap_or(42);
    if has_flag(&a, "--smoke") {
        let mut rng = Rng::new(seed);
        let mut deck: Vec<char> = Vec::new();
        for &s in &SYMBOLS {
            deck.push(s);
            deck.push(s);
        }
        rng.shuffle(&mut deck);
        println!("smoke: deck 16 kartu, pemain sempurna butuh {} gerakan", perfect_moves(&deck));
        return;
    }
    let mut app = MemoryApp {
        deck: Vec::new(),
        matched: Vec::new(),
        first: None,
        open_pair: None,
        mismatch_until: None,
        moves: 0,
        pairs: 0,
        rng: Rng::new(seed),
    };
    app.new_game();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([560.0, 560.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Memory Match",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
