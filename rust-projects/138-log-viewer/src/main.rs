//! Log Viewer GUI — lihat file log dengan filter level, pencarian, dan follow.
//! Contoh: log-viewer [app.log] [--smoke]

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};
use tools_shared::args;

#[derive(Clone, Copy, PartialEq)]
enum LevelFilter {
    All,
    Error,
    Warn,
    Info,
    Debug,
}

impl LevelFilter {
    fn label(&self) -> &'static str {
        match self {
            LevelFilter::All => "Semua",
            LevelFilter::Error => "ERROR",
            LevelFilter::Warn => "WARN",
            LevelFilter::Info => "INFO",
            LevelFilter::Debug => "DEBUG",
        }
    }
    fn matches(&self, line: &str) -> bool {
        match self {
            LevelFilter::All => true,
            LevelFilter::Error => line.to_ascii_uppercase().contains("ERROR"),
            LevelFilter::Warn => line.to_ascii_uppercase().contains("WARN"),
            LevelFilter::Info => line.to_ascii_uppercase().contains("INFO"),
            LevelFilter::Debug => line.to_ascii_uppercase().contains("DEBUG"),
        }
    }
    fn color(&self) -> egui::Color32 {
        match self {
            LevelFilter::Error => egui::Color32::from_rgb(255, 110, 110),
            LevelFilter::Warn => egui::Color32::from_rgb(255, 200, 90),
            LevelFilter::Info => egui::Color32::from_rgb(140, 200, 255),
            LevelFilter::Debug => egui::Color32::GRAY,
            LevelFilter::All => egui::Color32::LIGHT_GRAY,
        }
    }
    fn of(line: &str) -> LevelFilter {
        let up = line.to_ascii_uppercase();
        if up.contains("ERROR") || up.contains("FATAL") {
            LevelFilter::Error
        } else if up.contains("WARN") {
            LevelFilter::Warn
        } else if up.contains("INFO") {
            LevelFilter::Info
        } else if up.contains("DEBUG") {
            LevelFilter::Debug
        } else {
            LevelFilter::All
        }
    }
}

struct LogApp {
    path: String,
    lines: Vec<String>,
    filter: LevelFilter,
    search: String,
    follow: bool,
    last_check: Instant,
    last_len: u64,
    status: String,
}

impl LogApp {
    fn load(&mut self) {
        match fs::read_to_string(&self.path) {
            Ok(text) => {
                self.lines = text.lines().map(|s| s.to_string()).collect();
                self.last_len = text.len() as u64;
                self.status = format!("{} baris dimuat.", self.lines.len());
            }
            Err(e) => self.status = format!("Gagal membaca log: {e}"),
        }
    }
    fn maybe_follow(&mut self) {
        if !self.follow || self.last_check.elapsed() < Duration::from_secs(1) {
            return;
        }
        self.last_check = Instant::now();
        let len_now = fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0);
        if len_now != self.last_len {
            self.load();
        }
    }
}

impl eframe::App for LogApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.follow {
            ctx.request_repaint_after(Duration::from_millis(500));
            self.maybe_follow();
        }
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(340.0).hint_text("app.log"));
                if ui.button("Muat").clicked() {
                    self.load();
                }
                ui.checkbox(&mut self.follow, "Ikuti (follow)");
            });
            ui.horizontal(|ui| {
                ui.label("Level:");
                for f in [
                    LevelFilter::All,
                    LevelFilter::Error,
                    LevelFilter::Warn,
                    LevelFilter::Info,
                    LevelFilter::Debug,
                ] {
                    if ui.selectable_label(self.filter == f, f.label()).clicked() {
                        self.filter = f;
                    }
                }
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(170.0));
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let needle = self.search.to_ascii_lowercase();
            let visible: Vec<&String> = self
                .lines
                .iter()
                .filter(|l| self.filter.matches(l))
                .filter(|l| needle.is_empty() || l.to_ascii_lowercase().contains(&needle))
                .collect();
            ui.label(format!("Menampilkan {} dari {} baris", visible.len(), self.lines.len()));
            egui::ScrollArea::vertical().show(ui, |ui| {
                // tampilkan maksimal 2000 baris terakhir yang cocok agar UI tetap ringan
                for line in visible.iter().rev().take(2000).rev() {
                    let lvl = LevelFilter::of(line);
                    ui.label(egui::RichText::new(line.as_str()).monospace().color(lvl.color()));
                }
                if visible.is_empty() {
                    ui.label("Tidak ada baris yang cocok dengan filter.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let path = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| "app.log".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("log-viewer [app.log] — penampil log GUI dengan filter level & follow. --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match fs::read_to_string(&path) {
            Ok(text) => {
                let lines: Vec<&str> = text.lines().collect();
                let errors = lines.iter().filter(|l| l.to_ascii_uppercase().contains("ERROR")).count();
                println!("smoke: {} baris dari {path}, {errors} ERROR", lines.len());
            }
            Err(e) => println!("smoke: gagal membaca {path}: {e}"),
        }
        return;
    }
    let mut app = LogApp {
        path,
        lines: Vec::new(),
        filter: LevelFilter::All,
        search: String::new(),
        follow: false,
        last_check: Instant::now(),
        last_len: 0,
        status: String::new(),
    };
    app.load();
    let _ = Path::new(&app.path);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Log Viewer",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
