//! Currency Converter GUI — konversi mata uang memakai Frankfurter API
//! (api.frankfurter.app, data ECB, tanpa kunci). Contoh: currency-converter-gui [--smoke]

use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, has_flag, http_get};

const CURRENCIES: [(&str, &str); 23] = [
    ("IDR", "Rupiah Indonesia"),
    ("USD", "Dolar AS"),
    ("EUR", "Euro"),
    ("SGD", "Dolar Singapura"),
    ("MYR", "Ringgit Malaysia"),
    ("JPY", "Yen Jepang"),
    ("GBP", "Pound Inggris"),
    ("AUD", "Dolar Australia"),
    ("CNY", "Yuan Tiongkok"),
    ("KRW", "Won Korea"),
    ("INR", "Rupiah India"),
    ("THB", "Baht Thailand"),
    ("PHP", "Peso Filipina"),
    ("VND", "Dong Vietnam"),
    ("CHF", "Franc Swiss"),
    ("CAD", "Dolar Kanada"),
    ("NZD", "Dolar Selandia Baru"),
    ("HKD", "Dolar Hong Kong"),
    ("TWD", "Dolar Taiwan"),
    ("SAR", "Riyal Saudi"),
    ("AED", "Dirham UEA"),
    ("QAR", "Riyal Qatar"),
    ("TRY", "Lira Turki"),
];

#[derive(Clone)]
struct Conversion {
    amount: f64,
    from: String,
    to: String,
    result: f64,
    rate: f64,
    date: String,
}

fn convert(amount: f64, from: &str, to: &str) -> Result<Conversion, String> {
    if amount <= 0.0 {
        return Err("jumlah harus > 0".into());
    }
    if from == to {
        return Ok(Conversion {
            amount,
            from: from.to_string(),
            to: to.to_string(),
            result: amount,
            rate: 1.0,
            date: "-".into(),
        });
    }
    let url = format!(
        "https://api.frankfurter.app/latest?amount={amount}&from={from}&to={to}"
    );
    let body = http_get(&url)?;
    let v = parse(&body).map_err(|e| format!("respons bukan JSON: {e}"))?;
    let date = v.get("date").and_then(|x| x.as_str()).unwrap_or("-").to_string();
    let result = v
        .get("rates")
        .and_then(|r| r.get(to))
        .and_then(|x| x.as_f64())
        .ok_or_else(|| format!("kurs {to} tidak ada di respons"))?;
    Ok(Conversion {
        amount,
        from: from.to_string(),
        to: to.to_string(),
        result,
        rate: result / amount,
        date,
    })
}

fn fmt_money(v: f64) -> String {
    if v >= 1000.0 {
        format!("{v:.2}")
    } else {
        format!("{v:.4}")
    }
}

struct CurrencyApp {
    amount: String,
    from_idx: usize,
    to_idx: usize,
    last: Option<Conversion>,
    status: String,
}

impl CurrencyApp {
    fn do_convert(&mut self) {
        let amount: f64 = self.amount.trim().parse().unwrap_or(0.0);
        let from = CURRENCIES[self.from_idx].0;
        let to = CURRENCIES[self.to_idx].0;
        match convert(amount, from, to) {
            Ok(c) => {
                self.status = format!(
                    "{} {} = {} {} (kurs {} · {})",
                    c.amount, c.from, fmt_money(c.result), c.to, c.rate, c.date
                );
                self.last = Some(c);
            }
            Err(e) => self.status = format!("Konversi gagal: {e}"),
        }
    }
}

impl eframe::App for CurrencyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let _ = ctx;
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("💱 Currency Converter");
            ui.label("Sumber kurs: Frankfurter API (Bank Sentral Eropa), diperbarui harian kerja.");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.amount).desired_width(180.0).hint_text("100000"));
                egui::ComboBox::from_label("dari").selected_text(CURRENCIES[self.from_idx].0).show_ui(ui, |ui| {
                    for (i, (code, name)) in CURRENCIES.iter().enumerate() {
                        if *code == "INR2" {
                            continue;
                        }
                        ui.selectable_value(&mut self.from_idx, i, format!("{code} — {name}"));
                    }
                });
                if ui.button("⇄").clicked() {
                    std::mem::swap(&mut self.from_idx, &mut self.to_idx);
                }
                egui::ComboBox::from_label("ke").selected_text(CURRENCIES[self.to_idx].0).show_ui(ui, |ui| {
                    for (i, (code, name)) in CURRENCIES.iter().enumerate() {
                        if *code == "INR2" {
                            continue;
                        }
                        ui.selectable_value(&mut self.to_idx, i, format!("{code} — {name}"));
                    }
                });
                if ui.button("🔄 Konversi").clicked() {
                    self.do_convert();
                }
            });
            ui.label(&self.status);
            if let Some(c) = &self.last {
                ui.separator();
                ui.label(egui::RichText::new(format!("{} {} = {} {}", c.amount, c.from, fmt_money(c.result), c.to)).size(22.0).strong());
                ui.label(format!("Kurs 1 {} = {} {}", c.from, fmt_money(c.rate), c.to));
                ui.label(format!("Tanggal kurs: {}", c.date));
            }
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("currency-converter-gui — konversi mata uang via Frankfurter API. --smoke tes 1 USD->IDR.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match convert(1.0, "USD", "IDR") {
            Ok(c) => println!(
                "smoke: {} {} = {} {} (tanggal {})",
                c.amount, c.from, c.result, c.to, c.date
            ),
            Err(e) => println!("smoke: gagal: {e}"),
        }
        return;
    }
    let app = CurrencyApp {
        amount: "100000".into(),
        from_idx: 0,
        to_idx: 1,
        last: None,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([860.0, 520.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Currency Converter", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_currency() {
        let c = convert(50.0, "IDR", "IDR").unwrap();
        assert_eq!(c.result, 50.0);
        assert_eq!(c.rate, 1.0);
    }
}
