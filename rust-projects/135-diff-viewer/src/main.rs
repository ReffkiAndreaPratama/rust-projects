//! Diff Viewer GUI — bandingkan dua file teks dengan highlight baris +/-.
//! Contoh: diff-viewer [file1 file2] [--smoke]

use std::fs;
use tools_shared::args;

#[derive(Clone, PartialEq)]
enum Kind {
    Same,
    Del,
    Add,
}

fn compute_diff(old: &[String], new: &[String]) -> Vec<(Kind, String)> {
    let (m, n) = (old.len(), new.len());
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for i in (0..m).rev() {
        for j in (0..n).rev() {
            dp[i][j] = if old[i] == new[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    let mut out: Vec<(Kind, String)> = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    while i < m && j < n {
        if old[i] == new[j] {
            out.push((Kind::Same, old[i].clone()));
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            out.push((Kind::Del, old[i].clone()));
            i += 1;
        } else {
            out.push((Kind::Add, new[j].clone()));
            j += 1;
        }
    }
    while i < m {
        out.push((Kind::Del, old[i].clone()));
        i += 1;
    }
    while j < n {
        out.push((Kind::Add, new[j].clone()));
        j += 1;
    }
    out
}

struct DiffApp {
    path1: String,
    path2: String,
    lines: Vec<(Kind, String)>,
    status: String,
}

impl DiffApp {
    fn compare(&mut self) {
        let t1 = match fs::read_to_string(&self.path1) {
            Ok(t) => t,
            Err(e) => {
                self.status = format!("Gagal membaca file pertama: {e}");
                return;
            }
        };
        let t2 = match fs::read_to_string(&self.path2) {
            Ok(t) => t,
            Err(e) => {
                self.status = format!("Gagal membaca file kedua: {e}");
                return;
            }
        };
        let l1: Vec<String> = t1.lines().map(|s| s.to_string()).collect();
        let l2: Vec<String> = t2.lines().map(|s| s.to_string()).collect();
        if l1.len() * l2.len() > 4_000_000 {
            self.status = "File terlalu besar untuk diff LCS di memori.".into();
            return;
        }
        self.lines = compute_diff(&l1, &l2);
        let added = self.lines.iter().filter(|(k, _)| *k == Kind::Add).count();
        let removed = self.lines.iter().filter(|(k, _)| *k == Kind::Del).count();
        self.status = format!("+{added} ditambah · -{removed} dihapus · {} baris total", self.lines.len());
    }
}

impl eframe::App for DiffApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path1).desired_width(300.0).hint_text("file-lama.txt"));
                ui.label("→");
                ui.add(egui::TextEdit::singleline(&mut self.path2).desired_width(300.0).hint_text("file-baru.txt"));
                if ui.button("Bandingkan").clicked() {
                    self.compare();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (kind, line) in &self.lines {
                    let (prefix, color) = match kind {
                        Kind::Same => ("  ", egui::Color32::LIGHT_GRAY),
                        Kind::Del => ("- ", egui::Color32::from_rgb(255, 110, 110)),
                        Kind::Add => ("+ ", egui::Color32::from_rgb(110, 255, 140)),
                    };
                    ui.label(egui::RichText::new(format!("{prefix}{line}")).monospace().color(color));
                }
                if self.lines.is_empty() {
                    ui.label("Klik Bandingkan setelah mengisi dua path file.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let positional: Vec<String> = a.iter().filter(|w| !w.starts_with('-')).cloned().collect();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("diff-viewer [file1 file2] — GUI diff teks dua file. --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let (Some(f1), Some(f2)) = (positional.first(), positional.get(1)) else {
            println!("smoke: sebutkan dua file");
            return;
        };
        let (Ok(t1), Ok(t2)) = (fs::read_to_string(f1), fs::read_to_string(f2)) else {
            println!("smoke: gagal membaca file");
            return;
        };
        let l1: Vec<String> = t1.lines().map(|s| s.to_string()).collect();
        let l2: Vec<String> = t2.lines().map(|s| s.to_string()).collect();
        let diff = compute_diff(&l1, &l2);
        let added = diff.iter().filter(|(k, _)| *k == Kind::Add).count();
        let removed = diff.iter().filter(|(k, _)| *k == Kind::Del).count();
        println!("smoke: +{added}/-{removed} dari {} baris", diff.len());
        return;
    }
    let mut app = DiffApp {
        path1: positional.first().cloned().unwrap_or_else(|| "lama.txt".into()),
        path2: positional.get(1).cloned().unwrap_or_else(|| "baru.txt".into()),
        lines: Vec::new(),
        status: String::new(),
    };
    app.compare();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Diff Viewer",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
