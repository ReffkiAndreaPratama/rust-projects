//! Wordle GUI — tebak kata 5 huruf dalam 6 ronde dengan papan warna.
//! Papan ketik virtual + kotak input, kata acak dari daftar bawaan.
//! Contoh: wordle-gui [--smoke] [--seed 7]

use std::collections::HashMap;
use tools_shared::{args, flag_value, Rng};

const WORDS: [&str; 48] = [
    "ABOUT", "ABOVE", "ACTOR", "ADAPT", "ADMIT", "ADOPT", "ADULT", "AFTER", "AGAIN", "AGENT",
    "AGREE", "AHEAD", "ALARM", "ALBUM", "ALERT", "ALIGN", "ALIKE", "ALIVE", "ALLOW", "ALONE",
    "ALONG", "ALOFT", "ALOUD", "ALPHA", "ALTAR", "ALTER", "AMBER", "AMEND", "AMIGO", "AMPLE",
    "ANGEL", "ANGER", "ANGLE", "ANGRY", "ANGST", "ANKLE", "ANNEX", "ANNOY", "ANVIL", "AORTA",
    "APART", "APPLE", "APPLY", "APRON", "ARENA", "ARGUE", "ARISE", "ARMOR",
];

const KEY_ROWS: [&str; 3] = ["QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM"];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mark {
    Absent,
    Present,
    Correct,
}

fn evaluate(guess: &str, target: &str) -> Vec<Mark> {
    let g: Vec<char> = guess.to_ascii_uppercase().chars().collect();
    let t: Vec<char> = target.to_ascii_uppercase().chars().collect();
    let mut marks = vec![Mark::Absent; 5];
    let mut remaining: HashMap<char, usize> = HashMap::new();
    for i in 0..5.min(g.len()).min(t.len()) {
        if g[i] == t[i] {
            marks[i] = Mark::Correct;
        } else {
            *remaining.entry(t[i]).or_insert(0) += 1;
        }
    }
    for i in 0..5.min(g.len()) {
        if marks[i] == Mark::Correct {
            continue;
        }
        if let Some(c) = remaining.get_mut(&g[i]) {
            if *c > 0 {
                *c -= 1;
                marks[i] = Mark::Present;
            }
        }
    }
    marks
}

fn mark_color(m: Mark) -> egui::Color32 {
    match m {
        Mark::Correct => egui::Color32::from_rgb(60, 160, 80),
        Mark::Present => egui::Color32::from_rgb(200, 170, 60),
        Mark::Absent => egui::Color32::from_rgb(70, 72, 80),
    }
}

struct WordleApp {
    target: String,
    guesses: Vec<String>,
    marks: Vec<Vec<Mark>>,
    current: String,
    rng: Rng,
    status: String,
    finished: bool,
}

impl WordleApp {
    fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let target = WORDS[rng.below(WORDS.len())].to_string();
        WordleApp {
            target,
            guesses: Vec::new(),
            marks: Vec::new(),
            current: String::new(),
            rng,
            status: "Ketik tebakan 5 huruf lalu Enter / tombol ENTER.".into(),
            finished: false,
        }
    }
    fn submit(&mut self) {
        if self.finished {
            return;
        }
        let guess = self.current.trim().to_ascii_uppercase();
        if guess.chars().count() != 5 || !guess.chars().all(|c| c.is_ascii_alphabetic()) {
            self.status = "Tebakan harus tepat 5 huruf A–Z.".into();
            return;
        }
        let m = evaluate(&guess, &self.target);
        let won = guess == self.target;
        self.guesses.push(guess);
        self.marks.push(m);
        self.current.clear();
        if won {
            self.finished = true;
            let n = self.guesses.len();
            self.status = format!("🎉 Benar! Kata '{0}' ditebak dalam {n} ronde. Klik Game baru.", self.target);
        } else if self.guesses.len() >= 6 {
            self.finished = true;
            self.status = format!("Habis ronde. Kata jawabannya: {}. Klik Game baru.", self.target);
        } else {
            self.status = format!("Ronde {} dari 6. Lanjut menebak!", self.guesses.len());
        }
    }
    fn key_state(&self, ch: char) -> Option<Mark> {
        let mut best: Option<Mark> = None;
        for (gi, g) in self.guesses.iter().enumerate() {
            for (i, gc) in g.chars().enumerate() {
                if gc == ch {
                    let m = self.marks[gi][i];
                    let rank = |m: Mark| match m {
                        Mark::Correct => 3,
                        Mark::Present => 2,
                        Mark::Absent => 1,
                    };
                    if best.map(|b| rank(m) > rank(b)).unwrap_or(true) {
                        best = Some(m);
                    }
                }
            }
        }
        best
    }
}

impl eframe::App for WordleApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Wordle");
                ui.label(&self.status);
                if ui.button("🎲 Game baru").clicked() {
                    let seed = self.rng.next_u64();
                    *self = WordleApp::new(seed);
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                // papan 6x5
                for row in 0..6 {
                    ui.horizontal(|ui| {
                        for col in 0..5 {
                            let mut label = " ".to_string();
                            let mut fill = egui::Color32::from_rgb(30, 32, 38);
                            let mut stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(70, 72, 80));
                            if row < self.guesses.len() {
                                let ch = self.guesses[row].chars().nth(col).unwrap_or(' ');
                                label = ch.to_string();
                                fill = mark_color(self.marks[row][col]);
                                stroke = egui::Stroke::NONE;
                            } else if row == self.guesses.len() {
                                if let Some(ch) = self.current.chars().nth(col) {
                                    label = ch.to_string();
                                }
                                stroke = egui::Stroke::new(1.5, egui::Color32::LIGHT_GRAY);
                            }
                            let btn = egui::Button::new(egui::RichText::new(label).size(22.0).strong()).fill(fill).stroke(stroke).min_size(egui::vec2(52.0, 52.0));
                            ui.add_enabled(false, btn);
                        }
                    });
                }
                ui.separator();
                let edit = ui.add(egui::TextEdit::singleline(&mut self.current).desired_width(220.0).hint_text("TEBAKAN"));
                if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.submit();
                }
                if ui.button("ENTER").clicked() {
                    self.submit();
                }
                ui.separator();
                // papan ketik virtual
                for (row_idx, row_text) in KEY_ROWS.iter().enumerate() {
                    ui.horizontal(|ui| {
                        if row_idx == 2 {
                            if ui.button("⌫").clicked() {
                                self.current.pop();
                            }
                        }
                        for ch in row_text.chars() {
                            let fill = match self.key_state(ch) {
                                Some(m) => mark_color(m),
                                None => egui::Color32::from_rgb(120, 124, 135),
                            };
                            if ui.add(egui::Button::new(ch.to_string()).fill(fill).min_size(egui::vec2(38.0, 44.0))).clicked() {
                                if self.current.chars().count() < 5 {
                                    self.current.push(ch);
                                }
                            }
                        }
                        if row_idx == 2 {
                            if ui.button("ENTER").clicked() {
                                self.submit();
                            }
                        }
                    });
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let seed: u64 = flag_value(&a, "--seed")
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(42));
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("wordle-gui — tebak kata 5 huruf (6 ronde). --smoke [--seed N] tes evaluasi huruf.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let target = WORDS[(seed % WORDS.len() as u64) as usize];
        let m = evaluate(target, target);
        let all_correct = m.iter().all(|x| *x == Mark::Correct);
        let m2 = evaluate("APPLE", "APART");
        println!(
            "smoke: target {target} evaluasi-diri semua-correct={all_correct}; APPLE vs APART = {:?}",
            m2.iter().map(|x| match x { Mark::Correct => 'C', Mark::Present => 'P', Mark::Absent => '.' }).collect::<String>()
        );
        return;
    }
    let app = WordleApp::new(if seed == 0 { 42 } else { seed });
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([520.0, 760.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Wordle", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluate_duplicates() {
        assert!(evaluate("APPLE", "APPLE").iter().all(|m| *m == Mark::Correct));
        let m = evaluate("EERIE", "EXPEL");
        assert_eq!(m[0], Mark::Correct);
        assert_eq!(m[1], Mark::Present);
        assert_eq!(m[4], Mark::Absent); // E ekstra: target hanya punya satu E tersisa
    }
}
