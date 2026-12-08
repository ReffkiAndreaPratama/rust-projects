//! Dividend Tracker GUI — portofolio dividen: jumlah lembar, harga rata-rata beli,
//! dividen per lembar setahun. Hitung modal tertanam, estimasi income tahunan,
//! dan yield on cost. Data di `dividends.txt` (ticker \t lembar \t avg_cost \t div_per_lembar).
//! Contoh: dividend-tracker-gui [--smoke]

use std::fs;
use std::path::Path;
use tools_shared::{args, flag_value, has_flag};

#[derive(Clone)]
struct Position {
    ticker: String,
    shares: f64,
    avg_cost: f64,
    div_per_share: f64, // setahun
}

fn fmt_rp(v: f64) -> String {
    let neg = v < 0.0;
    let mut digits = format!("{}", v.abs().round() as u64);
    let mut grouped = String::new();
    while digits.len() > 3 {
        let cut = digits.len() - 3;
        grouped = format!(".{}{}", &digits[cut..], grouped);
        digits.truncate(cut);
    }
    grouped = format!("{digits}{grouped}");
    if neg { format!("-Rp{grouped}") } else { format!("Rp{grouped}") }
}

fn invested(p: &Position) -> f64 {
    p.shares * p.avg_cost
}

fn annual_income(p: &Position) -> f64 {
    p.shares * p.div_per_share
}

fn yield_on_cost(p: &Position) -> f64 {
    if p.avg_cost <= 0.0 {
        0.0
    } else {
        p.div_per_share / p.avg_cost * 100.0
    }
}

fn load_positions(path: &Path) -> Vec<Position> {
    let mut out: Vec<Position> = Vec::new();
    if let Ok(text) = fs::read_to_string(path) {
        for line in text.lines() {
            let p: Vec<&str> = line.split('\t').collect();
            if p.len() >= 4 {
                out.push(Position {
                    ticker: p[0].trim().to_ascii_uppercase(),
                    shares: p[1].trim().parse().unwrap_or(0.0),
                    avg_cost: p[2].trim().parse().unwrap_or(0.0),
                    div_per_share: p[3].trim().parse().unwrap_or(0.0),
                });
            }
        }
    }
    out
}

fn save_positions(path: &Path, positions: &[Position]) -> Result<(), String> {
    let mut text = String::new();
    for p in positions {
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            p.ticker, p.shares as i64, p.avg_cost as i64, p.div_per_share as i64
        ));
    }
    fs::write(path, text).map_err(|e| format!("gagal menyimpan {}: {e}", path.display()))
}

struct DividendApp {
    file: String,
    positions: Vec<Position>,
    selected: Option<usize>,
    form_ticker: String,
    form_shares: String,
    form_cost: String,
    form_div: String,
    status: String,
}

impl DividendApp {
    fn persist(&mut self) {
        if let Err(e) = save_positions(Path::new(&self.file), &self.positions) {
            self.status = e;
        }
    }
}

impl eframe::App for DividendApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let total_invested: f64 = self.positions.iter().map(invested).sum();
        let total_income: f64 = self.positions.iter().map(annual_income).sum();
        let blended_yield = if total_invested > 0.0 { total_income / total_invested * 100.0 } else { 0.0 };
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("💸 Dividend Tracker");
                ui.label(format!(
                    "Modal {} · estimasi dividen {}/tahun ({:.2}%) · ≈{}/bulan",
                    fmt_rp(total_invested),
                    fmt_rp(total_income),
                    blended_yield,
                    fmt_rp(total_income / 12.0)
                ));
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.form_ticker).desired_width(110.0).hint_text("BBCA"));
                ui.add(egui::TextEdit::singleline(&mut self.form_shares).desired_width(120.0).hint_text("Lembar"));
                ui.add(egui::TextEdit::singleline(&mut self.form_cost).desired_width(150.0).hint_text("Avg cost/lembar Rp"));
                ui.add(egui::TextEdit::singleline(&mut self.form_div).desired_width(170.0).hint_text("Dividen/lembar/tahun Rp"));
                if ui.button("➕ Tambah posisi").clicked() {
                    let shares: f64 = self.form_shares.trim().parse().unwrap_or(0.0);
                    let cost: f64 = self.form_cost.trim().parse().unwrap_or(0.0);
                    let div: f64 = self.form_div.trim().parse().unwrap_or(0.0);
                    if self.form_ticker.trim().is_empty() || shares <= 0.0 || cost <= 0.0 {
                        self.status = "Ticker, lembar, dan avg cost wajib valid.".into();
                    } else {
                        self.positions.push(Position {
                            ticker: self.form_ticker.trim().to_ascii_uppercase(),
                            shares,
                            avg_cost: cost,
                            div_per_share: div,
                        });
                        self.form_ticker.clear();
                        self.form_shares.clear();
                        self.form_cost.clear();
                        self.form_div.clear();
                        self.persist();
                        self.status = "Posisi ditambahkan.".into();
                    }
                }
                if ui.button("🗑 Hapus terpilih").clicked() {
                    if let Some(i) = self.selected {
                        if i < self.positions.len() {
                            let removed = self.positions.remove(i);
                            self.persist();
                            self.selected = None;
                            self.status = format!("Posisi {} dihapus.", removed.ticker);
                        }
                    }
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("positions").striped(true).show(ui, |ui| {
                    for h in ["Ticker", "Lembar", "Avg cost", "Div/lembar/thn", "Yield on cost", "Income/thn"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for (i, p) in self.positions.clone().iter().enumerate() {
                        let selected = self.selected == Some(i);
                        if ui.selectable_label(selected, egui::RichText::new(&p.ticker).strong()).clicked() {
                            self.selected = Some(i);
                        }
                        ui.label(format!("{}", p.shares as i64));
                        ui.label(fmt_rp(p.avg_cost));
                        ui.label(fmt_rp(p.div_per_share));
                        ui.label(format!("{:.2}%", yield_on_cost(p)));
                        ui.label(fmt_rp(annual_income(p)));
                        ui.end_row();
                    }
                });
                if self.positions.is_empty() {
                    ui.label("Belum ada posisi. Tambah saham dividen pertamamu lewat formulir di atas.");
                }
                ui.separator();
                ui.label("Estimasi kasar: dividen diasumsikan tetap per lembar setahun; harga pasar tidak dilacak di sini.");
            });
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "dividends.txt".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("dividend-tracker-gui [--file DATA] — pantau income dividen & yield on cost. --smoke tes hitung.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let sample = Position {
            ticker: "BBCA".into(),
            shares: 1000.0,
            avg_cost: 8000.0,
            div_per_share: 400.0,
        };
        let tmp = std::env::temp_dir().join("batch10-dividend-smoke.txt");
        match save_positions(&tmp, std::slice::from_ref(&sample)) {
            Ok(()) => {
                let loaded = load_positions(&tmp);
                let p = &loaded[0];
                println!(
                    "smoke: {} modal {} income {}/thn yield {:.2}%",
                    p.ticker,
                    fmt_rp(invested(p)),
                    fmt_rp(annual_income(p)),
                    yield_on_cost(p)
                );
                let _ = fs::remove_file(&tmp);
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let app = DividendApp {
        positions: load_positions(Path::new(&file)),
        file,
        selected: None,
        form_ticker: String::new(),
        form_shares: String::new(),
        form_cost: String::new(),
        form_div: String::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1080.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Dividend Tracker", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yield_math() {
        let p = Position {
            ticker: "X".into(),
            shares: 100.0,
            avg_cost: 1000.0,
            div_per_share: 50.0,
        };
        assert_eq!(invested(&p), 100_000.0);
        assert_eq!(annual_income(&p), 5000.0);
        assert!((yield_on_cost(&p) - 5.0).abs() < 1e-9);
    }
}
