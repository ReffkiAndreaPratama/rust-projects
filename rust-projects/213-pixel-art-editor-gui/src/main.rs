//! Pixel Art Editor GUI — kanvas grid yang bisa dilukis klik/seret,
//! palet warna, penghapus, ekspor PNG (transparan untuk sel kosong).
//! Contoh: pixel-art-editor-gui [--smoke] [--out karya.png]

use image::{ImageBuffer, Rgba};
use tools_shared::{args, flag_value, has_flag};

const W: usize = 24;
const H: usize = 16;
const PALETTE: [(u8, u8, u8); 12] = [
    (0, 0, 0),
    (255, 255, 255),
    (230, 60, 60),
    (245, 160, 60),
    (245, 220, 80),
    (90, 200, 90),
    (70, 170, 255),
    (90, 90, 240),
    (190, 110, 240),
    (240, 140, 190),
    (140, 90, 50),
    (120, 120, 120),
];

type Cells = Vec<Option<[u8; 3]>>;

fn blank_canvas() -> Cells {
    vec![None; W * H]
}

fn idx(x: usize, y: usize) -> usize {
    y * W + x
}

fn export_png(cells: &Cells, scale: u32, path: &str) -> Result<String, String> {
    let scale = scale.max(1);
    let mut img = ImageBuffer::new(W as u32 * scale, H as u32 * scale);
    for y in 0..H {
        for x in 0..W {
            let px = match cells[idx(x, y)] {
                Some([r, g, b]) => Rgba([r, g, b, 255]),
                None => Rgba([0, 0, 0, 0]),
            };
            for dy in 0..scale {
                for dx in 0..scale {
                    img.put_pixel(x as u32 * scale + dx, y as u32 * scale + dy, px);
                }
            }
        }
        let _ = y;
    }
    img.save(path).map_err(|e| format!("gagal menyimpan {path}: {e}"))?;
    Ok(format!("{}x{} (skala {scale})", img.width(), img.height()))
}

struct PixelApp {
    cells: Cells,
    color_idx: usize,
    eraser: bool,
    output: String,
    scale: String,
    status: String,
}

impl PixelApp {
    fn paint_at(&mut self, pos: egui::Pos2, rect: egui::Rect) {
        let cell_w = rect.width() / W as f32;
        let cell_h = rect.height() / H as f32;
        if cell_w <= 0.0 || cell_h <= 0.0 {
            return;
        }
        let cx = ((pos.x - rect.left()) / cell_w).floor() as i32;
        let cy = ((pos.y - rect.top()) / cell_h).floor() as i32;
        if cx < 0 || cy < 0 || cx as usize >= W || cy as usize >= H {
            return;
        }
        let i = idx(cx as usize, cy as usize);
        self.cells[i] = if self.eraser {
            None
        } else {
            Some(PALETTE[self.color_idx.min(PALETTE.len() - 1)].into())
        };
    }
}

impl eframe::App for PixelApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🎨 Pixel Art Editor");
                ui.label("Warna:");
                for (i, c) in PALETTE.iter().enumerate() {
                    let col = egui::Color32::from_rgb(c.0, c.1, c.2);
                    let mut btn = egui::Button::new("").fill(col).min_size(egui::vec2(22.0, 22.0));
                    if self.color_idx == i && !self.eraser {
                        btn = btn.stroke(egui::Stroke::new(2.0, egui::Color32::WHITE));
                    }
                    if ui.add(btn).clicked() {
                        self.color_idx = i;
                        self.eraser = false;
                    }
                }
                if ui.selectable_label(self.eraser, "🧽 Penghapus").clicked() {
                    self.eraser = !self.eraser;
                }
            });
            ui.horizontal(|ui| {
                ui.label("Skala ekspor x:");
                ui.add(egui::TextEdit::singleline(&mut self.scale).desired_width(50.0));
                ui.add(egui::TextEdit::singleline(&mut self.output).desired_width(180.0).hint_text("karya.png"));
                if ui.button("💾 Ekspor PNG").clicked() {
                    let scale: u32 = self.scale.trim().parse().unwrap_or(16);
                    self.status = match export_png(&self.cells, scale, self.output.trim()) {
                        Ok(size) => format!("Tersimpan {} ({size})", self.output.trim()),
                        Err(e) => e,
                    };
                }
                if ui.button("🧹 Bersihkan").clicked() {
                    self.cells = blank_canvas();
                    self.status = "Kanvas dibersihkan.".into();
                }
                if ui.button("🌈 Isi semua").clicked() {
                    let c = PALETTE[self.color_idx.min(PALETTE.len() - 1)];
                    for cell in self.cells.iter_mut() {
                        *cell = Some(c.into());
                    }
                }
            });
            ui.label(&self.status);
            ui.label("Klik/seret pada kanvas untuk melukis. Sel kosong = transparan saat diekspor.");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let cell = 26.0f32;
                let (rect, resp) = ui.allocate_exact_size(
                    egui::vec2(W as f32 * cell, H as f32 * cell),
                    egui::Sense::drag(),
                );
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(40, 40, 46));
                let cw = rect.width() / W as f32;
                let ch = rect.height() / H as f32;
                for y in 0..H {
                    for x in 0..W {
                        let p = rect.min + egui::vec2(x as f32 * cw, y as f32 * ch);
                        let cell_rect = egui::Rect::from_min_size(p, egui::vec2(cw - 1.0, ch - 1.0));
                        let fill = match self.cells[idx(x, y)] {
                            Some([r, g, b]) => egui::Color32::from_rgb(r, g, b),
                            None => egui::Color32::from_rgb(52, 52, 60),
                        };
                        painter.rect_filled(cell_rect, 2.0, fill);
                    }
                }
                if resp.dragged() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        self.paint_at(pos, rect);
                    }
                }
                if resp.clicked() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        self.paint_at(pos, rect);
                    }
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let out = flag_value(&a, "--out").unwrap_or_else(|| "karya.png".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("pixel-art-editor-gui [--out karya.png] — lukis pixel art, ekspor PNG. --smoke tes ekspor pola.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let mut cells = blank_canvas();
        // pola hati-ish sederhana dari kotak
        for &(x, y) in &[(2usize, 3usize), (3, 3), (5, 3), (6, 3), (2, 4), (3, 4), (4, 4), (5, 4), (6, 4), (3, 5), (4, 5), (5, 5), (4, 6)] {
            cells[idx(x, y)] = Some(PALETTE[2].into());
        }
        let tmp = std::env::temp_dir().join("batch10-pixel-smoke.png");
        match export_png(&cells, 8, &tmp.display().to_string()) {
            Ok(size) => {
                println!("smoke: ekspor pola -> {} ({})", tmp.display(), size);
                let _ = std::fs::remove_file(&tmp);
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let app = PixelApp {
        cells: blank_canvas(),
        color_idx: 2,
        eraser: false,
        output: out,
        scale: "16".into(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([760.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Pixel Art Editor", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_dimensions() {
        let cells = blank_canvas();
        let tmp = std::env::temp_dir().join("batch10-pixel-test.png");
        let info = export_png(&cells, 4, &tmp.display().to_string()).unwrap();
        assert!(info.contains("96x64"));
        let _ = std::fs::remove_file(&tmp);
    }
}
