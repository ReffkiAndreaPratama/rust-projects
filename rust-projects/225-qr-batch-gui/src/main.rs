//! QR Batch GUI — buat banyak QR PNG sekaligus dari daftar teks
//! (satu item per baris) ke folder output dengan nama berurutan.
//! Contoh: qr-batch-gui [--smoke]

use qrcode::QrCode;
use std::path::{Path, PathBuf};
use tools_shared::{args, flag_value, has_flag};

fn render_qr(text: &str, size: u32) -> Option<image::ImageBuffer<image::Luma<u8>, Vec<u8>>> {
    let code = QrCode::new(text.as_bytes()).ok()?;
    Some(code.render::<image::Luma<u8>>().min_dimensions(size, size).build())
}

fn generate_batch(lines: &[String], folder: &Path, prefix: &str, size: u32) -> Result<Vec<PathBuf>, String> {
    std::fs::create_dir_all(folder).map_err(|e| format!("gagal membuat folder {}: {e}", folder.display()))?;
    let mut made: Vec<PathBuf> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(buf) = render_qr(line, size) else {
            return Err(format!("gagal render QR untuk baris {}", i + 1));
        };
        let path = folder.join(format!("{}-{:03}.png", prefix, i + 1));
        buf.save(&path).map_err(|e| format!("gagal menyimpan {}: {e}", path.display()))?;
        made.push(path);
    }
    Ok(made)
}

struct QrBatchApp {
    input: String,
    folder: String,
    prefix: String,
    size_text: String,
    first_texture: Option<egui::TextureHandle>,
    status: String,
}

impl QrBatchApp {
    fn generate(&mut self, ctx: &egui::Context) {
        let lines: Vec<String> = self
            .input
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        if lines.is_empty() {
            self.status = "Tidak ada baris teks untuk dibuat QR.".into();
            return;
        }
        let size: u32 = self.size_text.trim().parse().unwrap_or(512).clamp(64, 4096);
        match generate_batch(&lines, Path::new(self.folder.trim()), self.prefix.trim(), size) {
            Ok(paths) => {
                self.status = format!("{} QR dibuat di {}", paths.len(), self.folder.trim());
                if let Some(first) = lines.first() {
                    if let Some(buf) = render_qr(first, 320) {
                        let color = egui::ColorImage::from_gray([buf.width() as usize, buf.height() as usize], &buf.into_raw());
                        self.first_texture = Some(ctx.load_texture("qr-batch-first", color, egui::TextureOptions::default()));
                    }
                }
            }
            Err(e) => self.status = format!("Gagal membuat batch: {e}"),
        }
    }
}

impl eframe::App for QrBatchApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("📦 QR Batch Generator");
                if ui.button("Contoh").clicked() {
                    self.input = "https://example.com\nWiFi:S:rumah;T:WPA;P:sandi;;\nHalo QR batch".into();
                }
                if ui.button("🎨 Buat semua QR").clicked() {
                    self.generate(ctx);
                }
            });
            ui.horizontal(|ui| {
                ui.label("Folder output:");
                ui.add(egui::TextEdit::singleline(&mut self.folder).desired_width(280.0));
                ui.label("Awalan nama:");
                ui.add(egui::TextEdit::singleline(&mut self.prefix).desired_width(120.0));
                ui.label("Ukuran px:");
                ui.add(egui::TextEdit::singleline(&mut self.size_text).desired_width(70.0));
            });
            ui.label(&self.status);
            ui.label("Satu teks per baris; file bernama awalan-001.png, awalan-002.png, dst.");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Daftar teks (satu per baris)").strong());
                    ui.add(egui::TextEdit::multiline(&mut self.input).desired_width(520.0).desired_rows(18).font(egui::FontId::monospace(13.0)));
                });
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Pratinjau QR pertama").strong());
                    match &self.first_texture {
                        Some(tex) => {
                            let size = tex.size_vec2();
                            let scale = (320.0 / size.x).min(1.0);
                            ui.add(egui::Image::new((tex.id(), size * scale)))
                        }
                        None => ui.label("(klik Buat semua QR untuk pratinjau)"),
                    }
                });
            });
        });
    }
}

fn main() {
    let a = args();
    let folder = flag_value(&a, "--out").unwrap_or_else(|| "qr-batch".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("qr-batch-gui [--out folder] — buat banyak QR PNG dari daftar teks. --smoke tes batch di folder temp.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let tmp = std::env::temp_dir().join("batch11-qr-smoke");
        let lines = vec!["satu".to_string(), "dua".to_string(), "tiga".to_string()];
        match generate_batch(&lines, &tmp, "uji", 256) {
            Ok(paths) => {
                println!("smoke: {} QR dibuat di {}", paths.len(), tmp.display());
                for p in &paths {
                    println!("  {} ({} byte)", p.display(), std::fs::metadata(p).map(|m| m.len()).unwrap_or(0));
                }
                let _ = std::fs::remove_dir_all(&tmp);
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let app = QrBatchApp {
        input: String::new(),
        folder,
        prefix: "qr".into(),
        size_text: "512".into(),
        first_texture: None,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("QR Batch Generator", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders() {
        assert!(render_qr("halo", 128).is_some());
    }
}
