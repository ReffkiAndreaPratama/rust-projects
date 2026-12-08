//! Disk Usage GUI — pisahkan ukuran isi folder per entri dengan bar chart.
//! Terinspirasi Baobab / WizTree (versi ringan). Contoh: disk-usage-gui [folder]

use std::fs;
use std::path::{Path, PathBuf};
use tools_shared::{args, format_size, walk_files};

#[derive(Clone)]
struct EntryInfo {
    path: PathBuf,
    name: String,
    is_dir: bool,
    size: u64,
}

fn dir_size(p: &Path) -> u64 {
    if p.is_file() {
        return fs::metadata(p).map(|m| m.len()).unwrap_or(0);
    }
    walk_files(p)
        .iter()
        .map(|f| fs::metadata(f).map(|m| m.len()).unwrap_or(0))
        .sum()
}

struct DiskApp {
    current: PathBuf,
    entries: Vec<EntryInfo>,
    total: u64,
    status: String,
}

impl DiskApp {
    fn new(current: PathBuf) -> Self {
        let mut app = DiskApp {
            current,
            entries: Vec::new(),
            total: 0,
            status: String::new(),
        };
        app.refresh();
        app
    }
    fn refresh(&mut self) {
        let mut v: Vec<EntryInfo> = Vec::new();
        let mut total = 0u64;
        if let Ok(rd) = fs::read_dir(&self.current) {
            for e in rd.flatten() {
                let path = e.path();
                let is_dir = e.file_type().map(|f| f.is_dir()).unwrap_or(false);
                let size = dir_size(&path);
                total += size;
                v.push(EntryInfo {
                    name: e.file_name().to_string_lossy().into_owned(),
                    path,
                    is_dir,
                    size,
                });
            }
        }
        v.sort_by_key(|e| std::cmp::Reverse(e.size));
        self.entries = v;
        self.total = total;
        self.status = format!("{} entri · total {}", self.entries.len(), format_size(total));
    }
}

impl eframe::App for DiskApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Disk Usage");
                if ui.button("⬆ Naik").clicked() {
                    if let Some(parent) = self.current.parent().map(|p| p.to_path_buf()) {
                        self.current = parent;
                        self.refresh();
                    }
                }
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
                ui.label(format!("📍 {}", self.current.display()));
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let max = self.entries.first().map(|e| e.size).unwrap_or(1).max(1) as f32;
            let total = self.total.max(1) as f64;
            let mut navigate: Option<PathBuf> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                for e in self.entries.clone() {
                    ui.horizontal(|ui| {
                        let icon = if e.is_dir { "📁" } else { "📄" };
                        let pct = e.size as f64 / total * 100.0;
                        let label = format!("{icon} {}  ({pct:.1}%)", e.name);
                        if ui.button(label).clicked() && e.is_dir {
                            navigate = Some(e.path.clone());
                        }
                        ui.add(
                            egui::ProgressBar::new(e.size as f32 / max)
                                .desired_width(300.0),
                        );
                        ui.label(format_size(e.size));
                    });
                }
                if self.entries.is_empty() {
                    ui.label("Folder kosong.");
                }
            });
            if let Some(p) = navigate {
                self.current = p;
                self.refresh();
            }
        });
    }
}

fn main() {
    let a = args();
    let folder = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into());
            let docs = PathBuf::from(&home).join("Documents");
            if docs.is_dir() { docs } else { PathBuf::from(".") }
        });
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("disk-usage-gui [folder] — pemakaian disk per entri (inspirasi Baobab). --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let app = DiskApp::new(folder.clone());
        println!(
            "smoke: {} entri di {}, total {}",
            app.entries.len(),
            folder.display(),
            format_size(app.total)
        );
        if let Some(top) = app.entries.first() {
            println!("  terbesar: {} ({})", top.name, format_size(top.size));
        }
        return;
    }
    let app = DiskApp::new(folder);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([920.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Disk Usage",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
