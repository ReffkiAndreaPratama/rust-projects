//! Text Editor GUI — editor teks modern: open/save, find & replace, statistik.
//! Terinspirasi editor kode ringan. Contoh: text-editor [file.txt]

use std::fs;
use std::path::Path;
use tools_shared::args;

struct EditorApp {
    path: String,
    text: String,
    find: String,
    replace: String,
    status: String,
}

impl EditorApp {
    fn load(&mut self) {
        match fs::read_to_string(&self.path) {
            Ok(t) => {
                self.text = t;
                self.status = format!("Dimuat: {}", self.path);
            }
            Err(e) => self.status = format!("Gagal memuat: {e}"),
        }
    }
    fn save(&mut self) {
        match fs::write(&self.path, &self.text) {
            Ok(()) => self.status = format!("Tersimpan ke {}", self.path),
            Err(e) => self.status = format!("Gagal menyimpan: {e}"),
        }
    }
    fn stats(&self) -> (usize, usize, usize) {
        let lines = if self.text.is_empty() { 0 } else { self.text.lines().count() };
        let words = self.text.split_whitespace().count();
        (lines, words, self.text.chars().count())
    }
    fn count_find(&self) -> usize {
        if self.find.is_empty() {
            return 0;
        }
        self.text.matches(&self.find).count()
    }
    fn replace_all(&mut self) {
        if self.find.is_empty() {
            return;
        }
        let n = self.count_find();
        self.text = self.text.replace(&self.find, &self.replace);
        self.status = format!("Mengganti {n} kemunculan.");
    }
}

impl eframe::App for EditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let (lines, words, chars) = self.stats();
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(340.0).hint_text("path/file.txt"));
                if ui.button("Buka").clicked() {
                    self.load();
                }
                if ui.button("Simpan").clicked() {
                    self.save();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.find).desired_width(170.0));
                ui.label("Ganti:");
                ui.add(egui::TextEdit::singleline(&mut self.replace).desired_width(170.0));
                if ui.button("Ganti semua").clicked() {
                    self.replace_all();
                }
                if !self.find.is_empty() {
                    ui.label(format!("({} kemunculan)", self.count_find()));
                }
            });
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("{lines} baris · {words} kata · {chars} karakter"));
                ui.label(&self.status);
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut self.text)
                    .font(egui::FontId::monospace(14.0))
                    .desired_width(f32::INFINITY)
                    .desired_rows(32)
                    .hint_text("Ketik di sini..."),
            );
        });
    }
}

fn main() {
    let a = args();
    let path_arg = a.iter().find(|w| !w.starts_with('-')).cloned();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("text-editor [file.txt] — editor teks GUI dengan find/replace. --smoke untuk tes.");
        return;
    }
    let (path, text) = match &path_arg {
        Some(p) => (
            p.clone(),
            fs::read_to_string(p).unwrap_or_else(|_| String::new()),
        ),
        None => ("catatan.txt".to_string(), String::new()),
    };
    if a.iter().any(|x| x == "--smoke") {
        let app = EditorApp {
            path: path.clone(),
            text: text.clone(),
            find: String::new(),
            replace: String::new(),
            status: String::new(),
        };
        let (l, w, c) = app.stats();
        println!("smoke: {path} — {l} baris, {w} kata, {c} karakter");
        return;
    }
    let _ = Path::new(&path);
    let app = EditorApp {
        path,
        text,
        find: String::new(),
        replace: String::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([920.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Text Editor",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
