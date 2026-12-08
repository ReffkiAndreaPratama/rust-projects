//! Typing Race GUI — ketik kalimat secepat & setepat mungkin, skor WPM langsung.
//! Contoh: typing-race-gui [--smoke]

use std::time::{Duration, Instant};
use tools_shared::{args, Rng};

const SENTENCES: [&str; 8] = [
    "Rust adalah bahasa pemrograman yang mengutamakan keamanan dan kecepatan",
    "Program yang baik itu sederhana mudah dibaca dan mudah dirawat",
    "Belajar pemrograman butuh latihan setiap hari sedikit demi sedikit",
    "Terminal adalah antarmuka teks yang sangat kuat untuk bekerja",
    "Konsistensi kecil setiap hari mengalahkan semangat besar sesekali",
    "Dokumentasi yang baik membuat project mudah dipahami orang lain",
    "Kode yang jelas lebih berharga daripada kode yang pintar tapi rumit",
    "Gunakan waktu belajarmu untuk membangun sesuatu yang nyata",
];

fn evaluate(target: &str, typed: &str, elapsed: Duration) -> (f64, f64) {
    let t: Vec<char> = target.chars().collect();
    let y: Vec<char> = typed.chars().collect();
    let correct = t.iter().zip(y.iter()).filter(|(a, b)| a == b).count();
    let accuracy = correct as f64 / t.len().max(1) as f64 * 100.0;
    let minutes = (elapsed.as_secs_f64() / 60.0).max(1.0 / 3600.0);
    let wpm = (correct as f64 / 5.0) / minutes;
    (wpm, accuracy)
}

struct TypeApp {
    target: String,
    input: String,
    started: Option<Instant>,
    finished: bool,
    rng: Rng,
}

impl TypeApp {
    fn new_sentence(&mut self) {
        self.target = SENTENCES[self.rng.below(SENTENCES.len())].to_string();
        self.input.clear();
        self.started = None;
        self.finished = false;
    }
    fn live_stats(&self) -> Option<(f64, f64)> {
        let started = self.started?;
        Some(evaluate(&self.target, &self.input, started.elapsed()))
    }
}

impl eframe::App for TypeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Typing Race");
            ui.horizontal(|ui| {
                if ui.button("↻ Kalimat baru").clicked() {
                    self.new_sentence();
                }
                if let Some((wpm, acc)) = self.live_stats() {
                    ui.label(format!("{wpm:.0} WPM · {acc:.0}% akurat"));
                }
            });
            ui.separator();

            // teks target berwarna per karakter
            ui.horizontal_wrapped(|ui| {
                let typed: Vec<char> = self.input.chars().collect();
                for (i, tc) in self.target.chars().enumerate() {
                    let color = match typed.get(i) {
                        None => egui::Color32::GRAY,
                        Some(yc) if yc == &tc => egui::Color32::from_rgb(90, 220, 110),
                        Some(_) => egui::Color32::from_rgb(245, 90, 90),
                    };
                    let shown = if tc == ' ' { "·".to_string() } else { tc.to_string() };
                    ui.label(egui::RichText::new(shown).monospace().size(17.0).color(color));
                }
            });
            ui.separator();

            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.input)
                    .desired_width(560.0)
                    .hint_text("Ketik di sini — timer mulai saat huruf pertama diketik"),
            );
            if resp.changed() {
                if self.started.is_none() && !self.input.is_empty() {
                    self.started = Some(Instant::now());
                }
                if self.input.chars().count() >= self.target.chars().count() && !self.finished {
                    self.finished = true;
                }
            }
            if self.finished {
                if let Some((wpm, acc)) = self.live_stats() {
                    ui.label(egui::RichText::new(format!(
                        "Selesai! {wpm:.0} WPM · {acc:.1}% akurat — klik Kalimat baru untuk ronde berikutnya."
                    ))
                    .size(18.0)
                    .strong());
                }
            }
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("typing-race-gui — uji kecepatan mengetik GUI (WPM + akurasi). --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let target = SENTENCES[0];
        let (wpm, acc) = evaluate(target, target, Duration::from_secs(12));
        println!("smoke: target sempurna 12 dtk -> {wpm:.0} WPM, {acc:.0}% akurat");
        return;
    }
    let mut rng = Rng::from_system();
    let target = SENTENCES[rng.below(SENTENCES.len())].to_string();
    let app = TypeApp {
        target,
        input: String::new(),
        started: None,
        finished: false,
        rng,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([760.0, 420.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Typing Race",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
