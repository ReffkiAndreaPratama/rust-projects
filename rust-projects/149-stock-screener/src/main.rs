//! Stock Screener GUI — pantau harga saham dari Yahoo Finance chart API
//! (tanpa API key; endpoint publik query1.finance.yahoo.com/v8/finance/chart).
//! Contoh: stock-screener [--smoke]   simbol default: AAPL,MSFT,BBCA.JK,...
//! Catatan: harga bisa tertunda; simbol IDX pakai akhiran .JK, AS tanpa akhiran.

use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value, http_get};

#[derive(Clone)]
struct Quote {
    symbol: String,
    currency: String,
    price: f64,
    prev_close: f64,
    day_high: f64,
    day_low: f64,
    volume: f64,
}

fn fetch_one(symbol: &str) -> Result<Quote, String> {
    let sym = symbol.trim().to_ascii_uppercase();
    if sym.is_empty() {
        return Err("simbol kosong".into());
    }
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{sym}?range=5d&interval=1d"
    );
    let text = http_get(&url)?;
    let v = parse(&text).map_err(|e| format!("parse JSON {sym} gagal: {e}"))?;
    let meta = v
        .get("chart")
        .and_then(|c| c.get("result"))
        .and_then(|r| match r {
            JsonValue::Arr(a) => a.first(),
            _ => None,
        })
        .and_then(|r| r.get("meta"))
        .ok_or_else(|| format!("data {sym} tidak ditemukan (cek simbol Yahoo, mis. AAPL / BBCA.JK)"))?;
    let num = |key: &str| meta.get(key).and_then(|x| x.as_f64()).unwrap_or(0.0);
    let price = num("regularMarketPrice");
    if price <= 0.0 {
        return Err(format!("harga {sym} tidak tersedia"));
    }
    let prev_close = {
        let a = num("chartPreviousClose");
        let b = num("previousClose");
        let c = num("regularMarketPreviousClose");
        if a > 0.0 {
            a
        } else if b > 0.0 {
            b
        } else {
            c
        }
    };
    Ok(Quote {
        symbol: meta
            .get("symbol")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string())
            .unwrap_or(sym),
        currency: meta
            .get("currency")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        price,
        prev_close,
        day_high: num("regularMarketDayHigh"),
        day_low: num("regularMarketDayLow"),
        volume: num("regularMarketVolume"),
    })
}

fn fetch_quotes(symbols: &str) -> Result<Vec<Quote>, String> {
    let mut out: Vec<Quote> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    for sym in symbols.split(',') {
        let sym = sym.trim();
        if sym.is_empty() {
            continue;
        }
        match fetch_one(sym) {
            Ok(q) => out.push(q),
            Err(e) => errors.push(format!("{sym}: {e}")),
        }
    }
    if out.is_empty() {
        let detail = if errors.is_empty() {
            "tidak ada simbol".to_string()
        } else {
            errors.join("; ")
        };
        return Err(format!("tidak ada data dari Yahoo Finance ({detail})"));
    }
    Ok(out)
}

struct StockApp {
    symbols: String,
    quotes: Vec<Quote>,
    status: String,
}

impl StockApp {
    fn refresh(&mut self) {
        match fetch_quotes(self.symbols.trim()) {
            Ok(q) => {
                self.status = format!("{} saham dimuat dari Yahoo Finance.", q.len());
                self.quotes = q;
            }
            Err(e) => self.status = format!("Gagal memuat: {e}"),
        }
    }
}

impl eframe::App for StockApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Simbol (pisah koma):");
                ui.add(egui::TextEdit::singleline(&mut self.symbols).desired_width(520.0));
                if ui.button("↻ Segarkan harga").clicked() {
                    self.refresh();
                }
            });
            ui.label("Contoh: AAPL, MSFT, BBCA.JK, TLKM.JK, GOTO.JK — harga dari Yahoo Finance (bisa tertunda).");
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("quotes").striped(true).show(ui, |ui| {
                    for h in ["Simbol", "Mata uang", "Harga kini", "Prev close", "Δ vs Prev", "High hari ini", "Low hari ini", "Volume"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for q in self.quotes.clone() {
                        let chg = if q.prev_close > 0.0 {
                            (q.price - q.prev_close) / q.prev_close * 100.0
                        } else {
                            0.0
                        };
                        let color = if chg >= 0.0 { egui::Color32::GREEN } else { egui::Color32::RED };
                        ui.label(egui::RichText::new(&q.symbol).strong());
                        ui.label(&q.currency);
                        ui.label(format!("{:.2}", q.price));
                        ui.label(format!("{:.2}", q.prev_close));
                        ui.label(egui::RichText::new(format!("{chg:+.2}%")).color(color));
                        ui.label(format!("{:.2}", q.day_high));
                        ui.label(format!("{:.2}", q.day_low));
                        ui.label(format!("{:.0}", q.volume));
                        ui.end_row();
                    }
                });
                if self.quotes.is_empty() {
                    ui.label("Klik Segarkan harga untuk memuat data.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let symbols = flag_value(&a, "--symbols")
        .unwrap_or_else(|| "AAPL,MSFT,BBCA.JK,TLKM.JK,GOTO.JK".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("stock-screener — pantau saham via Yahoo Finance chart API (tanpa API key). --smoke untuk tes ambil harga.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match fetch_quotes(&symbols) {
            Ok(q) => {
                println!("smoke: {} saham dimuat", q.len());
                if let Some(first) = q.first() {
                    println!(
                        "  {} {} price {:.2} prev {:.2} {}",
                        first.symbol, first.currency, first.price, first.prev_close, first.volume
                    );
                }
            }
            Err(e) => println!("smoke: gagal fetch: {e}"),
        }
        return;
    }
    let mut app = StockApp {
        symbols,
        quotes: Vec::new(),
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 620.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Stock Screener",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
