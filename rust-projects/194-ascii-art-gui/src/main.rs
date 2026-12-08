//! ASCII Art GUI — ubah gambar menjadi seni teks ASCII (grayscale),
//! sesuaikan lebar karakter, salin ke clipboard atau simpan .txt.
//! Contoh: ascii-art-gui [gambar.jpg] [--smoke]

use image::DynamicImage;
use std::path::Path;
use tools_shared::{args, flag_value};

const RAMP: &str = " .:-=+*#%@";

fn to_ascii(img: &DynamicImage, width_chars: usize) -> String {
    let w = width_chars.max(8);
    let (src_w, src_h) = (img.width().max(1), img.height().max(1));
    let rows = ((w as f64 * (src_h as f64 / src_w as f64) / 2.0).round() as usize).max(1);
    let gray = img
        .resize(w as u32, (rows * 2) as u32, image::imageops::FilterType::Triangle)
        .to_luma8();
    let ramp: Vec<char> = RAMP.chars().collect();
    let mut lines: Vec<String> = Vec::new();
    for y in (0..gray.height()).step_by(2) {
        let mut line = String::new();
        for x in 0..gray.width() {
            let lum = gray.get_pixel(x, y)[0] as usize;
            let idx = (lum * (ramp.len() - 1)) / 255;
            // area terang -> spasi; area gelap -> karakterpadat.
            // Ramp di atas urut terang->gelap secara visual, jadi balik indeksnya:
            let ci = ramp.len() - 1 - idx;
            line.push(ramp[ci]);
        }
        lines.push(line.trim_end().to_string());
    }
    lines.join("\n")
}

struct AsciiApp {
    path: String,
    width_chars: String,
    invert: bool,
    output_text: String,
    status: String,
    texture: Option<egui::TextureHandle>,
}

impl AsciiApp {
    fn generate(&mut self, ctx: &egui::Context) {
        match image::open(self.path.trim()) {
            Ok(img) => {
                let w: usize = self.width_chars.trim().parse().unwrap_or(90).clamp(16, 220);
                let mut text = to_ascii(&img, w);
                if self.invert {
                    text = invert_ascii(&text);
                }
                let dims = format!("{} baris", text.lines().count());
                self.output_text = text;
                let thumb = img.thumbnail(760, 560).to_rgb8();
                let color = egui::ColorImage::from_rgb([thumb.width() as usize, thumb.height() as usize], &thumb.into_raw());
                self.texture = Some(ctx.load_texture("ascii-src", color, egui::TextureOptions::default()));
                self.status = format!("{} karakter lebar, {dims}. Klik Salin untuk clipboard.", w);
            }
            Err(e) => self.status = format!("Gagal membuka gambar: {e}"),
        }
    }
    fn save_txt(&mut self) {
        match std::fs::write("ascii-art.txt", &self.output_text) {
            Ok(()) => self.status = "Tersimpan ke ascii-art.txt".into(),
            Err(e) => self.status = format!("Gagal menyimpan: {e}"),
        }
    }
}

fn invert_ascii(text: &str) -> String {
    let ramp: Vec<char> = RAMP.chars().collect();
    text.chars()
        .map(|c| match ramp.iter().position(|&r| r == c) {
            Some(i) => ramp[ramp.len() - 1 - i],
            None => c,
        })
        .collect()
}

impl eframe::App for AsciiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(380.0).hint_text("gambar.jpg"));
                ui.label("Lebar karakter:");
                ui.add(egui::TextEdit::singleline(&mut self.width_chars).desired_width(60.0));
                ui.checkbox(&mut self.invert, "Balik ramp");
                if ui.button("✨ Buat ASCII").clicked() {
                    self.generate(ctx);
                }
                if ui.button("📋 Salin").clicked() {
                    ctx.copy_text(self.output_text.clone());
                    self.status = "ASCII disalin ke clipboard.".into();
                }
                if ui.button("💾 Simpan .txt").clicked() {
                    self.save_txt();
                }
            });
            ui.label(&self.status);
        });
        egui::SidePanel::left("src").default_width(380.0).show(ctx, |ui| {
            ui.heading("Gambar sumber");
            match &self.texture {
                Some(tex) => {
                    let size = tex.size_vec2();
                    let avail = ui.available_size();
                    let scale = (avail.x / size.x).min(1.0);
                    ui.add(egui::Image::new((tex.id(), size * scale)))
                }
                None => ui.label("Belum ada gambar dimuat."),
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if self.output_text.is_empty() {
                    ui.label("Klik Buat ASCII setelah membuka gambar.");
                } else {
                    ui.label(egui::RichText::new(&self.output_text).monospace().size(11.0));
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let path = flag_value(&a, "--file")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "gambar.jpg".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("ascii-art-gui [gambar] — gambar menjadi teks ASCII, salin/simpan .txt. --smoke untuk tes konversi.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match image::open(&path) {
            Ok(img) => {
                let text = to_ascii(&img, 60);
                println!("smoke: {} baris ASCII dari {path}", text.lines().count());
                for line in text.lines().take(3) {
                    println!("  |{line}|");
                }
            }
            Err(e) => println!("smoke: gagal membuka {path}: {e}"),
        }
        return;
    }
    let mut app = AsciiApp {
        path: path.clone(),
        width_chars: "90".into(),
        invert: false,
        output_text: String::new(),
        status: String::new(),
        texture: None,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1140.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "ASCII Art",
        options,
        Box::new(move |cc| {
            if Path::new(&path).exists() {
                app.generate(&cc.egui_ctx);
            }
            Ok(Box::new(app))
        }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Luma};

    #[test]
    fn dark_is_dense() {
        let img = DynamicImage::ImageLuma8(ImageBuffer::from_pixel(10, 10, Luma([0u8])));
        let text = to_ascii(&img, 20);
        assert!(text.contains('@'), "piksel hitam harus jadi @, dapat: {text:?}");
    }
}
