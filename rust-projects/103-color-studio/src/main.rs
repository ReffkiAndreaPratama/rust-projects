//! Color Studio GUI — pemilih warna RGB/HSV dengan pratinjau & salin format.
//! Terinspirasi ColorSnapper / color picker modern.
//! Contoh: color-studio [RRGGBB]   (mis. color-studio 4F8FF7)

use tools_shared::args;

fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
    let (r, g, b) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        (((g - b) / d) % 6.0 + 6.0) % 6.0 * 60.0
    } else if max == g {
        ((b - r) / d + 2.0) * 60.0
    } else {
        ((r - g) / d + 4.0) * 60.0
    };
    let s = if max == 0.0 { 0.0 } else { d / max };
    (h, s, max)
}

fn hsv_to_rgb(h: f64, s: f64, v: f64) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0) / 60.0;
    let c = v * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = match h as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        ((r1 + m) * 255.0).round() as u8,
        ((g1 + m) * 255.0).round() as u8,
        ((b1 + m) * 255.0).round() as u8,
    )
}

fn parse_hex(s: &str) -> Option<(u8, u8, u8)> {
    let t = s.trim().trim_start_matches('#');
    if t.len() != 6 || !t.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&t[0..2], 16).ok()?;
    let g = u8::from_str_radix(&t[2..4], 16).ok()?;
    let b = u8::from_str_radix(&t[4..6], 16).ok()?;
    Some((r, g, b))
}

struct ColorApp {
    r: u8,
    g: u8,
    b: u8,
    hue: f64,
    sat: f64,
    val: f64,
    hex: String,
    status: String,
}

impl ColorApp {
    fn new(r: u8, g: u8, b: u8) -> Self {
        let (h, s, v) = rgb_to_hsv(r, g, b);
        ColorApp {
            r,
            g,
            b,
            hue: h,
            sat: s,
            val: v,
            hex: format!("#{:02X}{:02X}{:02X}", r, g, b),
            status: String::new(),
        }
    }
    fn sync_from_rgb(&mut self) {
        let (h, s, v) = rgb_to_hsv(self.r, self.g, self.b);
        self.hue = h;
        self.sat = s;
        self.val = v;
        self.hex = format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b);
    }
    fn sync_from_hsv(&mut self) {
        let (r, g, b) = hsv_to_rgb(self.hue, self.sat, self.val);
        self.r = r;
        self.g = g;
        self.b = b;
        self.hex = format!("#{:02X}{:02X}{:02X}", r, g, b);
    }
}

impl eframe::App for ColorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Color Studio");
            // pratinjau warna
            let (rect, _) = ui.allocate_exact_size(egui::vec2(360.0, 110.0), egui::Sense::hover());
            ui.painter().rect_filled(
                rect,
                egui::Rounding::same(8.0),
                egui::Color32::from_rgb(self.r, self.g, self.b),
            );
            ui.label(egui::RichText::new(&self.hex).size(22.0).strong());

            ui.separator();
            ui.label("RGB:");
            let mut changed = false;
            changed |= ui.add(egui::Slider::new(&mut self.r, 0..=255).text("R")).changed();
            changed |= ui.add(egui::Slider::new(&mut self.g, 0..=255).text("G")).changed();
            changed |= ui.add(egui::Slider::new(&mut self.b, 0..=255).text("B")).changed();
            if changed {
                self.sync_from_rgb();
            }
            ui.label("HSV:");
            let mut hchanged = false;
            hchanged |= ui.add(egui::Slider::new(&mut self.hue, 0.0..=360.0).text("Hue")).changed();
            hchanged |= ui.add(egui::Slider::new(&mut self.sat, 0.0..=1.0).text("Saturation")).changed();
            hchanged |= ui.add(egui::Slider::new(&mut self.val, 0.0..=1.0).text("Value")).changed();
            if hchanged {
                self.sync_from_hsv();
            }

            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Hex:");
                let edit = ui.add(egui::TextEdit::singleline(&mut self.hex).desired_width(120.0));
                if edit.changed() {
                    if let Some((r, g, b)) = parse_hex(&self.hex) {
                        self.r = r;
                        self.g = g;
                        self.b = b;
                        let (h, s, v) = rgb_to_hsv(r, g, b);
                        self.hue = h;
                        self.sat = s;
                        self.val = v;
                    }
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Salin HEX").clicked() {
                    ctx.copy_text(self.hex.clone());
                    self.status = format!("{} disalin ke clipboard.", self.hex);
                }
                if ui.button("Salin RGB").clicked() {
                    let t = format!("rgb({}, {}, {})", self.r, self.g, self.b);
                    ctx.copy_text(t);
                    self.status = "rgb(...) disalin ke clipboard.".into();
                }
            });
            ui.label(&self.status);
            ui.separator();
            ui.label("Preset:");
            ui.horizontal_wrapped(|ui| {
                for (r, g, b) in [
                    (244, 67, 54), (255, 152, 0), (253, 216, 53), (76, 175, 80), (33, 150, 243),
                    (156, 39, 176), (79, 143, 247), (255, 255, 255), (33, 33, 33), (121, 85, 72),
                ] {
                    let btn = egui::Button::new("").fill(egui::Color32::from_rgb(r, g, b));
                    if ui.add(btn).clicked() {
                        self.r = r;
                        self.g = g;
                        self.b = b;
                        self.sync_from_rgb();
                    }
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let initial = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .and_then(|s| parse_hex(s))
        .unwrap_or((79, 143, 247));
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("color-studio [RRGGBB] — pemilih warna RGB/HSV GUI. --smoke untuk tes konversi.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let (h, s, v) = rgb_to_hsv(initial.0, initial.1, initial.2);
        let back = hsv_to_rgb(h, s, v);
        println!(
            "smoke: #{:02X}{:02X}{:02X} -> HSV({h:.0},{s:.2},{v:.2}) -> #{:02X}{:02X}{:02X}",
            initial.0, initial.1, initial.2, back.0, back.1, back.2
        );
        return;
    }
    let app = ColorApp::new(initial.0, initial.1, initial.2);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([480.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Color Studio",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
