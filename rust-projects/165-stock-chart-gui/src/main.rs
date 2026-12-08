//! Stock Chart GUI — grafik garis interaktif harga saham dari Yahoo Finance.
//! Sumber: endpoint publik query1.finance.yahoo.com/v8 chart API (tanpa API key).
//! Mode: pilih simbol + rentang waktu, arahkan kursor ke grafik untuk nilai sesaat.
//! Contoh: stock-chart-gui [--smoke] [--symbol AAPL] [--range 1M]

use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value, http_get};

const RANGES: [(&str, &str, &str); 6] = [
    ("1H", "1d", "5m"),
    ("1D", "1d", "15m"),
    ("1M", "1mo", "1d"),
    ("3B", "3mo", "1d"),
    ("1T", "1y", "1wk"),
    ("5T", "5y", "1mo"),
];

#[derive(Clone)]
struct Series {
    symbol: String,
    currency: String,
    price: f64,
    prev_close: f64,
    points: Vec<(f64, f64)>, // (timestamp, close)
    volumes: Vec<f64>,
}

fn fetch_series(symbol: &str, range_idx: usize) -> Result<Series, String> {
    let sym = symbol.trim().to_ascii_uppercase();
    if sym.is_empty() {
        return Err("simbol kosong".into());
    }
    let (_, range, interval) = RANGES[range_idx.min(RANGES.len() - 1)];
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{sym}?range={range}&interval={interval}&includePrePost=false"
    );
    let text = http_get(&url)?;
    let v = parse(&text).map_err(|e| format!("parse JSON {sym} gagal: {e}"))?;
    let result = v
        .get("chart")
        .and_then(|c| c.get("result"))
        .and_then(|r| match r {
            JsonValue::Arr(a) => a.first().cloned(),
            _ => None,
        })
        .ok_or_else(|| format!("data {sym} tidak ditemukan di Yahoo (cek simbol, mis. AAPL / BBCA.JK)"))?;
    let meta = result.get("meta").cloned().unwrap_or(JsonValue::Null);
    let num = |o: &JsonValue, k: &str| o.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0);
    let timestamps: Vec<f64> = match result.get("timestamp") {
        Some(JsonValue::Arr(a)) => a.iter().filter_map(|x| x.as_f64()).collect(),
        _ => Vec::new(),
    };
    let quote0 = result
        .get("indicators")
        .and_then(|i| i.get("quote"))
        .and_then(|q| match q {
            JsonValue::Arr(a) => a.first().cloned(),
            _ => None,
        })
        .unwrap_or(JsonValue::Null);
    let closes: Vec<Option<f64>> = match quote0.get("close") {
        Some(JsonValue::Arr(a)) => a.iter().map(|x| x.as_f64()).collect(),
        _ => Vec::new(),
    };
    let volumes: Vec<f64> = match quote0.get("volume") {
        Some(JsonValue::Arr(a)) => a.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect(),
        _ => Vec::new(),
    };
    let mut points: Vec<(f64, f64)> = Vec::new();
    for (i, c) in closes.iter().enumerate() {
        if let Some(cv) = c {
            let t = timestamps.get(i).copied().unwrap_or(i as f64);
            points.push((t, *cv));
        }
    }
    if points.len() < 2 {
        return Err(format!("data chart {sym} terlalu sedikit ({} titik)", points.len()));
    }
    let prev_close = {
        let a = num(&meta, "chartPreviousClose");
        let b = num(&meta, "previousClose");
        let c = num(&meta, "regularMarketPreviousClose");
        if a > 0.0 { a } else if b > 0.0 { b } else { c }
    };
    Ok(Series {
        symbol: meta.get("symbol").and_then(|x| x.as_str()).unwrap_or(&sym).to_string(),
        currency: meta.get("currency").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        price: num(&meta, "regularMarketPrice"),
        prev_close,
        points,
        volumes,
    })
}

fn fmt_ts(ts: f64) -> String {
    label_ts(ts as i64)
}

fn label_ts(ts: i64) -> String {
    let days = ts.div_euclid(86_400);
    let secs = ts.rem_euclid(86_400);
    let (y, m, d) = tools_shared::ymd_from_days(days);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", secs / 3600, (secs % 3600) / 60)
}

struct ChartApp {
    symbol: String,
    range_idx: usize,
    series: Option<Series>,
    status: String,
}

impl ChartApp {
    fn refresh(&mut self) {
        match fetch_series(&self.symbol, self.range_idx) {
            Ok(s) => {
                self.status = format!(
                    "{} titik data {} ({}) dari Yahoo Finance.",
                    s.points.len(),
                    s.symbol,
                    RANGES[self.range_idx].0
                );
                self.series = Some(s);
            }
            Err(e) => self.status = format!("Gagal memuat: {e}"),
        }
    }
}

impl eframe::App for ChartApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Simbol:");
                ui.add(egui::TextEdit::singleline(&mut self.symbol).desired_width(140.0));
                for (i, (label, _, _)) in RANGES.iter().enumerate() {
                    if ui.selectable_label(self.range_idx == i, *label).clicked() {
                        self.range_idx = i;
                        self.refresh();
                    }
                }
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
            });
            ui.label("Contoh: AAPL, MSFT, BBCA.JK, TLKM.JK — harga bisa tertunda dari Yahoo.");
            ui.label(&self.status);
            if let Some(s) = &self.series {
                let first = s.points.first().map(|p| p.1).unwrap_or(0.0);
                let last = s.points.last().map(|p| p.1).unwrap_or(s.price);
                let chg = if first > 0.0 { (last - first) / first * 100.0 } else { 0.0 };
                let chg_prev = if s.prev_close > 0.0 {
                    (s.price - s.prev_close) / s.prev_close * 100.0
                } else {
                    0.0
                };
                let color = if chg >= 0.0 { egui::Color32::GREEN } else { egui::Color32::from_rgb(230, 90, 90) };
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("{} {}", s.symbol, s.currency)).strong().size(18.0));
                    ui.label(egui::RichText::new(format!("{:.2}", s.price)).strong().size(18.0));
                    ui.label(egui::RichText::new(format!("{chg:+.2}% (periode)")).color(color));
                    ui.label(egui::RichText::new(format!("{chg_prev:+.2}% vs prev close")).color(if chg_prev >= 0.0 { egui::Color32::GREEN } else { egui::Color32::RED }));
                });
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            match &self.series {
                None => {
                    ui.label("Klik Segarkan untuk memuat grafik.");
                }
                Some(s) => {
                    let avail = ui.available_size();
                    let chart_h = (avail.y * 0.72).max(180.0);
                    let (rect, resp) = ui.allocate_exact_size(
                        egui::vec2(avail.x, chart_h),
                        egui::Sense::hover(),
                    );
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(24, 26, 32));
                    let min_v = s.points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
                    let max_v = s.points.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
                    let pad_v = ((max_v - min_v) * 0.08).max(max_v.abs() * 0.001).max(0.01);
                    let lo = min_v - pad_v;
                    let hi = max_v + pad_v;
                    let x_of = |i: usize| -> f32 {
                        rect.left() + 58.0 + (i as f32) / ((s.points.len().saturating_sub(1)).max(1) as f32) * (rect.width() - 76.0)
                    };
                    let y_of = |v: f64| -> f32 {
                        rect.bottom() - 34.0 - (((v - lo) / (hi - lo).max(1e-9)) as f32) * (rect.height() - 52.0)
                    };
                    // grid horizontal + label harga
                    for g in 0..=4 {
                        let v = lo + (hi - lo) * g as f64 / 4.0;
                        let y = y_of(v);
                        painter.line_segment(
                            [egui::pos2(rect.left() + 54.0, y), egui::pos2(rect.right() - 14.0, y)],
                            egui::Stroke::new(1.0, egui::Color32::from_rgb(55, 60, 72)),
                        );
                        painter.text(
                            egui::pos2(rect.left() + 4.0, y),
                            egui::Align2::LEFT_CENTER,
                            format!("{v:.2}"),
                            egui::FontId::monospace(11.0),
                            egui::Color32::LIGHT_GRAY,
                        );
                    }
                    let up = s.points.last().map(|p| p.1).unwrap_or(0.0) >= s.points.first().map(|p| p.1).unwrap_or(0.0);
                    let line_color = if up { egui::Color32::from_rgb(80, 200, 120) } else { egui::Color32::from_rgb(235, 100, 100) };
                    // area terisi
                    let mut poly: Vec<egui::Pos2> = Vec::new();
                    for (i, p) in s.points.iter().enumerate() {
                        poly.push(egui::pos2(x_of(i), y_of(p.1)));
                    }
                    if poly.len() > 2 {
                        let mut filled = poly.clone();
                        filled.push(egui::pos2(x_of(s.points.len() - 1), rect.bottom() - 30.0));
                        filled.push(egui::pos2(x_of(0), rect.bottom() - 30.0));
                        painter.add(egui::Shape::convex_polygon(
                            filled,
                            egui::Color32::from_rgba_unmultiplied(line_color.r(), line_color.g(), line_color.b(), 45),
                            egui::Stroke::NONE,
                        ));
                    }
                    for w in poly.windows(2) {
                        painter.line_segment([w[0], w[1]], egui::Stroke::new(2.0, line_color));
                    }
                    // label waktu awal/akhir
                    if let (Some(f), Some(l)) = (s.points.first(), s.points.last()) {
                        painter.text(egui::pos2(rect.left() + 58.0, rect.bottom() - 12.0), egui::Align2::LEFT_CENTER, fmt_ts(f.0), egui::FontId::monospace(11.0), egui::Color32::GRAY);
                        painter.text(egui::pos2(rect.right() - 14.0, rect.bottom() - 12.0), egui::Align2::RIGHT_CENTER, fmt_ts(l.0), egui::FontId::monospace(11.0), egui::Color32::GRAY);
                    }
                    // kursor terdekat
                    if let Some(hover) = resp.hover_pos() {
                        let mut best_i = 0usize;
                        let mut best_d = f32::MAX;
                        for i in 0..s.points.len() {
                            let d = (x_of(i) - hover.x).abs();
                            if d < best_d {
                                best_d = d;
                                best_i = i;
                            }
                        }
                        let p = s.points[best_i];
                        let c = egui::pos2(x_of(best_i), y_of(p.1));
                        painter.circle_filled(c, 4.0, egui::Color32::WHITE);
                        painter.line_segment(
                            [egui::pos2(x_of(best_i), rect.top() + 10.0), egui::pos2(x_of(best_i), rect.bottom() - 30.0)],
                            egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 90)),
                        );
                        let tip = format!("{} — {:.2} {}", fmt_ts(p.0), p.1, s.currency);
                        let tip_pos = egui::pos2(
                            (c.x + 12.0).min(rect.right() - 230.0),
                            (c.y - 34.0).max(rect.top() + 8.0),
                        );
                        let tip_rect = egui::Rect::from_min_size(tip_pos, egui::vec2(222.0, 24.0));
                        painter.rect_filled(tip_rect, 6.0, egui::Color32::from_rgb(40, 44, 54));
                        painter.text(
                            tip_pos + egui::vec2(8.0, 12.0),
                            egui::Align2::LEFT_CENTER,
                            tip,
                            egui::FontId::monospace(12.0),
                            egui::Color32::WHITE,
                        );
                    }
                    // volume bars
                    let vol_h = 70.0f32;
                    let vol_rect = egui::Rect::from_min_max(
                        egui::pos2(rect.left() + 58.0, rect.bottom() + 8.0),
                        egui::pos2(rect.right() - 14.0, rect.bottom() + 8.0 + vol_h),
                    );
                    if !s.volumes.is_empty() {
                        let max_vol = s.volumes.iter().cloned().fold(0.0f64, f64::max).max(1.0);
                        let bw = (vol_rect.width() / s.points.len().max(1) as f32).max(1.0);
                        for (i, v) in s.volumes.iter().enumerate().take(s.points.len()) {
                            let h = (*v / max_vol) as f32 * vol_h;
                            let x = vol_rect.left() + i as f32 * bw;
                            let r = egui::Rect::from_min_max(
                                egui::pos2(x, vol_rect.bottom() - h),
                                egui::pos2(x + bw * 0.8, vol_rect.bottom()),
                            );
                            painter.rect_filled(r, 0.5, egui::Color32::from_rgba_unmultiplied(120, 160, 220, 160));
                        }
                        painter.text(egui::pos2(vol_rect.left() - 4.0, vol_rect.top()), egui::Align2::RIGHT_CENTER, "vol", egui::FontId::monospace(11.0), egui::Color32::GRAY);
                    }
                    ui.label("Arahkan kursor ke grafik untuk melihat nilai pada titik tersebut.");
                }
            }
        });
    }
}

fn main() {
    let a = args();
    let symbol = flag_value(&a, "--symbol")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "AAPL".into());
    let range_idx = flag_value(&a, "--range")
        .and_then(|r| RANGES.iter().position(|(label, _, _)| label.eq_ignore_ascii_case(&r)))
        .unwrap_or(2);
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("stock-chart-gui — grafik saham interaktif (Yahoo Finance). --smoke [--symbol X] [--range 1D|1M|1T].");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match fetch_series(&symbol, range_idx) {
            Ok(s) => println!(
                "smoke: {} {} titik, harga {:.2} {}, pertama {:.2} terakhir {:.2}",
                s.symbol,
                s.points.len(),
                s.price,
                s.currency,
                s.points.first().map(|p| p.1).unwrap_or(0.0),
                s.points.last().map(|p| p.1).unwrap_or(0.0)
            ),
            Err(e) => println!("smoke: gagal fetch: {e}"),
        }
        return;
    }
    let mut app = ChartApp {
        symbol,
        range_idx,
        series: None,
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1040.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Stock Chart", options, Box::new(move |_cc| Ok(Box::new(app))));
}
