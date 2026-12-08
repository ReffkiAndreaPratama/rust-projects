//! Markdown Editor GUI — editor kiri, pratinjau kanan (render subset Markdown).
//! Terinspirasi Typora/Obsidian (tulis kiri, baca kanan).
//! Contoh: markdown-editor [file.md]

use std::fs;
use std::path::PathBuf;
use tools_shared::args;

fn add_inline(ui: &mut egui::Ui, text: &str) {
    // segmen **bold**, *italic*, `code`, [label](url) -> RichText bertumpuk
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    let mut plain = String::new();
    let flush = |ui: &mut egui::Ui, plain: &mut String| {
        if !plain.is_empty() {
            ui.label(plain.clone());
            plain.clear();
        }
    };
    while i < chars.len() {
        if chars[i] == '*' && i + 1 < chars.len() && chars[i + 1] == '*' {
            let start = i + 2;
            let mut j = start;
            while j + 1 < chars.len() && !(chars[j] == '*' && chars[j + 1] == '*') {
                j += 1;
            }
            if j + 1 < chars.len() {
                flush(ui, &mut plain);
                let inner: String = chars[start..j].iter().collect();
                ui.label(egui::RichText::new(inner).strong());
                i = j + 2;
                continue;
            }
        }
        if chars[i] == '`' {
            let start = i + 1;
            let mut j = start;
            while j < chars.len() && chars[j] != '`' {
                j += 1;
            }
            if j < chars.len() {
                flush(ui, &mut plain);
                let inner: String = chars[start..j].iter().collect();
                ui.label(egui::RichText::new(inner).monospace().color(egui::Color32::from_rgb(120, 220, 255)));
                i = j + 1;
                continue;
            }
        }
        if chars[i] == '[' {
            if let Some(close_b) = (i + 1..chars.len()).find(|&k| chars[k] == ']') {
                if close_b + 1 < chars.len() && chars[close_b + 1] == '(' {
                    if let Some(close_p) = (close_b + 2..chars.len()).find(|&k| chars[k] == ')') {
                        flush(ui, &mut plain);
                        let label: String = chars[i + 1..close_b].iter().collect();
                        let url: String = chars[close_b + 2..close_p].iter().collect();
                        ui.label(egui::RichText::new(format!("{label} ({url})")).underline().color(egui::Color32::LIGHT_BLUE));
                        i = close_p + 1;
                        continue;
                    }
                }
            }
        }
        plain.push(chars[i]);
        i += 1;
    }
    flush(ui, &mut plain);
}

fn render_preview(ui: &mut egui::Ui, text: &str) {
    let mut in_code = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            ui.label(egui::RichText::new(line).monospace().color(egui::Color32::GRAY));
            continue;
        }
        let trimmed = line.trim_start();
        let hashes = trimmed.chars().take_while(|&c| c == '#').count();
        if hashes >= 1 && hashes <= 6 && trimmed[hashes..].starts_with(' ') {
            let size = match hashes {
                1 => 26.0,
                2 => 22.0,
                _ => 18.0,
            };
            ui.label(egui::RichText::new(trimmed[hashes..].trim()).size(size).strong());
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            ui.horizontal(|ui| {
                ui.label("•");
                add_inline(ui, rest);
            });
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("> ") {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("│").color(egui::Color32::GRAY));
                add_inline(ui, rest);
            });
            continue;
        }
        if trimmed.is_empty() {
            ui.label("");
            continue;
        }
        ui.horizontal_wrapped(|ui| add_inline(ui, line));
    }
}

struct EditorApp {
    path: String,
    text: String,
    status: String,
}

impl EditorApp {
    fn load_file(&mut self) {
        match fs::read_to_string(&self.path) {
            Ok(t) => {
                self.text = t;
                self.status = format!("Dimuat: {}", self.path);
            }
            Err(e) => self.status = format!("Gagal memuat: {e}"),
        }
    }
    fn save_file(&mut self) {
        match fs::write(&self.path, &self.text) {
            Ok(()) => self.status = format!("Tersimpan ke {}", self.path),
            Err(e) => self.status = format!("Gagal menyimpan: {e}"),
        }
    }
}

impl eframe::App for EditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(320.0).hint_text("path/file.md"));
                if ui.button("Buka").clicked() {
                    self.load_file();
                }
                if ui.button("Simpan").clicked() {
                    self.save_file();
                }
                ui.label(&self.status);
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.columns(2, |cols| {
                cols[0].heading("Editor");
                cols[0].add(
                    egui::TextEdit::multiline(&mut self.text)
                        .font(egui::FontId::monospace(14.0))
                        .desired_width(f32::INFINITY)
                        .desired_rows(28),
                );
                cols[1].heading("Pratinjau");
                egui::ScrollArea::vertical().show(&mut cols[1], |ui| {
                    render_preview(ui, &self.text.clone());
                });
            });
        });
    }
}

fn main() {
    let a = args();
    let path_arg = a.iter().find(|w| !w.starts_with('-')).cloned();
    let initial_text = match &path_arg {
        Some(p) => fs::read_to_string(p).unwrap_or_else(|_| "# Catatan baru\n\nTulis markdown di kiri.".into()),
        None => "# Selamat datang\n\nKetik **markdown** di panel kiri,\npratinjau langsung tampil di kanan.\n\n- item satu\n- item `kode` kedua\n\n> kutipan contoh\n\n[rust-lang.org](https://rust-lang.org)".to_string(),
    };
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("markdown-editor [file.md] — editor + pratinjau Markdown (inspirasi Typora). --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        println!(
            "smoke: {} baris dimuat dari {}",
            initial_text.lines().count(),
            path_arg.as_deref().unwrap_or("<contoh bawaan>")
        );
        return;
    }
    let app = EditorApp {
        path: path_arg.unwrap_or_else(|| "catatan.md".into()),
        text: initial_text,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Markdown Editor",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
    let _ = PathBuf::new();
}
