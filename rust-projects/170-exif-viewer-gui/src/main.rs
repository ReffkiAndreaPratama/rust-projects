//! EXIF Viewer GUI — lihat semua metadata EXIF foto (kamadak-exif) + thumbnail.
//! Contoh: exif-viewer-gui [foto.jpg] [--smoke]

use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use tools_shared::{args, flag_value, format_size};

#[derive(Clone)]
struct MetaRow {
    tag: String,
    ifd: u16,
    value: String,
}

fn read_exif(path: &str) -> Result<Vec<MetaRow>, String> {
    let file = File::open(path).map_err(|e| format!("gagal membuka {path}: {e}"))?;
    let mut br = BufReader::new(file);
    let exif = exif::Reader::new()
        .read_from_container(&mut br)
        .map_err(|e| format!("tidak ada EXIF terbaca (bukan JPEG/TIFF ber-EXIF?): {e}"))?;
    let mut rows: Vec<MetaRow> = exif
        .fields()
        .map(|f| MetaRow {
            tag: format!("{}", f.tag),
            ifd: f.ifd_num.index(),
            value: format!("{}", f.display_value()),
        })
        .collect();
    rows.sort_by(|a, b| a.tag.cmp(&b.tag).then(a.ifd.cmp(&b.ifd)));
    Ok(rows)
}

fn file_summary(path: &str) -> String {
    match std::fs::metadata(path) {
        Ok(m) => format!(
            "{} · {} · dimensi {}",
            format_size(m.len()),
            if m.is_file() { "file" } else { "bukan file" },
            image::open(path)
                .map(|i| format!("{}x{}", i.width(), i.height()))
                .unwrap_or_else(|_| "?".into())
        ),
        Err(e) => format!("metadata file gagal: {e}"),
    }
}

struct ExifApp {
    path: String,
    rows: Vec<MetaRow>,
    texture: Option<egui::TextureHandle>,
    status: String,
}

impl ExifApp {
    fn load(&mut self, ctx: &egui::Context) {
        match read_exif(self.path.trim()) {
            Ok(rows) => {
                self.status = format!("{} field EXIF — {}", rows.len(), file_summary(self.path.trim()));
                self.rows = rows;
            }
            Err(e) => {
                self.rows.clear();
                self.status = e;
            }
        }
        match image::open(self.path.trim()) {
            Ok(img) => {
                let thumb = img.thumbnail(760, 560).to_rgb8();
                let color = egui::ColorImage::from_rgb([thumb.width() as usize, thumb.height() as usize], &thumb.into_raw());
                self.texture = Some(ctx.load_texture("exif-thumb", color, egui::TextureOptions::default()));
            }
            Err(_) => self.texture = None,
        }
    }
}

impl eframe::App for ExifApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(430.0).hint_text("foto.jpg"));
                if ui.button("Buka & baca EXIF").clicked() {
                    self.load(ctx);
                }
            });
            ui.label(&self.status);
        });
        egui::SidePanel::left("meta").default_width(560.0).show(ctx, |ui| {
            ui.heading("Metadata EXIF");
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("exif").striped(true).show(ui, |ui| {
                    for h in ["IFD", "Tag", "Nilai"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for r in self.rows.clone() {
                        ui.label(r.ifd.to_string());
                        ui.label(egui::RichText::new(r.tag).monospace());
                        let mut v = r.value.clone();
                        if v.chars().count() > 220 {
                            v = format!("{}…", v.chars().take(220).collect::<String>());
                        }
                        ui.label(egui::RichText::new(v).monospace());
                        ui.end_row();
                    }
                });
                if self.rows.is_empty() {
                    ui.label("Belum ada metadata terbaca.");
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            match &self.texture {
                Some(tex) => {
                    let size = tex.size_vec2();
                    let avail = ui.available_size();
                    let scale = (avail.x / size.x).min(avail.y / size.y).min(1.0);
                    ui.add(egui::Image::new((tex.id(), size * scale)))
                }
                None => ui.label("Buka foto JPEG/TIFF untuk melihat thumbnail + EXIF-nya."),
            }
        });
    }
}

fn main() {
    let a = args();
    let path = flag_value(&a, "--file")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "foto.jpg".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("exif-viewer-gui [foto.jpg] — lihat metadata EXIF + thumbnail. --smoke untuk tes baca.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match read_exif(&path) {
            Ok(rows) => {
                println!("smoke: {} field EXIF di {path}", rows.len());
                for r in rows.iter().take(5) {
                    println!("  {} = {}", r.tag, r.value.chars().take(60).collect::<String>());
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = ExifApp {
        path: path.clone(),
        rows: Vec::new(),
        texture: None,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1120.0, 700.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "EXIF Viewer",
        options,
        Box::new(move |cc| {
            if Path::new(&path).exists() {
                app.load(&cc.egui_ctx);
            }
            Ok(Box::new(app))
        }),
    );
}
