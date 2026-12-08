//! Image Collage GUI — gabungkan banyak gambar jadi grid kolase, simpan PNG/JPG.
//! Contoh: image-collage [folder-gambar] [--smoke]

use image::{DynamicImage, GenericImageView, ImageBuffer, Rgba};
use std::fs;
use std::path::{Path, PathBuf};
use tools_shared::args;

const EXTS: [&str; 7] = ["jpg", "jpeg", "png", "gif", "bmp", "webp", "ppm"];

fn scan_images(folder: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = match fs::read_dir(folder) {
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

fn compose(images: &[PathBuf], cols: usize, tile: u32, gap: u32, dark_bg: bool) -> Option<ImageBuffer<Rgba<u8>, Vec<u8>>> {
    if images.is_empty() || cols == 0 {
        return None;
    }
    let cols = cols.max(1);
    let rows = images.len().div_ceil(cols).max(1);
    let cell = tile + gap * 2;
    let (w, h) = (cols as u32 * cell + gap, rows as u32 * cell + gap);
    let bg = if dark_bg { Rgba([24, 24, 28, 255]) } else { Rgba([255, 255, 255, 255]) };
    let mut canvas: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::from_pixel(w, h, bg);
    for (i, path) in images.iter().enumerate() {
        let Ok(img) = image::open(path) else { continue };
        let thumb = img.thumbnail(tile, tile);
        let (tw, th) = thumb.dimensions();
        let col = (i % cols) as u32;
        let row = (i / cols) as u32;
        let x = gap + col * cell + (tile - tw) / 2;
        let y = gap + row * cell + (tile - th) / 2;
        image::imageops::overlay(&mut canvas, &thumb.to_rgba8(), x as i64, y as i64);
    }
    Some(canvas)
}

struct CollageApp {
    folder: String,
    images: Vec<PathBuf>,
    cols: f32,
    tile: f32,
    gap: f32,
    dark_bg: bool,
    output: String,
    texture: Option<egui::TextureHandle>,
    version: u64,
    shown_version: u64,
    status: String,
}

impl CollageApp {
    fn refresh(&mut self) {
        self.images = scan_images(Path::new(&self.folder));
        self.version += 1;
        self.status = format!("{} gambar di {}", self.images.len(), self.folder);
    }
    fn rebuild_texture(&mut self, ctx: &egui::Context) {
        if self.shown_version == self.version && self.texture.is_some() {
            return;
        }
        match compose(&self.images, self.cols.round() as usize, self.tile.round() as u32, self.gap.round() as u32, self.dark_bg) {
            Some(canvas) => {
                let rgb = DynamicImage::ImageRgba8(canvas).to_rgb8();
                let color = egui::ColorImage::from_rgb([rgb.width() as usize, rgb.height() as usize], &rgb.into_raw());
                self.texture = Some(ctx.load_texture("collage", color, egui::TextureOptions::default()));
            }
            None => self.texture = None,
        }
        self.shown_version = self.version;
    }
}

impl eframe::App for CollageApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.folder).desired_width(360.0));
                if ui.button("Muat folder").clicked() {
                    self.refresh();
                }
                ui.checkbox(&mut self.dark_bg, "Latar gelap");
            });
            ui.horizontal(|ui| {
                ui.add(egui::Slider::new(&mut self.cols, 1.0..=8.0).text("Kolom"));
                ui.add(egui::Slider::new(&mut self.tile, 60.0..=480.0).text("Ukuran ubin"));
                ui.add(egui::Slider::new(&mut self.gap, 0.0..=32.0).text("Jarak"));
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.output).desired_width(240.0).hint_text("kolase.png"));
                if ui.button("💾 Simpan").clicked() {
                    match compose(&self.images, self.cols.round() as usize, self.tile.round() as u32, self.gap.round() as u32, self.dark_bg) {
                        Some(canvas) => {
                            let ext = Path::new(&self.output).extension().and_then(|e| e.to_str()).unwrap_or("png");
                            let fmt = image::ImageFormat::from_extension(ext).unwrap_or(image::ImageFormat::Png);
                            match canvas.save_with_format(&self.output, fmt) {
                                Ok(()) => self.status = format!("Kolase tersimpan ke {}", self.output),
                                Err(e) => self.status = format!("Gagal menyimpan: {e}"),
                            }
                        }
                        None => self.status = "Tidak ada gambar untuk dikolase.".into(),
                    }
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            self.rebuild_texture(ctx);
            match &self.texture {
                Some(tex) => {
                    let size = tex.size_vec2();
                    let avail = ui.available_size();
                    let scale = (avail.x / size.x).min(avail.y / size.y).min(1.0);
                    ui.add(egui::Image::new((tex.id(), size * scale)))
                }
                None => ui.label("Folder ini tidak berisi gambar yang bisa dikolase."),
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
        println!("image-collage [folder] — gabung gambar jadi kolase GUI. --smoke untuk tes compose.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let images = scan_images(Path::new(&folder));
        match compose(&images, 3, 120, 8, false) {
            Some(canvas) => println!("smoke: kolase {} gambar -> {}x{}", images.len(), canvas.width(), canvas.height()),
            None => println!("smoke: tidak ada gambar di {folder}"),
        }
        return;
    }
    let mut app = CollageApp {
        folder,
        images: Vec::new(),
        cols: 3.0,
        tile: 220.0,
        gap: 8.0,
        dark_bg: false,
        output: "kolase.png".into(),
        texture: None,
        version: 0,
        shown_version: u64::MAX,
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Image Collage",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
