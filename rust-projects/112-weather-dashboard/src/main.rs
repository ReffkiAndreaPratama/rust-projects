//! Weather Dashboard GUI — cuaca & grafik ramalan dari Open-Meteo (HTTPS).
//! Terinspirasi dashboard cuaca modern. Contoh: weather-dashboard [kota]

use std::collections::HashSet;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, http_get};

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn weather_label(code: i64) -> &'static str {
    match code {
        0 => "☀️ Cerah",
        1 | 2 | 3 => "⛅ Berawan",
        45 | 48 => "🌫️ Berkabut",
        51 | 53 | 55 | 56 | 57 => "🌦️ Gerimis",
        61 | 63 | 65 | 66 | 67 => "🌧️ Hujan",
        71 | 73 | 75 | 77 | 85 | 86 => "❄️ Salju",
        80 | 81 | 82 => "🌧️ Hujan deras",
        95 | 96 | 99 => "⛈️ Badai petir",
        _ => "Ser 👀",
    }
}

#[derive(Clone)]
struct WeatherData {
    place: String,
    temp: f64,
    humidity: f64,
    wind: f64,
    code: i64,
    days: Vec<(String, f64, f64, i64)>, // date, min, max, code
}

fn fetch_weather(city: &str) -> Result<WeatherData, String> {
    let geo_url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=id&format=json",
        url_encode(city)
    );
    let geo = parse(&http_get(&geo_url)?).map_err(|e| e.to_string())?;
    let first = match geo.get("results") {
        Some(JsonValue::Arr(items)) if !items.is_empty() => items[0].clone(),
        _ => return Err(format!("Kota '{city}' tidak ditemukan")),
    };
    let lat = first.get("latitude").and_then(|v| v.as_f64()).ok_or("koordinat latitude hilang")?;
    let lon = first.get("longitude").and_then(|v| v.as_f64()).ok_or("koordinat longitude hilang")?;
    let place = format!(
        "{}{}",
        first.get("name").and_then(|v| v.as_str()).unwrap_or(city),
        first
            .get("country")
            .and_then(|v| v.as_str())
            .map(|c| format!(" ({c})"))
            .unwrap_or_default()
    );
    let fc_url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,relative_humidity_2m,wind_speed_10m,weather_code&daily=temperature_2m_max,temperature_2m_min,weather_code&timezone=auto&forecast_days=7"
    );
    let fc = parse(&http_get(&fc_url)?).map_err(|e| e.to_string())?;
    let cur = fc.get("current").cloned().unwrap_or(JsonValue::Null);
    let temp = cur.get("temperature_2m").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let humidity = cur.get("relative_humidity_2m").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let wind = cur.get("wind_speed_10m").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let code = cur.get("weather_code").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64;

    let mut days: Vec<(String, f64, f64, i64)> = Vec::new();
    if let Some(daily) = fc.get("daily") {
        let dates: Vec<String> = match daily.get("time").or_else(|| daily.get("date")) {
            Some(JsonValue::Arr(items)) => items.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect(),
            _ => Vec::new(),
        };
        let nums = |key: &str| -> Vec<f64> {
            match daily.get(key) {
                Some(JsonValue::Arr(items)) => items.iter().filter_map(|x| x.as_f64()).collect(),
                _ => Vec::new(),
            }
        };
        let highs = nums("temperature_2m_max");
        let lows = nums("temperature_2m_min");
        let codes = nums("weather_code");
        for i in 0..dates.len() {
            days.push((
                dates[i].clone(),
                lows.get(i).copied().unwrap_or(0.0),
                highs.get(i).copied().unwrap_or(0.0),
                codes.get(i).copied().unwrap_or(0.0) as i64,
            ));
        }
    }
    Ok(WeatherData {
        place,
        temp,
        humidity,
        wind,
        code,
        days,
    })
}

struct WeatherApp {
    city: String,
    data: Option<WeatherData>,
    status: String,
}

impl WeatherApp {
    fn load(&mut self) {
        match fetch_weather(self.city.trim()) {
            Ok(d) => {
                self.status = format!("Data {} berhasil dimuat.", d.place);
                self.data = Some(d);
            }
            Err(e) => self.status = format!("Gagal memuat cuaca: {e}"),
        }
    }
}

impl eframe::App for WeatherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.city).desired_width(220.0).hint_text("Kota, mis. Jakarta"));
                if ui.button("Muat cuaca").clicked() {
                    self.load();
                }
                ui.label(&self.status);
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let Some(data) = &self.data else {
                ui.label("Klik Muat cuaca untuk mengambil data dari Open-Meteo.");
                return;
            };
            ui.heading(&data.place);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("{:.1}°C", data.temp)).size(36.0).strong());
                ui.label(egui::RichText::new(weather_label(data.code)).size(20.0));
            });
            ui.label(format!(
                "Kelembapan {:.0}% · Angin {:.1} km/h",
                data.humidity, data.wind
            ));
            ui.separator();

            let highs: Vec<[f64; 2]> = data
                .days
                .iter()
                .enumerate()
                .map(|(i, d)| [i as f64, d.2])
                .collect();
            let lows: Vec<[f64; 2]> = data
                .days
                .iter()
                .enumerate()
                .map(|(i, d)| [i as f64, d.1])
                .collect();
            egui_plot::Plot::new("suhu")
                .height(220.0)
                .legend(egui_plot::Legend::default())
                .show(ui, |plot_ui| {
                    plot_ui.line(egui_plot::Line::new(egui_plot::PlotPoints::from(highs)).name("Maksimum"));
                    plot_ui.line(egui_plot::Line::new(egui_plot::PlotPoints::from(lows)).name("Minimum"));
                });

            ui.separator();
            ui.horizontal_wrapped(|ui| {
                for (date, lo, hi, code) in &data.days {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.label(egui::RichText::new(date).strong());
                        ui.label(format!("{lo:.1}° – {hi:.1}°C"));
                        ui.label(weather_label(*code));
                    });
                }
            });
            let _ = HashSet::<i32>::new();
        });
    }
}

fn main() {
    let a = args();
    let city = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| "Jakarta".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("weather-dashboard [kota] — dashboard cuaca GUI (Open-Meteo). --smoke untuk tes ambil data.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match fetch_weather(&city) {
            Ok(d) => println!("smoke: {} {:.1}°C, {} hari ramalan", d.place, d.temp, d.days.len()),
            Err(e) => println!("smoke: gagal fetch: {e}"),
        }
        return;
    }
    let mut app = WeatherApp {
        city,
        data: None,
        status: String::new(),
    };
    app.load();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([860.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Weather Dashboard",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
