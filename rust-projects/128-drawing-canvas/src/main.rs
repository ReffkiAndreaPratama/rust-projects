//! Drawing Canvas GUI — kanvas gambar bebas: goresan mouse, warna, ukuran kuas,
//! bersihkan, simpan PNG. Terinspirasi Paint/MS Paint modern.
//! Contoh: drawing-canvas [--smoke]

use image::{ImageBuffer, Rgba};
use tools_shared::args;

const W: u32 = 900;
const H: u32 = 620;

fn stamp(pix: &mut ImageBuffer<Rgba<u8>, Vec<u8>>, cx: i32, cy: i32, radius: i32, color: Rgba<u8>) {
    let r2 = radius * radius;
    for y in (cy - radius)..=(cy + radius) {
        for x in (cx - radius)..=(cx + radius) {
            if x < 0 || y < 0 || x as u32 >= W || y as u32 >= H {
                continue;
            }
            let dx = x - cx;
            let dy = y - cy;
            if dx * dx + dy * dy <= r2 {
                pix.put_pixel(x as u32, y as u32, color);
            }
        }
    }
}

fn draw_line(pix: &mut ImageBuffer<Rgba<u8>, Vec<u8>>, from: (i32, i32), to: (i32, i32), radius: i32, color: Rgba<u8>) {
    let steps = ((to.0 - from.0).abs().max((to.1 - from.1).abs())).max(1);
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let x = (from.0 as f64 + (to.0 - from.0) as f64 * t).round() as i32;
        let y = (from.1 as f64 + (to.1 - from.1) as f64 * t).round() as i32;
        stamp(pix, x, y, radius, color);
    }
}

struct CanvasApp {
    pix: ImageBuffer<Rgba<u8>, Vec<u8>>,
    texture: Option<egui::TextureHandle>,
    version: u64,
    shown_version: u64,
    r: u8,
    g: u8,
    b: u8,
    brush: f32,
    last_point: Option<(i32, i32)>,
    save_path: String,
    status: String,
}

impl CanvasApp {
    fn new() -> Self {
        CanvasApp {
            pix: ImageBuffer::from_pixel(W, H, Rgba([255, 255, 255, 255])),
            texture: None,
            version: 0,
            shown_version: u64::MAX,
            r: 30,
            g: 30,
            b: 30,
            brush: 6.0,
            last_point: None,
            save_path: "gambar.png".into(),
            status: String::new(),
        }
    }
    fn color(&self) -> Rgba<u8> {
        Rgba([self.r, self.g, self.b, 255])
    }
    fn clear(&mut self) {
        for p in self.pix.pixels_mut() {
            *p = Rgba([255, 255, 255, 255]);
        }
        self.version += 1;
    }
}

impl eframe::App for CanvasApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Drawing Canvas");
                ui.label("Warna:");
                ui.add(egui::Slider::new(&mut self.r, 0..=255).text("R"));
                ui.add(egui::Slider::new(&mut self.g, 0..=255).text("G"));
                ui.add(egui::Slider::new(&mut self.b, 0..=255).text("B"));
                ui.add(egui::Slider::new(&mut self.brush, 1.0..=40.0).text("Kuas"));
            });
            ui.horizontal(|ui| {
                for (r, g, b) in [
                    (30, 30, 30), (230, 60, 60), (240, 140, 30), (240, 200, 40), (70, 180, 80),
                    (60, 140, 240), (150, 80, 220), (255, 255, 255),
                ] {
                    if ui
                        .add(egui::Button::new("").fill(egui::Color32::from_rgb(r, g, b)))
                        .clicked()
                    {
                        self.r = r;
                        self.g = g;
                        self.b = b;
                    }
                }
                if ui.button("🧹 Bersihkan").clicked() {
                    self.clear();
                }
                ui.add(egui::TextEdit::singleline(&mut self.save_path).desired_width(160.0));
                if ui.button("💾 Simpan PNG").clicked() {
                    match self.pix.save(&self.save_path) {
                        Ok(()) => self.status = format!("Tersimpan ke {}", self.save_path),
                        Err(e) => self.status = format!("Gagal menyimpan: {e}"),
                    }
                }
            });
            ui.label(&self.status);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.texture.is_none() || self.shown_version != self.version {
                let color = egui::ColorImage::from_rgba_unmultiplied([W as usize, H as usize], &self.pix.clone().into_raw());
                self.texture = Some(ctx.load_texture("canvas", color, egui::TextureOptions::default()));
                self.shown_version = self.version;
            }
            let Some(tex) = self.texture.clone() else { return };
            let avail = ui.available_size();
            let scale = (avail.x / W as f32).min(avail.y / H as f32).min(1.0);
            let shown = egui::vec2(W as f32 * scale, H as f32 * scale);
            let resp = ui.add(egui::Image::new((tex.id(), shown)));
            let rect = resp.rect;
            if resp.is_pointer_button_down_on() {
                if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                    let local = ((pos.x - rect.min.x) / scale) as i32;
                    let local_y = ((pos.y - rect.min.y) / scale) as i32;
                    if local >= 0 && local < W as i32 && local_y >= 0 && local_y < H as i32 {
                        let radius = (self.brush / 2.0).round() as i32;
                        let color = self.color();
                        match self.last_point {
                            Some(prev) => draw_line(&mut self.pix, prev, (local, local_y), radius, color),
                            None => stamp(&mut self.pix, local, local_y, radius, color),
                        }
                        self.last_point = Some((local, local_y));
                        self.version += 1;
                    }
                }
            } else {
                self.last_point = None;
            }
            ui.label("Seret mouse di atas kanvas untuk menggambar.");
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("drawing-canvas — kanvas gambar GUI (goresan mouse, warna, kuas, simpan PNG). --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut pix = ImageBuffer::from_pixel(W, H, Rgba([255, 255, 255, 255]));
        draw_line(&mut pix, (10, 10), (200, 120), 3, Rgba([220, 40, 40, 255]));
        let nonwhite = pix.pixels().filter(|p| **p != Rgba([255, 255, 255, 255])).count();
        println!("smoke: garis digambar, {nonwhite} piksel berwarna");
        return;
    }
    let app = CanvasApp::new();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Drawing Canvas",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
