//! Photo Editor GUI — edit foto dasar: kecerahan, kontras, grayscale,
//! invert, blur, rotasi/flip, simpan PNG/JPG. Terinspirasi Photopea/Paint lite.
//! Contoh: photo-editor [gambar.jpg]

use image::{DynamicImage, ImageBuffer, Rgba};
use std::path::Path;
use tools_shared::args;

#[derive(Clone, Copy, PartialEq)]
struct Params {
    brightness: i32,
    contrast: i32,
    grayscale: bool,
    invert: bool,
    blur: bool,
}

fn apply_params(src: &DynamicImage, p: Params) -> DynamicImage {
    let mut buf = src.to_rgba8();
    let factor = (259.0 * (p.contrast as f32 + 255.0)) / (255.0 * (259.0 - p.contrast as f32));
    for px in buf.pixels_mut() {
        let adjust = |v: u8| -> u8 {
            let mut x = v as f32 + p.brightness as f32;
            x = factor * (x - 128.0) + 128.0;
            x.clamp(0.0, 255.0) as u8
        };
        let (mut r, mut g, mut b) = (adjust(px[0]), adjust(px[1]), adjust(px[2]));
        if p.grayscale {
            let lum = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) as u8;
            r = lum;
            g = lum;
            b = lum;
        }
        if p.invert {
            r = 255 - r;
            g = 255 - g;
            b = 255 - b;
        }
        *px = Rgba([r, g, b, px[3]]);
    }
    let img = DynamicImage::ImageRgba8(buf);
    if p.blur {
        img.blur(1.5)
    } else {
        img
    }
}

fn to_texture(ctx: &egui::Context, img: &DynamicImage, max_size: u32) -> egui::TextureHandle {
    let thumb = img.thumbnail(max_size, max_size);
    let rgb = thumb.to_rgb8();
    let (w, h) = (rgb.width(), rgb.height());
    let color = egui::ColorImage::from_rgb([w as usize, h as usize], &rgb.into_raw());
    ctx.load_texture(format!("photo-preview-{w}x{h}"), color, egui::TextureOptions::default())
}

struct PhotoApp {
    path: String,
    output: String,
    original: Option<DynamicImage>,
    brightness: i32,
    contrast: i32,
    grayscale: bool,
    invert: bool,
    blur: bool,
    preview: Option<egui::TextureHandle>,
    preview_key: Option<(i32, i32, bool, bool, bool, String)>,
    status: String,
}

impl PhotoApp {
    fn params(&self) -> Params {
        Params {
            brightness: self.brightness,
            contrast: self.contrast,
            grayscale: self.grayscale,
            invert: self.invert,
            blur: self.blur,
        }
    }
    fn load(&mut self) {
        match image::open(&self.path) {
            Ok(img) => {
                self.status = format!("Dimuat {}x{}", img.width(), img.height());
                self.original = Some(img);
                self.preview = None;
                self.preview_key = None;
                if self.output.is_empty() {
                    let p = Path::new(&self.path);
                    let stem = p.file_stem().unwrap_or_default().to_string_lossy();
                    let ext = p.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_else(|| "png".into());
                    self.output = format!("{stem}-edit.{ext}");
                }
            }
            Err(e) => self.status = format!("Gagal membuka gambar: {e}"),
        }
    }
    fn save(&mut self) {
        let Some(original) = &self.original else {
            self.status = "Muat gambar dulu.".into();
            return;
        };
        let edited = apply_params(original, self.params());
        let out = if self.output.trim().is_empty() {
            "hasil-edit.png".to_string()
        } else {
            self.output.clone()
        };
        let fmt = image::ImageFormat::from_extension(
            Path::new(&out).extension().and_then(|e| e.to_str()).unwrap_or("png"),
        )
        .unwrap_or(image::ImageFormat::Png);
        match edited.save_with_format(&out, fmt) {
            Ok(()) => self.status = format!("Tersimpan ke {out}."),
            Err(e) => self.status = format!("Gagal menyimpan: {e}"),
        }
    }
    fn rotate_flip(&mut self, kind: &str) {
        if let Some(img) = &self.original {
            self.original = Some(match kind {
                "cw" => img.rotate90(),
                "ccw" => img.rotate270(),
                "flip" => img.fliph(),
                _ => img.flipv(),
            });
            self.preview = None;
            self.preview_key = None;
        }
    }
}

impl eframe::App for PhotoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(360.0).hint_text("gambar.jpg"));
                if ui.button("Buka").clicked() {
                    self.load();
                }
                ui.add(egui::TextEdit::singleline(&mut self.output).desired_width(220.0).hint_text("hasil-edit.png"));
                if ui.button("Simpan").clicked() {
                    self.save();
                }
            });
            ui.label(&self.status);
        });
        egui::SidePanel::left("tools").default_width(240.0).show(ctx, |ui| {
            ui.heading("Penyesuaian");
            ui.add(egui::Slider::new(&mut self.brightness, -100..=100).text("Kecerahan"));
            ui.add(egui::Slider::new(&mut self.contrast, -100..=100).text("Kontras"));
            ui.checkbox(&mut self.grayscale, "Grayscale");
            ui.checkbox(&mut self.invert, "Invert");
            ui.checkbox(&mut self.blur, "Blur lembut");
            ui.separator();
            ui.heading("Transformasi (diterapkan ke asli)");
            ui.horizontal(|ui| {
                if ui.button("⟳ 90°").clicked() {
                    self.rotate_flip("cw");
                }
                if ui.button("⟲ 90°").clicked() {
                    self.rotate_flip("ccw");
                }
                if ui.button("⇋ Balik H").clicked() {
                    self.rotate_flip("flip");
                }
                if ui.button("⇵ Balik V").clicked() {
                    self.rotate_flip("flipv");
                }
            });
            if ui.button("Reset semua").clicked() {
                self.brightness = 0;
                self.contrast = 0;
                self.grayscale = false;
                self.invert = false;
                self.blur = false;
                self.preview_key = None;
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            match &self.original {
                None => {
                    ui.label("Muat gambar lewat kolom path di atas (jpg/png/gif/bmp/webp/ppm).");
                }
                Some(original) => {
                    let key = (
                        self.brightness,
                        self.contrast,
                        self.grayscale,
                        self.invert,
                        self.blur,
                        format!("{}x{}", original.width(), original.height()),
                    );
                    // regenerasi tekstur hanya saat parameter/asli berubah:
                    // kunci sederhana via status gambar pertama (cukup untuk preview)
                    if self.preview_key.as_ref() != Some(&key) {
                        let edited = apply_params(original, self.params());
                        self.preview = Some(to_texture(ctx, &edited, 760));
                        self.preview_key = Some(key);
                    }
                    if let Some(tex) = &self.preview {
                        let size = tex.size_vec2();
                        let avail = ui.available_size();
                        let scale = (avail.x / size.x).min(avail.y / size.y).min(1.0);
                        ui.add(egui::Image::new((tex.id(), size * scale)));
                    }
                }
            }
        });
    }
}

fn main() {
    let a = args();
    let path_arg = a.iter().find(|w| !w.starts_with('-')).cloned();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("photo-editor [gambar] — editor foto GUI (kecerahan/kontras/filter/simpan). --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let path = path_arg.unwrap_or_else(|| "contoh.png".into());
        match image::open(&path) {
            Ok(img) => {
                let edited = apply_params(
                    &img,
                    Params { brightness: 10, contrast: 20, grayscale: true, invert: false, blur: false },
                );
                println!(
                    "smoke: {}x{} -> grayscale+cerah ok ({}x{})",
                    img.width(),
                    img.height(),
                    edited.width(),
                    edited.height()
                );
            }
            Err(e) => println!("smoke: gambar tidak bisa dibuka ({e})"),
        }
        return;
    }
    let mut app = PhotoApp {
        path: path_arg.clone().unwrap_or_default(),
        output: String::new(),
        original: None,
        brightness: 0,
        contrast: 0,
        grayscale: false,
        invert: false,
        blur: false,
        preview: None,
        preview_key: None,
        status: String::new(),
    };
    if path_arg.is_some() {
        app.load();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Photo Editor",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
    let _ = ImageBuffer::<Rgba<u8>, Vec<u8>>::new(0, 0);
}
