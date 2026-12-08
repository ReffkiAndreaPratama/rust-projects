//! Password Audit GUI — audit daftar kata sandi secara OFFLINE:
//! skor kekuatan, estimasi entropi, label kelas, dan deteksi pola lemah
//! (urutan keyboard, pengulangan, kata umum). Tidak ada data yang dikirim ke mana pun.
//! Contoh: password-audit-gui [--smoke]

use tools_shared::{args, has_flag};

const COMMON: [&str; 24] = [
    "password", "123456", "123456789", "12345", "qwerty", "admin", "letmein", "welcome",
    "monkey", "dragon", "football", "iloveyou", "sunshine", "master", "shadow", "superman",
    "123123", "111111", "password123", "qwerty123", "abc123", "login", "root", "testing",
];

#[derive(Clone)]
struct Audit {
    password: String,
    score: u32,
    label: String,
    entropy: f64,
    issues: Vec<String>,
}

fn classes_of(pw: &str) -> (bool, bool, bool, bool) {
    let lower = pw.chars().any(|c| c.is_lowercase());
    let upper = pw.chars().any(|c| c.is_uppercase());
    let digit = pw.chars().any(|c| c.is_ascii_digit());
    let symbol = pw.chars().any(|c| !c.is_alphanumeric());
    (lower, upper, digit, symbol)
}

fn has_sequence(pw: &str) -> bool {
    let bytes: Vec<char> = pw.chars().collect();
    if bytes.len() < 4 {
        return false;
    }
    let mut run_up = 1usize;
    let mut run_down = 1usize;
    for w in bytes.windows(2) {
        if (w[1] as i32) - (w[0] as i32) == 1 {
            run_up += 1;
            run_down = 1;
        } else if (w[0] as i32) - (w[1] as i32) == 1 {
            run_down += 1;
            run_up = 1;
        } else {
            run_up = 1;
            run_down = 1;
        }
        if run_up >= 4 || run_down >= 4 {
            return true;
        }
    }
    false
}

fn max_repeat_run(pw: &str) -> usize {
    let mut best = 0usize;
    let mut cur = 0usize;
    let mut prev: Option<char> = None;
    for c in pw.chars() {
        if Some(c) == prev {
            cur += 1;
        } else {
            cur = 1;
            prev = Some(c);
        }
        best = best.max(cur);
    }
    best
}

fn audit_one(pw: &str) -> Audit {
    let len = pw.chars().count() as f64;
    let (lower, upper, digit, symbol) = classes_of(pw);
    let nclasses = [lower, upper, digit, symbol].iter().filter(|b| **b).count() as f64;
    let charset: f64 = (if lower { 26.0 } else { 0.0 })
        + (if upper { 26.0 } else { 0.0 })
        + (if digit { 10.0 } else { 0.0 })
        + (if symbol { 33.0 } else { 0.0 });
    let lower_pw = pw.to_ascii_lowercase();
    let mut issues: Vec<String> = Vec::new();
    let mut penalty = 1.0f64;

    if pw.chars().count() < 8 {
        issues.push("terlalu pendek (<8)".into());
    }
    if pw.chars().count() < 12 {
        issues.push("pendek (<12)".into());
    }
    if COMMON.iter().any(|c| lower_pw == *c || lower_pw.contains(c)) {
        issues.push("mengandung kata sandi umum".into());
        penalty *= 0.25;
    }
    if has_sequence(pw) {
        issues.push("ada urutan (abcd/4321…)".into());
        penalty *= 0.75;
    }
    if max_repeat_run(pw) >= 3 {
        issues.push("ada karakter berulang 3+".into());
        penalty *= 0.8;
    }
    if nclasses < 3.0 {
        issues.push("kelas karakter kurang dari 3".into());
    }
    let distinct = {
        let mut seen: Vec<char> = Vec::new();
        for c in pw.chars() {
            if !seen.contains(&c) {
                seen.push(c);
            }
        }
        seen.len() as f64
    };
    if len > 0.0 && distinct / len < 0.5 {
        issues.push("variasi karakter rendah".into());
        penalty *= 0.85;
    }

    let entropy = if charset > 0.0 && len > 0.0 {
        (charset.log2() * len * penalty).max(0.0)
    } else {
        0.0
    };
    // skor 0..100: gabungan panjang, kelas, entropi, penalti
    let mut score = 0.0f64;
    score += (len.min(20.0) / 20.0) * 35.0;
    score += nclasses / 4.0 * 25.0;
    score += (entropy.min(120.0) / 120.0) * 25.0;
    score += if distinct >= 8.0 { 15.0 } else { distinct / 8.0 * 15.0 };
    score *= penalty;
    let score_u = score.round().clamp(0.0, 100.0) as u32;
    let label = if score_u < 30 {
        "Sangat lemah"
    } else if score_u < 50 {
        "Lemah"
    } else if score_u < 70 {
        "Sedang"
    } else if score_u < 85 {
        "Kuat"
    } else {
        "Sangat kuat"
    }
    .to_string();
    Audit {
        password: pw.to_string(),
        score: score_u,
        label,
        entropy,
        issues,
    }
}

struct AuditApp {
    input: String,
    results: Vec<Audit>,
    show_passwords: bool,
    status: String,
}

impl AuditApp {
    fn run_audit(&mut self) {
        self.results = self
            .input
            .lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .map(audit_one)
            .collect();
        let weak = self.results.iter().filter(|r| r.score < 50).count();
        self.status = format!(
            "{} kata sandi diaudit · {weak} lemah (<50)",
            self.results.len()
        );
    }
}

fn score_color(score: u32) -> egui::Color32 {
    if score < 30 {
        egui::Color32::RED
    } else if score < 50 {
        egui::Color32::from_rgb(240, 140, 80)
    } else if score < 70 {
        egui::Color32::from_rgb(240, 200, 90)
    } else {
        egui::Color32::GREEN
    }
}

impl eframe::App for AuditApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("input").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🔐 Password Audit (offline)");
                ui.checkbox(&mut self.show_passwords, "Tampilkan kata sandi");
                if ui.button("Contoh").clicked() {
                    self.input = "password\nS3cur3!Passw0rd2026\nabc123\nTr0ub4dor&3-horse\n123456".into();
                }
                if ui.button("🔍 Audit").clicked() {
                    self.run_audit();
                }
            });
            ui.add(
                egui::TextEdit::multiline(&mut self.input)
                    .desired_width(ui.available_width())
                    .desired_rows(5)
                    .hint_text("Satu kata sandi per baris… (hanya diproses di perangkat ini)"),
            );
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("audit").striped(true).show(ui, |ui| {
                    for h in ["Kata sandi", "Skor", "Kekuatan", "Entropi≈", "Catatan"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for r in self.results.clone() {
                        let shown = if self.show_passwords {
                            r.password.clone()
                        } else {
                            let first = r.password.chars().next().map(|c| c.to_string()).unwrap_or_default();
                            format!("{first}••• ({} char)", r.password.chars().count())
                        };
                        ui.label(egui::RichText::new(shown).monospace());
                        ui.label(egui::RichText::new(format!("{}/100", r.score)).color(score_color(r.score)).strong());
                        ui.label(egui::RichText::new(r.label).color(score_color(r.score)));
                        ui.label(format!("{:.0} bit", r.entropy));
                        ui.label(r.issues.join("; "));
                        ui.end_row();
                    }
                });
                if self.results.is_empty() {
                    ui.label("Klik Audit setelah menempel daftar kata sandi (satu per baris).");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("password-audit-gui — audit kekuatan kata sandi offline. --smoke tes skor contoh.");
        return;
    }
    if has_flag(&a, "--smoke") {
        for pw in ["password", "abc123", "S3cur3!Passw0rd2026", "Tr0ub4dor&3-horse"] {
            let r = audit_one(pw);
            println!(
                "smoke: {:?} skor {}/100 ({}) entropi≈{:.0} bit isu={:?}",
                pw, r.score, r.label, r.entropy, r.issues
            );
        }
        return;
    }
    let app = AuditApp {
        input: String::new(),
        results: Vec::new(),
        show_passwords: false,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1020.0, 700.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Password Audit", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strong_beats_weak() {
        let weak = audit_one("password");
        let strong = audit_one("S3cur3!Passw0rd2026#xQ");
        assert!(strong.score > weak.score + 30);
        assert!(weak.issues.iter().any(|i| i.contains("umum")));
    }
}
