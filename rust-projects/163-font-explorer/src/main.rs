//! Font Explorer GUI — jelajahi font sistem (.ttf/.otf), pratinjau teks langsung.
//! Contoh: font-explorer [--smoke]

use std::fs;
use std::path::{Path, PathBuf};
use tools_shared::args;

fn fonts_dir() -> PathBuf {
    if cfg!(windows) {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
        PathBuf::from(windir).join("Fonts")
    } else {
        PathBuf::from("/usr/share/fonts")
    }
}

fn scan_fonts(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    fn walk(p: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = fs::read_dir(p) else { return };
        for e in rd.flatten() {
            let path = e.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path
                .extension()
                .and_then(|x| x.to_str())
                .map(|x| matches!(x.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc"))
                .unwrap_or(false)
            {
                out.push(path);
            }
        }
    }
    walk(dir, &mut out);
    out.sort();
    out
}

struct FontApp {
    fonts: Vec<PathBuf>,
    selected: Option<usize>,
    preview_text: String,
    font_size: f32,
    installed_for: Option<PathBuf>,
    status: String,
}

impl FontApp {
    fn select_font(&mut self, ctx: &egui::Context, idx: usize) {
        let Some(path) = self.fonts.get(idx).cloned() else { return };
        self.selected = Some(idx);
        match fs::read(&path) {
            Ok(bytes) => {
                let mut defs = egui::FontDefinitions::default();
                defs.font_data.insert(
                    "preview-font".to_owned(),
                    egui::FontData::from_owned(bytes),
                );
                defs.families
                    .entry(egui::FontFamily::Name("preview-font".into()))
                    .or_default()
                    .push("preview-font".to_owned());
                ctx.set_fonts(defs);
                self.installed_for = Some(path.clone());
                self.status = format!("Memuat pratinjau: {}", path.file_name().unwrap_or_default().to_string_lossy());
            }
            Err(e) => self.status = format!("Gagal memuat font: {e}"),
        }
    }
}

impl eframe::App for FontApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("fonts").default_width(300.0).show(ctx, |ui| {
            ui.heading("Font sistem");
            ui.label(format!("{} font ditemukan", self.fonts.len()));
            let mut clicked: Option<usize> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, p) in self.fonts.clone().iter().enumerate() {
                    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    if ui.selectable_label(self.selected == Some(i), name).clicked() {
                        clicked = Some(i);
                    }
                }
            });
            if let Some(i) = clicked {
                self.select_font(ctx, i);
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Pratinjau");
            ui.add(
                egui::TextEdit::singleline(&mut self.preview_text)
                    .desired_width(520.0),
            );
            ui.add(egui::Slider::new(&mut self.font_size, 10.0..=72.0).text("Ukuran"));
            ui.separator();
            match self.selected.and_then(|i| self.fonts.get(i)) {
                Some(path) => {
                    ui.label(format!("File: {:?}", path.file_name().unwrap_or_default()));
                    if self.installed_for.as_ref() == Some(path) {
                        ui.label(
                            egui::RichText::new(&self.preview_text)
                                .size(self.font_size)
                                .font(egui::FontId::new(
                                    self.font_size,
                                    egui::FontFamily::Name("preview-font".into()),
                                )),
                        );
                    } else {
                        ui.label("Klik font di kiri untuk memuat pratinjaunya.");
                    }
                }
                None => {
                    ui.label("Pilih font di daftar kiri.");
                }
            }
            ui.label(&self.status);
        });
    }
}

fn main() {
    let a = args();
    let dir = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .map(PathBuf::from)
        .unwrap_or_else(fonts_dir);
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("font-explorer [folder-font] — jelajahi & pratinjau font sistem. --smoke untuk tes pindai.");
        return;
    }
    let fonts = scan_fonts(&dir);
    if a.iter().any(|x| x == "--smoke") {
        println!("smoke: {} font di {}", fonts.len(), dir.display());
        for f in fonts.iter().take(3) {
            println!("  {:?}", f.file_name().unwrap_or_default());
        }
        return;
    }
    let app = FontApp {
        fonts,
        selected: None,
        preview_text: "Font Explorer — 0123456789 AaBbCc".into(),
        font_size: 32.0,
        installed_for: None,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([940.0, 620.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Font Explorer",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
