//! CSV Chart GUI — muat file CSV, pilih kolom X/Y numerik, gambar grafiknya.
//! Jenis: garis, titik (scatter), batang. Baris non-numerik pada kolom
//! terpilih dilewati diam-diam. Contoh: csv-chart-gui [data.csv] [--smoke]

use std::path::Path;
use tools_shared::{args, flag_value, parse_csv};

#[derive(Clone, Copy, PartialEq)]
enum ChartKind {
    Line,
    Scatter,
    Bars,
}

fn numeric_pairs(rows: &[Vec<String>], xi: usize, yi: usize) -> Vec<(f64, f64)> {
    rows.iter()
        .filter_map(|r| {
            let x = r.get(xi).and_then(|s| s.trim().parse::<f64>().ok())?;
            let y = r.get(yi).and_then(|s| s.trim().parse::<f64>().ok())?;
            Some((x, y))
        })
        .collect()
}

fn numeric_columns(rows: &[Vec<String>], ncols: usize) -> Vec<bool> {
    let mut flags = vec![false; ncols];
    if rows.is_empty() {
        return flags;
    }
    for c in 0..ncols {
        let mut ok_count = 0usize;
        let mut seen = 0usize;
        for r in rows.iter().take(20) {
            if let Some(v) = r.get(c) {
                seen += 1;
                if v.trim().parse::<f64>().is_ok() {
                    ok_count += 1;
                }
            }
        }
        flags[c] = seen > 0 && ok_count * 2 >= seen;
    }
    flags
}

struct CsvChartApp {
    path: String,
    header: Vec<String>,
    rows: Vec<Vec<String>>,
    xi: usize,
    yi: usize,
    kind: ChartKind,
    status: String,
}

impl CsvChartApp {
    fn load(&mut self) {
        match std::fs::read_to_string(self.path.trim()) {
            Ok(text) => {
                let all = parse_csv(&text);
                if all.is_empty() {
                    self.status = "CSV kosong / tidak bisa di-parse.".into();
                    return;
                }
                self.header = all[0].clone();
                self.rows = all[1..].to_vec();
                let ncols = self.header.len();
                let flags = numeric_columns(&self.rows, ncols);
                // default: kolom numerik pertama untuk X dan Y berbeda bila mungkin
                let numeric: Vec<usize> = (0..ncols).filter(|&c| flags[c]).collect();
                if !numeric.is_empty() {
                    self.xi = numeric[0];
                    self.yi = *numeric.last().unwrap();
                }
                self.status = format!(
                    "{} baris data, {} kolom (numerik: {})",
                    self.rows.len(),
                    ncols,
                    numeric.len()
                );
            }
            Err(e) => self.status = format!("Gagal membaca {}: {e}", self.path.trim()),
        }
    }
}

impl eframe::App for CsvChartApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("CSV Chart");
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(360.0).hint_text("data.csv"));
                if ui.button("Muat CSV").clicked() {
                    self.load();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Sumbu X:");
                egui::ComboBox::from_label("").selected_text(self.header.get(self.xi).cloned().unwrap_or_default()).show_ui(ui, |ui| {
                    for (i, h) in self.header.iter().enumerate() {
                        ui.selectable_value(&mut self.xi, i, h.clone());
                    }
                });
                ui.label("Sumbu Y:");
                egui::ComboBox::from_label("").selected_text(self.header.get(self.yi).cloned().unwrap_or_default()).show_ui(ui, |ui| {
                    for (i, h) in self.header.iter().enumerate() {
                        ui.selectable_value(&mut self.yi, i, h.clone());
                    }
                });
                if ui.selectable_label(self.kind == ChartKind::Line, "Garis").clicked() {
                    self.kind = ChartKind::Line;
                }
                if ui.selectable_label(self.kind == ChartKind::Scatter, "Titik").clicked() {
                    self.kind = ChartKind::Scatter;
                }
                if ui.selectable_label(self.kind == ChartKind::Bars, "Batang").clicked() {
                    self.kind = ChartKind::Bars;
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let data_rows = if self.header.is_empty() { &self.rows[..] } else { &self.rows[..] };
            let _ = data_rows;
            if self.header.is_empty() {
                ui.label("Muat file CSV untuk menggambar grafiknya.");
                return;
            }
            let points = numeric_pairs(&self.rows, self.xi, self.yi);
            if points.is_empty() {
                ui.label("Tidak ada baris numerik pada kedua kolom terpilih.");
                return;
            }
            ui.label(format!(
                "{} titik dari {} baris — X: {} · Y: {}",
                points.len(),
                self.rows.len(),
                self.header[self.xi],
                self.header[self.yi]
            ));
            let avail = ui.available_size();
            let (rect, _) = ui.allocate_exact_size(egui::vec2(avail.x, (avail.y * 0.85).max(200.0)), egui::Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(24, 26, 32));
            let min_x = points.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
            let max_x = points.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
            let min_y0 = points.iter().map(|p| p.1).fold(0.0f64, f64::min);
            let max_y = points.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
            let lo_y = if self.kind == ChartKind::Bars { min_y0.min(0.0) } else { points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min) };
            let pad_x = ((max_x - min_x) * 0.05).max(1e-9);
            let pad_y = ((max_y - lo_y) * 0.08).max(1e-9);
            let (x0, x1) = (min_x - pad_x, max_x + pad_x);
            let (y0, y1) = (lo_y - pad_y, max_y + pad_y);
            let x_of = |v: f64| -> f32 {
                rect.left() + 64.0 + ((v - x0) / (x1 - x0).max(1e-9)) as f32 * (rect.width() - 84.0)
            };
            let y_of = |v: f64| -> f32 {
                rect.bottom() - 36.0 - ((v - y0) / (y1 - y0).max(1e-9)) as f32 * (rect.height() - 56.0)
            };
            for g in 0..=4 {
                let v = y0 + (y1 - y0) * g as f64 / 4.0;
                let y = y_of(v);
                painter.line_segment(
                    [egui::pos2(rect.left() + 58.0, y), egui::pos2(rect.right() - 14.0, y)],
                    egui::Stroke::new(1.0, egui::Color32::from_rgb(55, 60, 72)),
                );
                painter.text(egui::pos2(rect.left() + 4.0, y), egui::Align2::LEFT_CENTER, format!("{v:.2}"), egui::FontId::monospace(11.0), egui::Color32::LIGHT_GRAY);
            }
            let col = egui::Color32::from_rgb(90, 190, 255);
            match self.kind {
                ChartKind::Line => {
                    for w in points.windows(2) {
                        painter.line_segment(
                            [egui::pos2(x_of(w[0].0), y_of(w[0].1)), egui::pos2(x_of(w[1].0), y_of(w[1].1))],
                            egui::Stroke::new(2.0, col),
                        );
                    }
                }
                ChartKind::Scatter => {
                    for p in &points {
                        painter.circle_filled(egui::pos2(x_of(p.0), y_of(p.1)), 3.5, col);
                    }
                }
                ChartKind::Bars => {
                    let bw = ((rect.width() - 84.0) / points.len().max(1) as f32).max(1.0);
                    let base_y = y_of(0.0f64.min(y0).max(lo_y));
                    let zero_y = if lo_y <= 0.0 && max_y >= 0.0 { y_of(0.0) } else { rect.bottom() - 36.0 };
                    let _ = base_y;
                    for (i, p) in points.iter().enumerate() {
                        let x = rect.left() + 64.0 + i as f32 * bw;
                        let y_top = y_of(p.1);
                        let r = egui::Rect::from_min_max(
                            egui::pos2(x, y_top.min(zero_y)),
                            egui::pos2(x + bw * 0.8, y_top.max(zero_y)),
                        );
                        painter.rect_filled(r, 2.0, col);
                    }
                }
            }
            painter.text(
                egui::pos2(rect.left() + 64.0, rect.bottom() - 14.0),
                egui::Align2::LEFT_CENTER,
                format!("{} = {min_x:.2}", self.header[self.xi]),
                egui::FontId::monospace(11.0),
                egui::Color32::GRAY,
            );
            painter.text(
                egui::pos2(rect.right() - 14.0, rect.bottom() - 14.0),
                egui::Align2::RIGHT_CENTER,
                format!("{max_x:.2}", ),
                egui::FontId::monospace(11.0),
                egui::Color32::GRAY,
            );
        });
    }
}

fn main() {
    let a = args();
    let path = flag_value(&a, "--file")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "data.csv".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("csv-chart-gui [data.csv] — grafik dari kolom CSV numerik. --smoke untuk tes parse.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        if Path::new(&path).exists() {
            match std::fs::read_to_string(&path) {
                Ok(text) => {
                    let all = parse_csv(&text);
                    if all.len() > 1 {
                        let rows = &all[1..];
                        let flags = numeric_columns(rows, all[0].len());
                        println!("smoke: {} baris, kolom numerik = {:?}", rows.len(), flags);
                    } else {
                        println!("smoke: CSV hanya header/kosong");
                    }
                }
                Err(e) => println!("smoke: gagal baca: {e}"),
            }
        } else {
            let text = "bulan,penjualan,biaya\nJan,10,4\nFeb,lima,3\nMar,15,6\nApr,12,5";
            let all = parse_csv(text);
            let rows = &all[1..];
            let flags = numeric_columns(rows, all[0].len());
            let pairs = numeric_pairs(rows, 1, 2);
            println!("smoke: sampel {} baris, numerik={:?}, pasangan valid={} {:?}", rows.len(), flags, pairs.len(), pairs);
        }
        return;
    }
    let mut app = CsvChartApp {
        path: path.clone(),
        header: Vec::new(),
        rows: Vec::new(),
        xi: 0,
        yi: 1,
        kind: ChartKind::Line,
        status: String::new(),
    };
    if Path::new(&path).exists() {
        app.load();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1080.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("CSV Chart", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_skip_nonnumeric() {
        let rows = parse_csv("x,y\n1,2\nfoo,3\n4,bar\n5,6");
        let pairs = numeric_pairs(&rows[1..], 0, 1);
        assert_eq!(pairs.len(), 2);
        assert_eq!(numeric_columns(&rows[1..], 2), vec![true, true]);
    }
}
