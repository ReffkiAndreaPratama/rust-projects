//! Crypto Dashboard GUI — harga 12 aset teratas (CoinGecko, HTTPS) + grafik historis.
//! Contoh: crypto-dashboard [--smoke]

use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, http_get};

#[derive(Clone)]
struct Coin {
    id: String,
    name: String,
    symbol: String,
    rank: i64,
    price: f64,
    change24: f64,
    market_cap: f64,
    sparkline: Vec<f64>,
}

fn parse_num(v: &JsonValue) -> f64 {
    match v {
        JsonValue::Str(s) => s.parse().unwrap_or(0.0),
        JsonValue::Num(n) => *n,
        _ => 0.0,
    }
}

fn fetch_coins() -> Result<Vec<Coin>, String> {
    let url = "https://api.coingecko.com/api/v3/coins/markets?vs_currency=usd&order=market_cap_desc&per_page=12&page=1&sparkline=true&price_change_percentage=24h";
    let text = http_get(url)?;
    let v = parse(&text).map_err(|e| e.to_string())?;
    let arr = match &v {
        JsonValue::Arr(items) => items.clone(),
        _ => match v.get("data") {
            Some(JsonValue::Arr(items)) => items.clone(),
            _ => return Err("format respons CoinGecko tidak dikenal".into()),
        },
    };
    Ok(arr
        .iter()
        .map(|it| Coin {
            id: it.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            name: it.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            symbol: it.get("symbol").and_then(|x| x.as_str()).unwrap_or("").to_ascii_uppercase(),
            rank: it.get("market_cap_rank").map(parse_num).unwrap_or(0.0) as i64,
            price: it.get("current_price").map(parse_num).unwrap_or(0.0),
            change24: it.get("price_change_percentage_24h").map(parse_num).unwrap_or(0.0),
            market_cap: it.get("market_cap").map(parse_num).unwrap_or(0.0),
            sparkline: match it.get("sparkline_in_7d").and_then(|s| s.get("price")) {
                Some(JsonValue::Arr(a)) => a.iter().filter_map(|x| x.as_f64()).collect(),
                _ => Vec::new(),
            },
        })
        .collect())
}

fn history_points(coin: &Coin) -> Vec<[f64; 2]> {
    // sparkline CoinGecko: harga per jam selama 7 hari (168 titik)
    coin.sparkline
        .iter()
        .enumerate()
        .map(|(i, p)| [i as f64, *p])
        .collect()
}

fn fmt_money(n: f64) -> String {
    if n >= 1e12 {
        format!("${:.2}T", n / 1e12)
    } else if n >= 1e9 {
        format!("${:.2}B", n / 1e9)
    } else if n >= 1e6 {
        format!("${:.1}M", n / 1e6)
    } else if n >= 1.0 {
        format!("${n:.2}")
    } else {
        format!("${n:.4}")
    }
}

struct CryptoApp {
    coins: Vec<Coin>,
    selected: Option<usize>,
    history: Vec<[f64; 2]>,
    history_label: String,
    status: String,
}

impl CryptoApp {
    fn refresh(&mut self) {
        match fetch_coins() {
            Ok(coins) => {
                self.coins = coins;
                self.status = format!("{} aset dimuat (CoinGecko).", self.coins.len());
                if let Some(sel) = self.selected {
                    if sel < self.coins.len() {
                        let coin = self.coins[sel].clone();
                        self.history = history_points(&coin);
                        self.history_label = coin.symbol.clone();
                    }
                }
            }
            Err(e) => self.status = format!("Gagal memuat data: {e}"),
        }
    }
}

impl eframe::App for CryptoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Crypto Dashboard");
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
                ui.label(&self.status);
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut clicked: Option<usize> = None;
            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                egui::Grid::new("coins").striped(true).show(ui, |ui| {
                    for h in ["#", "Aset", "Harga", "24j %", "Market cap", ""] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for (i, c) in self.coins.clone().iter().enumerate() {
                        let change_color = if c.change24 >= 0.0 {
                            egui::Color32::GREEN
                        } else {
                            egui::Color32::RED
                        };
                        ui.label(c.rank.to_string());
                        if ui.button(format!("{} {}", c.symbol, c.name)).clicked() {
                            clicked = Some(i);
                        }
                        ui.label(fmt_money(c.price));
                        ui.label(egui::RichText::new(format!("{:+.2}%", c.change24)).color(change_color));
                        ui.label(fmt_money(c.market_cap));
                        ui.label(if self.selected == Some(i) { "▶" } else { "" });
                        ui.end_row();
                    }
                });
                if self.coins.is_empty() {
                    ui.label("Klik Segarkan untuk memuat data dari CoinGecko.");
                }
            });
            if let Some(i) = clicked {
                self.selected = Some(i);
                let coin = self.coins[i].clone();
                self.history = history_points(&coin);
                self.history_label = coin.symbol.clone();
            }
            ui.separator();
            ui.heading(format!("Grafik 7 hari (per jam): {}", self.history_label));
            if self.history.is_empty() {
                ui.label("Pilih aset untuk melihat grafik historisnya.");
            } else {
                let points: Vec<[f64; 2]> = self.history.clone();
                egui_plot::Plot::new("hist")
                    .height(260.0)
                    .legend(egui_plot::Legend::default())
                    .show(ui, |plot_ui| {
                        plot_ui.line(
                            egui_plot::Line::new(egui_plot::PlotPoints::from(points))
                                .name(&self.history_label),
                        );
                    });
            }
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("crypto-dashboard — harga aset kripto (CoinGecko) + grafik. --smoke untuk tes ambil data.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match fetch_coins() {
            Ok(coins) => {
                println!("smoke: {} aset dimuat", coins.len());
                if let Some(first) = coins.first() {
                    println!("  #{} {} {} pada {}", first.rank, first.symbol, first.name, fmt_money(first.price));
                }
            }
            Err(e) => println!("smoke: gagal fetch CoinGecko: {e}"),
        }
        return;
    }
    let mut app = CryptoApp {
        coins: Vec::new(),
        selected: None,
        history: Vec::new(),
        history_label: String::new(),
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Crypto Dashboard",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
