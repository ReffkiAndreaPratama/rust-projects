//! Image Compare GUI — bandingkan dua gambar berdampingan dengan statistik:
//! perbedaan piksel (%) dan selisih rata-rata absolut per kanal.
//! Gambar B diskalakan ke dimensi A untuk perhitungan selisih.
//! Contoh: image-compare-gui [a.jpg b.jpg] [--smoke]

use image::imageops::{resize, FilterType};
use image::{DynamicImage, GenericImageView};
use std::path::Path;
use tools_shared::{args, flag_value};

#[derive(Clone)]
struct Stats {
    same_dims: bool,
    diff_pct: f64,
    mean_abs_diff: f64,
    total_pixels: usize,
}

fn compare_stats(a: &DynamicImage, b: &DynamicImage) -> Stats {
    let (aw, ah) = a.dimensions();
    let same_dims = a.dimensions() == b.dimensions();
    let a_rgb = a.to_rgb8();
    let b_resized = if b.dimensions() == (aw, ah) {
        b.to_rgb8()
    } else {
        resize(&b.to_rgb8(), aw, ah, FilterType::Triangle)
    };
    let total = (aw * ah) as usize;
    let mut diff_pixels = 0usize;
    let mut abs_sum = 0u64;
    for (pa, pb) in a_rgb.pixels().zip(b_resized.pixels()) {
        let mut differs = false;
        for ch in 0..3 {
            let d = pa[ch].abs_diff(pb[ch]);
            abs_sum += d as u64;
            if d > 0 {
                differs = true;
            }
        }
        if differs {
            diff_pixels += 1;
        }
    }
    Stats {
        same_dims,
        diff_pct: if total > 0 { diff_pixels as f64 / total as f64 * 100.0 } else { 0.0 },
        mean_abs_diff: if total > 0 { abs_sum as f64 / (total * 3) as f64 } else { 0.0 },
        total_pixels: total,
    }
}

struct CompareApp {
    path_a: String,
    path_b: String,
    tex_a: Option<egui::TextureHandle>,
    tex_b: Option<egui::TextureHandle>,
    dims_a: String,
    dims_b: String,
    stats: Option<Stats>,
    status: String,
}

impl CompareApp {
    fn load_one(&mut self, ctx: &egui::Context, which_a: bool) {
        let path = if which_a { &self.path_a } else { &self.path_b };
        match image::open(path.trim()) {
            Ok(img) => {
                let (w, h) = img.dimensions();
                let thumb = img.thumbnail(640, 480).to_rgb8();
                let color = egui::ColorImage::from_rgb([thumb.width() as usize, thumb.height() as usize], &thumb.into_raw());
                let tex = ctx.load_texture(if which_a { "cmp-a" } else { "cmp-b" }, color, egui::TextureOptions::default());
                if which_a {
                    self.tex_a = Some(tex);
                    self.dims_a = format!("{w}x{h}");
                } else {
                    self.tex_b = Some(tex);
                    self.dims_b = format!("{w}x{h}");
                }
                self.recompute();
            }
            Err(e) => self.status = format!("Gagal membuka {}: {e}", path.trim()),
        }
    }
    fn recompute(&mut self) {
        if let (Ok(a), Ok(b)) = (image::open(self.path_a.trim()), image::open(self.path_b.trim())) {
            let s = compare_stats(&a, &b);
            self.status = format!(
                "Beda piksel {:.2}% dari {} piksel · rata-rata selisih kanal {:.2} · dimensi {}",
                s.diff_pct,
                s.total_pixels,
                s.mean_abs_diff,
                if s.same_dims { "sama" } else { "beda (B diskalakan ke A)" }
            );
            self.stats = Some(s);
        }
    }
}

impl eframe::App for CompareApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🖼️ Image Compare");
                ui.add(egui::TextEdit::singleline(&mut self.path_a).desired_width(280.0).hint_text("a.jpg"));
                if ui.button("Muat A").clicked() {
                    self.load_one(ctx, true);
                }
                ui.add(egui::TextEdit::singleline(&mut self.path_b).desired_width(280.0).hint_text("b.jpg"));
                if ui.button("Muat B").clicked() {
                    self.load_one(ctx, false);
                }
            });
            ui.horizontal(|ui| {
                ui.label(format!("A: {}", self.dims_a));
                ui.label(format!("B: {}", self.dims_b));
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (label, tex) in [("A", &self.tex_a), ("B", &self.tex_b)] {
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new(label).strong());
                        match tex {
                            Some(t) => {
                                let size = t.size_vec2();
                                let scale = (ui.available_width() * 0.48 / size.x).min(1.0);
                                ui.add(egui::Image::new((t.id(), size * scale)))
                            }
                            None => ui.label("(belum dimuat)"),
                        }
                    });
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let path_a = flag_value(&a, "--a").unwrap_or_else(|| "a.jpg".into());
    let path_b = flag_value(&a, "--b").unwrap_or_else(|| "b.jpg".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("image-compare-gui [--a x] [--b y] — bandingkan dua gambar + statistik beda. --smoke tes hitung selisih.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match (image::open(&path_a), image::open(&path_b)) {
            (Ok(ia), Ok(ib)) => {
                let s = compare_stats(&ia, &ib);
                println!(
                    "smoke: beda {:.2}% piksel, mean abs diff {:.2}, {} piksel, dimensi sama={}",
                    s.diff_pct, s.mean_abs_diff, s.total_pixels, s.same_dims
                );
            }
            (Err(e), _) => println!("smoke: gagal membuka A ({path_a}): {e}"),
            (_, Err(e)) => println!("smoke: gagal membuka B ({path_b}): {e}"),
        }
        return;
    }
    let mut app = CompareApp {
        path_a: path_a.clone(),
        path_b: path_b.clone(),
        tex_a: None,
        tex_b: None,
        dims_a: String::new(),
        dims_b: String::new(),
        stats: None,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1140.0, 700.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Image Compare",
        options,
        Box::new(move |cc| {
            if Path::new(&path_a).exists() {
                app.load_one(&cc.egui_ctx, true);
            }
            if Path::new(&path_b).exists() {
                app.load_one(&cc.egui_ctx, false);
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
    fn identical_zero_diff() {
        let a = DynamicImage::ImageRgba8(ImageBuffer::from_pixel(8, 8, Rgba([10u8, 20, 30, 255])));
        let s = compare_stats(&a, &a);
        assert_eq!(s.diff_pct, 0.0);
        assert_eq!(s.mean_abs_diff, 0.0);
    }
}
