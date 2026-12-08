//! File Explorer GUI — jelajah folder dengan daftar interaktif, filter,
//! sortir, dan info ukuran/tanggal. Terinspirasi Files/Nautilus.
//! Contoh: file-explorer [folder]   (klik folder untuk masuk, klik file untuk pilih)

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use tools_shared::{args, format_size, ymd_from_days};

#[derive(Clone)]
struct EntryInfo {
    path: PathBuf,
    name: String,
    is_dir: bool,
    size: u64,
    modified: Option<i64>, // unix secs
}

fn fmt_time(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let (y, m, d) = ymd_from_days(days);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", tod / 3600, (tod % 3600) / 60)
}

fn icon_for(path: &Path, is_dir: bool) -> &'static str {
    if is_dir {
        return "📁";
    }
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" => "🖼️",
        "mp3" | "wav" | "flac" => "🎵",
        "mp4" | "mkv" | "avi" => "🎬",
        "zip" | "rar" | "7z" => "🗜️",
        "pdf" => "📕",
        "txt" | "md" => "📄",
        "rs" | "py" | "js" | "ts" | "c" | "cpp" | "java" => "💻",
        _ => "📄",
    }
}

struct ExplorerApp {
    current: PathBuf,
    entries: Vec<EntryInfo>,
    filter: String,
    selected: Option<PathBuf>,
    sort_by_name: bool,
    status: String,
}

impl ExplorerApp {
    fn new(current: PathBuf) -> Self {
        let mut app = ExplorerApp {
            current,
            entries: Vec::new(),
            filter: String::new(),
            selected: None,
            sort_by_name: true,
            status: String::new(),
        };
        app.refresh();
        app
    }
    fn refresh(&mut self) {
        let mut v: Vec<EntryInfo> = Vec::new();
        if let Ok(rd) = fs::read_dir(&self.current) {
            for e in rd.flatten() {
                let path = e.path();
                let is_dir = e.file_type().map(|f| f.is_dir()).unwrap_or(false);
                let meta = e.metadata().ok();
                let size = if is_dir { 0 } else { meta.as_ref().map(|m| m.len()).unwrap_or(0) };
                let modified = meta
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64);
                v.push(EntryInfo {
                    name: e.file_name().to_string_lossy().into_owned(),
                    path,
                    is_dir,
                    size,
                    modified,
                });
            }
        }
        if self.sort_by_name {
            v.sort_by(|a, b| {
                b.is_dir
                    .cmp(&a.is_dir)
                    .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
            });
        } else {
            v.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| b.size.cmp(&a.size)));
        }
        self.entries = v;
    }
    fn filtered(&self) -> Vec<EntryInfo> {
        if self.filter.trim().is_empty() {
            return self.entries.clone();
        }
        let f = self.filter.to_ascii_lowercase();
        self.entries
            .iter()
            .filter(|e| e.name.to_ascii_lowercase().contains(&f))
            .cloned()
            .collect()
    }
}

impl eframe::App for ExplorerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("⬆ Naik").clicked() {
                    if let Some(parent) = self.current.parent().map(|p| p.to_path_buf()) {
                        self.current = parent;
                        self.selected = None;
                        self.refresh();
                    }
                }
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
                ui.label("Filter:");
                ui.add(egui::TextEdit::singleline(&mut self.filter).desired_width(180.0));
                let label = if self.sort_by_name { "Urutan: Nama" } else { "Urutan: Ukuran" };
                if ui.button(label).clicked() {
                    self.sort_by_name = !self.sort_by_name;
                    self.refresh();
                }
            });
            ui.label(format!("📍 {}", self.current.display()));
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            let text = match &self.selected {
                Some(p) => format!("Terpilih: {}", p.display()),
                None => self.status.clone(),
            };
            ui.label(text);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let entries = self.filtered();
            let mut navigate: Option<PathBuf> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("entries")
                    .striped(true)
                    .num_columns(3)
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("Nama").strong());
                        ui.label(egui::RichText::new("Ukuran").strong());
                        ui.label(egui::RichText::new("Diubah").strong());
                        ui.end_row();
                        for e in &entries {
                            let selected = self.selected.as_ref() == Some(&e.path);
                            let btn = ui.button(format!(
                                "{} {}",
                                icon_for(&e.path, e.is_dir),
                                e.name
                            ));
                            if btn.clicked() {
                                if e.is_dir {
                                    navigate = Some(e.path.clone());
                                } else {
                                    self.selected = Some(e.path.clone());
                                }
                            }
                            let _ = selected;
                            ui.label(if e.is_dir {
                                "—".to_string()
                            } else {
                                format_size(e.size)
                            });
                            ui.label(e.modified.map(fmt_time).unwrap_or_else(|| "-".into()));
                            ui.end_row();
                        }
                    });
                if entries.is_empty() {
                    ui.label("Folder kosong / tidak ada yang cocok dengan filter.");
                }
            });
            if let Some(p) = navigate {
                self.current = p;
                self.selected = None;
                self.refresh();
            }
            if let Some(sel) = self.selected.clone() {
                ui.horizontal(|ui| {
                    ui.label(format!("File: {:?}", sel.file_name().unwrap_or_default()));
                    if ui.button("Tampilkan di Explorer").clicked() {
                        #[cfg(windows)]
                        {
                            let _ = std::process::Command::new("explorer")
                                .arg(format!("/select,{}", sel.display()))
                                .spawn();
                        }
                        #[cfg(not(windows))]
                        {
                            self.status = "Buka di Explorer hanya di Windows.".into();
                        }
                    }
                });
            }
        });
    }
}

fn main() {
    let a = args();
    let current = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into());
            let docs = PathBuf::from(&home).join("Documents");
            if docs.is_dir() { docs } else { PathBuf::from(".") }
        });
    if a.iter().any(|x| x == "--smoke") {
        let app = ExplorerApp::new(current.clone());
        println!("smoke: {} entri di {}", app.entries.len(), current.display());
        return;
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([880.0, 600.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "File Explorer",
        options,
        Box::new(move |_cc| Ok(Box::new(ExplorerApp::new(current.clone())))),
    );
}
