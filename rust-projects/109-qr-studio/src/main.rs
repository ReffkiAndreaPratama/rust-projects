//! QR Studio GUI — buat QR dari teks/link, pratinjau langsung, simpan PNG/SVG.
//! Contoh: qr-studio [--smoke]

use qrcode::QrCode;
use tools_shared::args;

fn render_png_bytes(text: &str, size: u32) -> Option<image::ImageBuffer<image::Luma<u8>, Vec<u8>>> {
    let code = QrCode::new(text.as_bytes()).ok()?;
    Some(code.render::<image::Luma<u8>>().min_dimensions(size, size).build())
}

struct QrApp {
    text: String,
    size: f64,
    texture: Option<egui::TextureHandle>,
    last_key: String,
    status: String,
}

impl QrApp {
    fn regenerate(&mut self, ctx: &egui::Context) {
        let key = format!("{}|{}", self.text, self.size as u32);
        if key == self.last_key {
            return;
        }
        self.last_key = key;
        self.texture = None;
        if self.text.is_empty() {
            return;
        }
        match render_png_bytes(&self.text, self.size.round() as u32) {
            Some(buf) => {
                let rgb = image::DynamicImage::ImageLuma8(buf).to_rgb8();
                let (w, h) = (rgb.width(), rgb.height());
                let color = egui::ColorImage::from_rgb([w as usize, h as usize], &rgb.into_raw());
                self.texture = Some(ctx.load_texture("qr-preview", color, egui::TextureOptions::default()));
                self.status = format!("QR {} karakter, {}x{} px", self.text.chars().count(), w, h);
            }
            None => self.status = "Teks terlalu panjang untuk kode QR.".into(),
        }
    }
    fn save_png(&mut self) {
        match render_png_bytes(&self.text, self.size.round() as u32) {
            Some(buf) => match buf.save("qr.png") {
                Ok(()) => self.status = "Tersimpan ke qr.png".into(),
                Err(e) => self.status = format!("Gagal menyimpan PNG: {e}"),
            },
            None => self.status = "Teks terlalu panjang untuk kode QR.".into(),
        }
    }
    fn save_svg(&mut self) {
        match QrCode::new(self.text.as_bytes()) {
            Ok(code) => {
                let svg = code
                    .render::<qrcode::render::svg::Color>()
                    .min_dimensions(512, 512)
                    .build();
                match std::fs::write("qr.svg", svg) {
                    Ok(()) => self.status = "Tersimpan ke qr.svg".into(),
                    Err(e) => self.status = format!("Gagal menyimpan SVG: {e}"),
                }
            }
            Err(_) => self.status = "Teks terlalu panjang untuk kode QR.".into(),
        }
    }
}

impl eframe::App for QrApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.regenerate(ctx);
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("QR Studio");
            ui.label("Teks / URL:");
            ui.add(
                egui::TextEdit::multiline(&mut self.text)
                    .desired_width(440.0)
                    .desired_rows(3)
                    .hint_text("https://contoh.com"),
            );
            ui.add(egui::Slider::new(&mut self.size, 128.0..=1024.0).text("Ukuran PNG (px)"));
            ui.horizontal(|ui| {
                if ui.button("Simpan PNG (qr.png)").clicked() {
                    self.save_png();
                }
                if ui.button("Simpan SVG (qr.svg)").clicked() {
                    self.save_svg();
                }
            });
            ui.label(&self.status);
            ui.separator();
            if let Some(tex) = &self.texture {
                let size = tex.size_vec2();
                let shown = size * 0.6;
                ui.add(egui::Image::new((tex.id(), shown)));
            } else {
                ui.label("Ketik teks untuk membuat pratinjau QR.");
            }
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("qr-studio — generator QR GUI (pratinjau + simpan PNG/SVG). --smoke untuk tes render.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match render_png_bytes("halo qr studio", 256) {
            Some(buf) => println!("smoke: QR ter-render {}x{}", buf.width(), buf.height()),
            None => println!("smoke: render gagal"),
        }
        return;
    }
    let app = QrApp {
        text: String::new(),
        size: 512.0,
        texture: None,
        last_key: String::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([560.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "QR Studio",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
