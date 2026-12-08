//! Portfolio Tracker GUI — pantau nilai portofolio & keuntungan per aset.
//! Data JSON lokal: [{symbol,name,shares,avg_price,current_price}]
//! Contoh: portfolio-tracker [portfolio.json]

use std::fs;
use std::path::Path;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value};

#[derive(Clone)]
struct Holding {
    symbol: String,
    name: String,
    shares: f64,
    avg_price: f64,
    current_price: f64,
}

fn load_holdings(file: &str) -> Vec<Holding> {
    match fs::read_to_string(file) {
        Ok(text) => match parse(&text) {
            Ok(JsonValue::Arr(items)) => items
                .iter()
                .map(|it| Holding {
                    symbol: it.get("symbol").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    name: it.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    shares: it.get("shares").and_then(|v| v.as_f64()).unwrap_or(0.0),
                    avg_price: it.get("avg_price").and_then(|v| v.as_f64()).unwrap_or(0.0),
                    current_price: it.get("current_price").and_then(|v| v.as_f64()).unwrap_or(0.0),
                })
                .collect(),
            _ => Vec::new(),
        },
        Err(_) => Vec::new(),
    }
}

fn save_holdings(file: &str, holdings: &[Holding]) {
    let arr = JsonValue::Arr(
        holdings
            .iter()
            .map(|h| {
                JsonValue::Obj(vec![
                    ("symbol".into(), JsonValue::Str(h.symbol.clone())),
                    ("name".into(), JsonValue::Str(h.name.clone())),
                    ("shares".into(), JsonValue::Num(h.shares)),
                    ("avg_price".into(), JsonValue::Num(h.avg_price)),
                    ("current_price".into(), JsonValue::Num(h.current_price)),
                ])
            })
            .collect(),
    );
    let _ = fs::write(file, arr.to_pretty(0));
}

fn rupiah(n: f64) -> String {
    let sign = if n < 0.0 { "-" } else { "" };
    let v = n.abs().round() as i64;
    let digits = v.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    format!("Rp{sign}{out}")
}

struct PortfolioApp {
    file: String,
    holdings: Vec<Holding>,
    f_symbol: String,
    f_name: String,
    f_shares: String,
    f_avg: String,
    f_current: String,
    status: String,
}

impl PortfolioApp {
    fn add_from_form(&mut self) {
        let parse_f = |s: &str| s.trim().replace('.', "").replace(',', ".").parse::<f64>().ok();
        let (Some(shares), Some(avg), Some(cur)) = (
            parse_f(&self.f_shares),
            parse_f(&self.f_avg),
            parse_f(&self.f_current),
        ) else {
            self.status = "Angka shares/avg/current tidak valid.".into();
            return;
        };
        if self.f_symbol.trim().is_empty() {
            self.status = "Simbol wajib diisi.".into();
            return;
        }
        self.holdings.push(Holding {
            symbol: self.f_symbol.trim().to_ascii_uppercase(),
            name: self.f_name.trim().to_string(),
            shares,
            avg_price: avg,
            current_price: cur,
        });
        save_holdings(&self.file, &self.holdings);
        self.status = "Aset ditambahkan & disimpan.".into();
        self.f_symbol.clear();
        self.f_name.clear();
        self.f_shares.clear();
        self.f_avg.clear();
        self.f_current.clear();
    }
}

impl eframe::App for PortfolioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let total_cost: f64 = self.holdings.iter().map(|h| h.shares * h.avg_price).sum();
        let total_value: f64 = self.holdings.iter().map(|h| h.shares * h.current_price).sum();
        let gain = total_value - total_cost;
        let gain_pct = if total_cost > 0.0 { gain / total_cost * 100.0 } else { 0.0 };

        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Portfolio Tracker");
                ui.label(format!("file: {}", self.file));
            });
            ui.label(egui::RichText::new(format!(
                "Nilai {} · Modal {} · Untung/Rugi {} ({gain_pct:+.2}%)",
                rupiah(total_value),
                rupiah(total_cost),
                rupiah(gain)
            ))
            .strong());
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("holdings").striped(true).show(ui, |ui| {
                    for h in ["Simbol", "Nama", "Shares", "Harga avg", "Harga kini", "Nilai", "Untung/Rugi", ""] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    let mut delete_idx: Option<usize> = None;
                    let snapshot = self.holdings.clone();
                    for (i, h) in snapshot.iter().enumerate() {
                        ui.label(&h.symbol);
                        ui.label(&h.name);
                        ui.label(format!("{:.2}", h.shares));
                        ui.label(rupiah(h.avg_price));
                        // edit harga kini langsung di tabel
                        let mut cur = self.holdings[i].current_price;
                        if ui.add(egui::DragValue::new(&mut cur).speed(100.0)).changed() {
                            self.holdings[i].current_price = cur;
                            save_holdings(&self.file, &self.holdings);
                        }
                        let value = h.shares * h.current_price;
                        let pnl = (h.current_price - h.avg_price) * h.shares;
                        ui.label(rupiah(value));
                        ui.label(
                            egui::RichText::new(rupiah(pnl))
                                .color(if pnl >= 0.0 { egui::Color32::GREEN } else { egui::Color32::RED }),
                        );
                        if ui.small_button("🗑").clicked() {
                            delete_idx = Some(i);
                        }
                        ui.end_row();
                    }
                    if let Some(i) = delete_idx {
                        if i < self.holdings.len() {
                            self.holdings.remove(i);
                            save_holdings(&self.file, &self.holdings);
                        }
                    }
                });
                if self.holdings.is_empty() {
                    ui.label("Belum ada aset. Tambah lewat formulir di bawah.");
                }
            });
            ui.separator();
            ui.heading("Tambah aset");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.f_symbol).desired_width(80.0).hint_text("simbol"));
                ui.add(egui::TextEdit::singleline(&mut self.f_name).desired_width(150.0).hint_text("nama"));
                ui.add(egui::TextEdit::singleline(&mut self.f_shares).desired_width(90.0).hint_text("shares"));
                ui.add(egui::TextEdit::singleline(&mut self.f_avg).desired_width(110.0).hint_text("harga avg"));
                ui.add(egui::TextEdit::singleline(&mut self.f_current).desired_width(110.0).hint_text("harga kini"));
                if ui.button("＋ Tambah").clicked() {
                    self.add_from_form();
                }
            });
        });
    }
}

fn sample_holdings() -> Vec<Holding> {
    vec![
        Holding { symbol: "BBCA".into(), name: "Bank Central Asia (contoh)".into(), shares: 100.0, avg_price: 8500.0, current_price: 9200.0 },
        Holding { symbol: "TLKM".into(), name: "Telkom Indonesia (contoh)".into(), shares: 500.0, avg_price: 3200.0, current_price: 2950.0 },
    ]
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "portfolio.json".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("portfolio-tracker [portfolio.json] — pantau portofolio GUI. --smoke untuk tes.");
        return;
    }
    let mut holdings = load_holdings(&file);
    if a.iter().any(|x| x == "--smoke") {
        if holdings.is_empty() {
            holdings = sample_holdings();
        }
        let value: f64 = holdings.iter().map(|h| h.shares * h.current_price).sum();
        println!("smoke: {} aset, nilai {}", holdings.len(), rupiah(value));
        return;
    }
    if holdings.is_empty() && !Path::new(&file).exists() {
        holdings = sample_holdings();
    }
    let app = PortfolioApp {
        file,
        holdings,
        f_symbol: String::new(),
        f_name: String::new(),
        f_shares: String::new(),
        f_avg: String::new(),
        f_current: String::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 620.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Portfolio Tracker",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
