//! Weather CLI — cuaca kota & ramalan harian dari Open-Meteo (tanpa API key).
//! Contoh: weather-cli Jakarta
//!         weather-cli Tokyo --days 7 --imperial

use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value, has_flag, http_get};

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn weather_label(code: i64) -> &'static str {
    match code {
        0 => "cerah",
        1 | 2 | 3 => "berawan",
        45 | 48 => "berkabut",
        51 | 53 | 55 | 56 | 57 => "gerimis",
        61 | 63 | 65 | 66 | 67 => "hujan",
        71 | 73 | 75 | 77 => "salju",
        80 | 81 | 82 => "hujan deras",
        85 | 86 => "salju",
        95 | 96 | 99 => "badai petir",
        _ => "tidak diketahui",
    }
}

fn fmt_temp(c: f64, imperial: bool) -> String {
    if imperial {
        format!("{:.1}°F", c * 9.0 / 5.0 + 32.0)
    } else {
        format!("{c:.1}°C")
    }
}

fn arr_nums(v: &JsonValue, key: &str) -> Vec<f64> {
    match v.get(key) {
        Some(JsonValue::Arr(items)) => items.iter().filter_map(|x| x.as_f64()).collect(),
        _ => vec![],
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("weather-cli [kota...] [--days N] [--imperial] — cuaca dari Open-Meteo (gratis, tanpa key)");
        return;
    }
    let imperial = has_flag(&a, "--imperial");
    let days: usize = flag_value(&a, "--days")
        .and_then(|v| v.parse().ok())
        .unwrap_or(5)
        .clamp(1, 16);
    let mut city_words: Vec<String> = Vec::new();
    let mut skip = false;
    for w in &a {
        if skip {
            skip = false;
            continue;
        }
        if w == "--days" {
            skip = true;
            continue;
        }
        if !w.starts_with('-') {
            city_words.push(w.clone());
        }
    }
    let city = if city_words.is_empty() {
        "Jakarta".to_string()
    } else {
        city_words.join(" ")
    };

    let geo_url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=id&format=json",
        url_encode(&city)
    );
    let geo_text = match http_get(&geo_url) {
        Ok(t) => t,
        Err(e) => {
            println!("Gagal mengambil data geocoding: {e}");
            return;
        }
    };
    let geo = match parse(&geo_text) {
        Ok(v) => v,
        Err(e) => {
            println!("Respons geocoding tidak valid: {e}");
            return;
        }
    };
    let first = match geo.get("results") {
        Some(JsonValue::Arr(items)) if !items.is_empty() => items[0].clone(),
        _ => {
            println!("Kota '{city}' tidak ditemukan.");
            return;
        }
    };
    let (Some(lat), Some(lon)) = (first.get("latitude").and_then(|v| v.as_f64()), first.get("longitude").and_then(|v| v.as_f64())) else {
        println!("Data koordinat kota tidak lengkap.");
        return;
    };
    let place = first.get("name").and_then(|v| v.as_str()).unwrap_or(&city);
    let country = first.get("country").and_then(|v| v.as_str()).unwrap_or("");
    let admin = first.get("admin1").and_then(|v| v.as_str()).unwrap_or("");

    let fc_url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,relative_humidity_2m,wind_speed_10m,weather_code&daily=temperature_2m_max,temperature_2m_min,weather_code&timezone=auto&forecast_days={days}"
    );
    let fc_text = match http_get(&fc_url) {
        Ok(t) => t,
        Err(e) => {
            println!("Gagal mengambil ramalan: {e}");
            return;
        }
    };
    let fc = match parse(&fc_text) {
        Ok(v) => v,
        Err(e) => {
            println!("Respons ramalan tidak valid: {e}");
            return;
        }
    };

    println!("Cuaca untuk {place}{} ({}):", if admin.is_empty() { String::new() } else { format!(", {admin}") }, country);
    if let Some(cur) = fc.get("current") {
        let temp = cur.get("temperature_2m").and_then(|v| v.as_f64());
        let hum = cur.get("relative_humidity_2m").and_then(|v| v.as_f64());
        let wind = cur.get("wind_speed_10m").and_then(|v| v.as_f64());
        let code = cur.get("weather_code").and_then(|v| v.as_f64()).unwrap_or(-1.0) as i64;
        match temp {
            Some(t) => println!(
                "  Sekarang: {} {}, kelembapan {}, angin {}{}",
                fmt_temp(t, imperial),
                weather_label(code),
                hum.map(|h| format!("{h:.0}%")).unwrap_or_else(|| "-".into()),
                wind.map(|w| if imperial { format!("{:.1} mph", w * 0.621371) } else { format!("{w:.1} km/h") }).unwrap_or_default(),
                ""
            ),
            None => println!("  Data saat ini tidak tersedia."),
        }
    }

    if let Some(daily) = fc.get("daily") {
        let dates: Vec<String> = match daily.get("time").or_else(|| daily.get("date")) {
            Some(JsonValue::Arr(items)) => items
                .iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect(),
            _ => vec![],
        };
        let highs = arr_nums(daily, "temperature_2m_max");
        let lows = arr_nums(daily, "temperature_2m_min");
        let codes = arr_nums(daily, "weather_code");
        if !dates.is_empty() {
            println!("\nRamalan harian:");
            for i in 0..dates.len() {
                let hi = highs.get(i).copied();
                let lo = lows.get(i).copied();
                let code = codes.get(i).copied().unwrap_or(-1.0) as i64;
                match (lo, hi) {
                    (Some(lo), Some(hi)) => println!(
                        "  {}  {} s/d {}  {}",
                        dates[i],
                        fmt_temp(lo, imperial),
                        fmt_temp(hi, imperial),
                        weather_label(code)
                    ),
                    _ => println!("  {}  {}", dates[i], weather_label(code)),
                }
            }
        }
    }
}
