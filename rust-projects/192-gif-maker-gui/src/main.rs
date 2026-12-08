//! GIF Maker GUI — buat GIF animasi dari folder gambar (urut nama),
//! atur FPS dan ukuran maksimum, pratinjau frame pertama.
//! Contoh: gif-maker-gui [folder-gambar] [--smoke]

use image::codecs::gif::{GifEncoder, Repeat};
use image::{Delay, DynamicImage, Frame, ImageBuffer, Rgba};
use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use tools_shared::args;

const EXTS: [&str; 7] = ["jpg", "jpeg", "png", "gif", "bmp", "webp", "ppm"];

fn scan_images(folder: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = match std::fs::read_dir(folder) {
        Ok(rd) => rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| EXTS.contains(&e.to_ascii_lowercase().as_str()))
                    .unwrap_or(false)
            })
            .collect(),
        Err(_) => Vec::new(),
    };
    v.sort();
    v
}

fn load_frames(images: &[PathBuf], max_dim: u32) -> Result<Vec<ImageBuffer<Rgba<u8>, Vec<u8>>>, String> {
    if images.is_empty() {
        return Err("tidak ada gambar di folder".into());
    }
    let mut frames: Vec<ImageBuffer<Rgba<u8>, Vec<u8>>> = Vec::new();
    let mut first_dims: Option<(u32, u32)> = None;
    for path in images {
        let img = image::open(path).map_err(|e| format!("gagal membuka {}: {e}", path.display()))?;
        let resized = if max_dim > 0 {
            img.thumbnail(max_dim, max_dim)
        } else {
            img
        };
        let rgba = resized.to_rgba8();
        match first_dims {
            None => first_dims = Some((rgba.width(), rgba.height())),
            Some((w, h)) => {
                if rgba.width() != w || rgba.height() != h {
                    // GIF butuh ukuran seragam: thumbnail ulang ke ukuran frame pertama
                    let fixed = DynamicImage::ImageRgba8(rgba).resize(w, h, image::imageops::FilterType::Triangle);
                    frames.push(fixed.to_rgba8());
                    continue;
                }
            }
        }
        frames.push(rgba);
    }
    Ok(frames)
}

fn encode_gif(frames: &[ImageBuffer<Rgba<u8>, Vec<u8>>], fps: u32, out_path: &str) -> Result<u64, String> {
    let file = File::create(out_path).map_err(|e| format!("gagal membuat {out_path}: {e}"))?;
    let mut encoder = GifEncoder::new_with_speed(BufWriter::new(file), 30);
    encoder.set_repeat(Repeat::Infinite).map_err(|e| e.to_string())?;
    let delay_ms = (1000.0 / fps.max(1) as f64).round() as u32;
    for frame in frames {
        let f = Frame::from_parts(
            frame.clone(),
            0,
            0,
            Delay::from_saturating_duration(std::time::Duration::from_millis(delay_ms as u64)),
        );
        encoder.encode_frame(f).map_err(|e| format!("encode frame gagal: {e}"))?;
    }
    std::fs::metadata(out_path).map(|m| m.len()).map_err(|e| e.to_string())
}

struct GifMakerApp {
    folder: String,
    images: Vec<PathBuf>,
    fps: f32,
    max_dim: String,
    output: String,
    texture: Option<egui::TextureHandle>,
    status: String,
}

impl GifMakerApp {
    fn refresh(&mut self, ctx: &egui::Context) {
        self.images = scan_images(Path::new(self.folder.trim()));
        self.texture = None;
        if let Some(first) = self.images.first() {
            if let Ok(img) = image::open(first) {
                let rgb = img.thumbnail(640, 480).to_rgb8();
                let color = egui::ColorImage::from_rgb([rgb.width() as usize, rgb.height() as usize], &rgb.into_raw());
                self.texture = Some(ctx.load_texture("gifmaker-first", color, egui::TextureOptions::default()));
            }
        }
        self.status = format!("{} gambar ditemukan di {}", self.images.len(), self.folder.trim());
    }
    fn create(&mut self) {
        let max_dim: u32 = self.max_dim.trim().parse().unwrap_or(480);
        match load_frames(&self.images, max_dim) {
            Ok(frames) => {
                let fps = self.fps.round() as u32;
                match encode_gif(&frames, fps, self.output.trim()) {
                    Ok(size) => {
                        self.status = format!(
                            "GIF tersimpan: {} frame @ {fps} fps -> {} ({} byte)",
                            frames.len(),
                            self.output.trim(),
                            size
                        )
                    }
                    Err(e) => self.status = format!("Gagal membuat GIF: {e}"),
                }
            }
            Err(e) => self.status = format!("Gagal memuat frame: {e}"),
        }
    }
}

impl eframe::App for GifMakerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.folder).desired_width(420.0).hint_text("folder-gambar"));
                if ui.button("Muat folder").clicked() {
                    self.refresh(ctx);
                }
            });
            ui.horizontal(|ui| {
                ui.add(egui::Slider::new(&mut self.fps, 1.0..=30.0).text("FPS"));
                ui.label("Ukuran maks (px, 0 = asli):");
                ui.add(egui::TextEdit::singleline(&mut self.max_dim).desired_width(70.0));
                ui.add(egui::TextEdit::singleline(&mut self.output).desired_width(200.0).hint_text("animasi.gif"));
                if ui.button("🎞 Buat GIF").clicked() {
                    self.create();
                }
            });
            ui.label(&self.status);
            ui.label("Frame diurutkan sesuai nama file. GIF memakai frame pertama sebagai ukuran acuan.");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            match &self.texture {
                Some(tex) => {
                    ui.label("Frame pertama:");
                    let size = tex.size_vec2();
                    let avail = ui.available_size();
                    let scale = (avail.x / size.x).min(avail.y / size.y).min(1.0);
                    ui.add(egui::Image::new((tex.id(), size * scale)))
                }
                None => ui.label("Folder belum dimuat / tidak berisi gambar."),
            }
        });
    }
}

fn main() {
    let a = args();
    let folder = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| ".".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("gif-maker-gui [folder] — buat GIF dari urutan gambar. --smoke untuk tes buat GIF temp.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let images = scan_images(Path::new(&folder));
        match load_frames(&images, 240) {
            Ok(frames) => {
                let tmp = std::env::temp_dir().join("batch9-gifmaker-smoke.gif");
                match encode_gif(&frames, 8, &tmp.display().to_string()) {
                    Ok(size) => {
                        println!("smoke: {} frame -> GIF {} byte di {}", frames.len(), size, tmp.display());
                    }
                    Err(e) => println!("smoke: encode gagal: {e}"),
                }
                let _ = std::fs::remove_file(&tmp);
            }
            Err(e) => println!("smoke: {e} (folder: {folder})"),
        }
        return;
    }
    let mut app = GifMakerApp {
        folder: folder.clone(),
        images: Vec::new(),
        fps: 8.0,
        max_dim: "480".into(),
        output: "animasi.gif".into(),
        texture: None,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "GIF Maker",
        options,
        Box::new(move |cc| {
            app.refresh(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    );
}
