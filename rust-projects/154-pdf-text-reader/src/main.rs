//! PDF Text Reader GUI — ekstrak teks per halaman dari PDF (lopdf).
//! Catatan: ini reader teks (bukan renderer visual PDF).
//! Contoh: pdf-text-reader [dokumen.pdf] [--smoke]

use std::path::Path;
use tools_shared::{args, flag_value};

fn load_pages(path: &str) -> Result<Vec<String>, String> {
    let doc = lopdf::Document::load(path).map_err(|e| format!("gagal membaca PDF: {e}"))?;
    let mut page_nums: Vec<u32> = doc.get_pages().keys().copied().collect();
    page_nums.sort_unstable();
    let mut pages: Vec<String> = Vec::new();
    for p in page_nums {
        let text = doc.extract_text(&[p]).unwrap_or_default();
        pages.push(text.trim().to_string());
    }
    if pages.is_empty() {
        return Err("PDF tidak punya halaman".into());
    }
    Ok(pages)
}

struct PdfApp {
    path: String,
    pages: Vec<String>,
    current: usize,
    font_size: f32,
    search: String,
    status: String,
}

impl PdfApp {
    fn load(&mut self) {
        match load_pages(&self.path) {
            Ok(pages) => {
                self.status = format!("{} halaman dimuat dari {}", pages.len(), self.path);
                self.pages = pages;
                self.current = 0;
            }
            Err(e) => self.status = e,
        }
    }
    fn search_count(&self) -> usize {
        if self.search.trim().is_empty() {
            return 0;
        }
        let needle = self.search.to_ascii_lowercase();
        self.pages
            .iter()
            .map(|p| p.to_ascii_lowercase().matches(&needle).count())
            .sum()
    }
}

impl eframe::App for PdfApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(420.0).hint_text("dokumen.pdf"));
                if ui.button("Buka").clicked() {
                    self.load();
                }
                ui.label("Font:");
                ui.add(egui::Slider::new(&mut self.font_size, 11.0..=26.0));
            });
            ui.horizontal(|ui| {
                ui.label("Cari di semua halaman:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(220.0));
                if !self.search.is_empty() {
                    ui.label(format!("({} kemunculan)", self.search_count()));
                }
            });
            ui.label(&self.status);
        });
        egui::SidePanel::left("pages").default_width(170.0).show(ctx, |ui| {
            ui.heading("Halaman");
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, _) in self.pages.iter().enumerate() {
                    if ui.selectable_label(self.current == i, format!("Halaman {}", i + 1)).clicked() {
                        self.current = i;
                    }
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(text) = self.pages.get(self.current) {
                ui.horizontal(|ui| {
                    if ui.button("◀ Sebelumnya").clicked() && self.current > 0 {
                        self.current -= 1;
                    }
                    ui.label(format!("Halaman {} dari {}", self.current + 1, self.pages.len()));
                    if ui.button("Berikutnya ▶").clicked() && self.current + 1 < self.pages.len() {
                        self.current += 1;
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.label(egui::RichText::new(text).size(self.font_size));
                    if text.is_empty() {
                        ui.label("(halaman ini tidak punya teks yang bisa diekstrak — mungkin hasil scan gambar)");
                    }
                });
            } else {
                ui.label("Buka file PDF untuk membaca teksnya per halaman.");
            }
        });
    }
}

fn main() {
    let a = args();
    let path = flag_value(&a, "--file")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "dokumen.pdf".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("pdf-text-reader [dokumen.pdf] — baca teks PDF per halaman (lopdf). --smoke untuk tes ekstrak.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match load_pages(&path) {
            Ok(pages) => {
                let chars: usize = pages.iter().map(|p| p.len()).sum();
                println!("smoke: {} halaman, {chars} karakter dari {path}", pages.len());
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = PdfApp {
        path: path.clone(),
        pages: Vec::new(),
        current: 0,
        font_size: 16.0,
        search: String::new(),
        status: String::new(),
    };
    if Path::new(&path).exists() {
        app.load();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "PDF Text Reader",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
