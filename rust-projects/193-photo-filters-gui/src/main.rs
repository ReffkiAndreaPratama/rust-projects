//! Photo Filters GUI — filter instan (sepia/hangat/dingin/invert/B&W)
//! plus slider kecerahan & kontras, ekspor PNG/JPG.
//! Contoh: photo-filters-gui [gambar.jpg] [--smoke]

use image::imageops::{brighten, contrast, grayscale, invert};
use image::{DynamicImage, RgbImage};
use std::path::Path;
use tools_shared::{args, flag_value};

const FILTERS: [&str; 6] = ["Asli", "Hitam-putih", "Sepia", "Invert", "Hangat", "Dingin"];

fn clamp255(v: f64) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

fn apply_filter(img: &DynamicImage, filter_idx: usize) -> DynamicImage {
    match filter_idx {
        1 => DynamicImage::ImageLuma8(grayscale(img)),
        2 => {
            let rgb = img.to_rgb8();
            let mut out = RgbImage::new(rgb.width(), rgb.height());
            for (x, y, p) in rgb.enumerate_pixels() {
                let (r, g, b) = (p[0] as f64, p[1] as f64, p[2] as f64);
                out.put_pixel(
                    x,
                    y,
                    image::Rgb([
                        clamp255(r * 0.393 + g * 0.769 + b * 0.189),
                        clamp255(r * 0.349 + g * 0.686 + b * 0.168),
                        clamp255(r * 0.272 + g * 0.534 + b * 0.131),
                    ]),
                );
            }
            DynamicImage::ImageRgb8(out)
        }
        3 => {
            let mut copy = img.clone();
            invert(&mut copy);
            copy
        }
        4 => tint(img, 1.18, 1.05, 0.78),
        5 => tint(img, 0.82, 1.0, 1.22),
        _ => img.clone(),
    }
}

fn tint(img: &DynamicImage, fr: f64, fg: f64, fb: f64) -> DynamicImage {
    let rgb = img.to_rgb8();
    let mut out = RgbImage::new(rgb.width(), rgb.height());
    for (x, y, p) in rgb.enumerate_pixels() {
        out.put_pixel(
            x,
            y,
            image::Rgb([
                clamp255(p[0] as f64 * fr),
                clamp255(p[1] as f64 * fg),
                clamp255(p[2] as f64 * fb),
            ]),
        );
    }
    DynamicImage::ImageRgb8(out)
}

struct PhotoApp {
    path: String,
    original: Option<DynamicImage>,
    filter_idx: usize,
    brightness: i32,
    contrast_v: f32,
    output: String,
    texture: Option<egui::TextureHandle>,
    version: u64,
    shown_version: u64,
    status: String,
}

impl PhotoApp {
    fn load(&mut self, ctx: &egui::Context) {
        match image::open(self.path.trim()) {
            Ok(img) => {
                self.status = format!("{}x{} dimuat dari {}", img.width(), img.height(), self.path.trim());
                self.original = Some(img);
                self.version += 1;
                self.rebuild(ctx);
            }
            Err(e) => self.status = format!("Gagal membuka gambar: {e}"),
        }
    }
    fn processed(&self) -> Option<DynamicImage> {
        let img = self.original.as_ref()?;
        let filtered = apply_filter(img, self.filter_idx);
        let adjusted = contrast(&brighten(&filtered, self.brightness), self.contrast_v);
        Some(DynamicImage::ImageRgba8(adjusted))
    }
    fn rebuild(&mut self, ctx: &egui::Context) {
        if self.shown_version == self.version && self.texture.is_some() {
            return;
        }
        if let Some(img) = self.processed() {
            let thumb = img.thumbnail(880, 620).to_rgb8();
            let color = egui::ColorImage::from_rgb([thumb.width() as usize, thumb.height() as usize], &thumb.into_raw());
            self.texture = Some(ctx.load_texture("photo-filter-prev", color, egui::TextureOptions::default()));
        } else {
            self.texture = None;
        }
        self.shown_version = self.version;
    }
    fn save(&mut self) {
        match self.processed() {
            Some(img) => {
                let ext = Path::new(self.output.trim())
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("png");
                let fmt = image::ImageFormat::from_extension(ext).unwrap_or(image::ImageFormat::Png);
                match img.save_with_format(self.output.trim(), fmt) {
                    Ok(()) => self.status = format!("Hasil filter tersimpan ke {}", self.output.trim()),
                    Err(e) => self.status = format!("Gagal menyimpan: {e}"),
                }
            }
            None => self.status = "Muat gambar dulu.".into(),
        }
    }
}

impl eframe::App for PhotoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(380.0).hint_text("gambar.jpg"));
                if ui.button("Buka").clicked() {
                    self.load(ctx);
                }
            });
            ui.horizontal(|ui| {
                for (i, f) in FILTERS.iter().enumerate() {
                    if ui.selectable_label(self.filter_idx == i, *f).clicked() {
                        self.filter_idx = i;
                        self.version += 1;
                    }
                }
            });
            ui.horizontal(|ui| {
                let before_b = self.brightness;
                ui.add(egui::Slider::new(&mut self.brightness, -120..=120).text("Kecerahan"));
                let before_c = self.contrast_v;
                ui.add(egui::Slider::new(&mut self.contrast_v, 40.0..=200.0).text("Kontras %"));
                if self.brightness != before_b || (self.contrast_v - before_c).abs() > 0.01 {
                    self.version += 1;
                }
                ui.add(egui::TextEdit::singleline(&mut self.output).desired_width(180.0).hint_text("hasil.png"));
                if ui.button("💾 Simpan hasil").clicked() {
                    self.save();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            self.rebuild(ctx);
            match &self.texture {
                Some(tex) => {
                    let size = tex.size_vec2();
                    let avail = ui.available_size();
                    let scale = (avail.x / size.x).min(avail.y / size.y).min(1.0);
                    ui.add(egui::Image::new((tex.id(), size * scale)))
                }
                None => ui.label("Buka gambar JPEG/PNG untuk melihat hasil filternya langsung."),
            }
        });
    }
}

fn main() {
    let a = args();
    let path = flag_value(&a, "--file")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "gambar.jpg".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("photo-filters-gui [gambar] — filter foto + kecerahan/kontras, ekspor PNG/JPG. --smoke untuk tes filter.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match image::open(&path) {
            Ok(img) => {
                let filtered = apply_filter(&img, 2);
                let tmp = std::env::temp_dir().join("batch9-photo-smoke.png");
                match filtered.save(&tmp) {
                    Ok(()) => {
                        println!(
                            "smoke: sepia {}x{} -> {} byte temp",
                            filtered.width(),
                            filtered.height(),
                            std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0)
                        );
                    }
                    Err(e) => println!("smoke: simpan hasil gagal: {e}"),
                }
                let _ = std::fs::remove_file(&tmp);
            }
            Err(e) => println!("smoke: gagal membuka {path}: {e}"),
        }
        return;
    }
    let mut app = PhotoApp {
        path: path.clone(),
        original: None,
        filter_idx: 0,
        brightness: 0,
        contrast_v: 100.0,
        output: "hasil.png".into(),
        texture: None,
        version: 0,
        shown_version: u64::MAX,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1040.0, 740.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Photo Filters",
        options,
        Box::new(move |cc| {
            if Path::new(&path).exists() {
                app.load(&cc.egui_ctx);
            }
            Ok(Box::new(app))
        }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgba};

    #[test]
    fn sepia_changes_pixels() {
        let img = DynamicImage::ImageRgba8(ImageBuffer::from_pixel(4, 4, Rgba([200u8, 150, 100, 255])));
        let out = apply_filter(&img, 2).to_rgb8();
        let p = out.get_pixel(0, 0);
        assert!(p[0] > p[2], "sepia: merah harus dominan, dapat {p:?}");
    }
}
