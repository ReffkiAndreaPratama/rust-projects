//! Palette Extractor GUI — ambil warna dominan dari gambar (kuantisasi bucket),
//! klik swatch untuk menyalin kode HEX ke clipboard.
//! Contoh: palette-extractor-gui [gambar.jpg] [--smoke]

use image::DynamicImage;
use std::collections::HashMap;
use std::path::Path;
use tools_shared::{args, flag_value};

#[derive(Clone)]
struct Swatch {
    r: u8,
    g: u8,
    b: u8,
    count: u64,
}

fn hex_of(s: &Swatch) -> String {
    format!("#{:02X}{:02X}{:02X}", s.r, s.g, s.b)
}

fn extract_palette(img: &DynamicImage, top_n: usize) -> Vec<Swatch> {
    let small = img.thumbnail(256, 256).to_rgb8();
    // bucket -> (count, sum_r, sum_g, sum_b); bucket = channel >> 4 (16 level/channel)
    let mut buckets: HashMap<(u8, u8, u8), (u64, u64, u64, u64)> = HashMap::new();
    for px in small.pixels() {
        let key = (px[0] >> 4, px[1] >> 4, px[2] >> 4);
        let e = buckets.entry(key).or_insert((0, 0, 0, 0));
        e.0 += 1;
        e.1 += px[0] as u64;
        e.2 += px[1] as u64;
        e.3 += px[2] as u64;
    }
    let total: u64 = buckets.values().map(|v| v.0).sum::<u64>().max(1);
    let mut v: Vec<Swatch> = buckets
        .into_values()
        .map(|(count, sr, sg, sb)| Swatch {
            r: (sr / count.max(1)) as u8,
            g: (sg / count.max(1)) as u8,
            b: (sb / count.max(1)) as u8,
            count,
        })
        .collect();
    let _ = total;
    v.sort_by_key(|s| std::cmp::Reverse(s.count));
    v.truncate(top_n.max(1));
    v
}

struct PaletteApp {
    path: String,
    image: Option<DynamicImage>,
    texture: Option<egui::TextureHandle>,
    palette: Vec<Swatch>,
    top_n: String,
    status: String,
}

impl PaletteApp {
    fn load(&mut self, ctx: &egui::Context) {
        match image::open(self.path.trim()) {
            Ok(img) => {
                let n: usize = self.top_n.trim().parse().unwrap_or(8).clamp(2, 24);
                self.palette = extract_palette(&img, n);
                let thumb = img.thumbnail(700, 520).to_rgb8();
                let color = egui::ColorImage::from_rgb([thumb.width() as usize, thumb.height() as usize], &thumb.into_raw());
                self.texture = Some(ctx.load_texture("palette-img", color, egui::TextureOptions::default()));
                let total: u64 = self.palette.iter().map(|s| s.count).sum();
                self.status = format!(
                    "{} swatch dari {} (total piksel terkuantisasi ~{total})",
                    self.palette.len(),
                    self.path.trim()
                );
                self.image = Some(img);
            }
            Err(e) => self.status = format!("Gagal membuka gambar: {e}"),
        }
    }
}

impl eframe::App for PaletteApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(430.0).hint_text("gambar.jpg"));
                ui.label("Jumlah warna:");
                ui.add(egui::TextEdit::singleline(&mut self.top_n).desired_width(50.0));
                if ui.button("🎨 Ekstrak palet").clicked() {
                    self.load(ctx);
                }
            });
            ui.label(&self.status);
            ui.label("Klik swatch untuk menyalin HEX-nya.");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if !self.palette.is_empty() {
                    let total: u64 = self.palette.iter().map(|s| s.count).sum::<u64>().max(1);
                    ui.horizontal_wrapped(|ui| {
                        let snapshot = self.palette.clone();
                        for sw in snapshot {
                            let pct = sw.count as f64 / total as f64 * 100.0;
                            let btn = egui::Button::new(format!("{}\n{pct:.1}%", hex_of(&sw)))
                                .fill(egui::Color32::from_rgb(sw.r, sw.g, sw.b))
                                .min_size(egui::vec2(92.0, 64.0));
                            // teks putih/hitam menyesuaikan luminansi
                            let lum = (0.299 * sw.r as f32 + 0.587 * sw.g as f32 + 0.114 * sw.b as f32) / 255.0;
                            let _ = lum;
                            if ui.add(btn).clicked() {
                                ctx.copy_text(hex_of(&sw));
                                self.status = format!("{} disalin ke clipboard.", hex_of(&sw));
                            }
                        }
                    });
                    ui.separator();
                }
                match &self.texture {
                    Some(tex) => {
                        let size = tex.size_vec2();
                        let avail = ui.available_size();
                        let scale = (avail.x / size.x).min(avail.y / size.y).min(1.0);
                        ui.add(egui::Image::new((tex.id(), size * scale)));
                    }
                    None => {
                        if self.image.is_none() {
                            ui.label("Buka gambar untuk melihat palet warna dominannya.");
                        }
                    }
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
        println!("palette-extractor-gui [gambar] — warna dominan + salin HEX. --smoke untuk tes ekstrak.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match image::open(&path) {
            Ok(img) => {
                let pal = extract_palette(&img, 8);
                println!("smoke: {} swatch dari {path}", pal.len());
                for s in pal.iter().take(5) {
                    println!("  {} (count {})", hex_of(s), s.count);
                }
            }
            Err(e) => println!("smoke: gagal membuka {path}: {e}"),
        }
        return;
    }
    let mut app = PaletteApp {
        path: path.clone(),
        image: None,
        texture: None,
        palette: Vec::new(),
        top_n: "8".into(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 700.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Palette Extractor",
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
    fn dominant_red() {
        let mut img = ImageBuffer::from_pixel(20, 20, Rgba([200u8, 30, 30, 255]));
        img.put_pixel(0, 0, Rgba([10, 10, 220, 255]));
        let pal = extract_palette(&DynamicImage::ImageRgba8(img), 4);
        assert!(!pal.is_empty());
        assert!(pal[0].r > 150 && pal[0].g < 100);
    }
}
