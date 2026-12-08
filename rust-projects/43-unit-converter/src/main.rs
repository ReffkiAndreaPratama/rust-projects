//! Unit Converter — konversi satuan panjang/berat/waktu/data/suhu/mata uang.
//! Contoh: unit-converter 10 km m
//!         unit-converter 100 celsius fahrenheit
//!         unit-converter 100 usd idr
//! Daftar satuan: unit-converter list

use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, has_flag, http_get};

fn currency_code(unit: &str) -> Option<&'static str> {
    match unit.to_ascii_lowercase().as_str() {
        "usd" | "dollar" | "dollars" => Some("USD"),
        "idr" | "rupiah" => Some("IDR"),
        "eur" | "euro" | "euros" => Some("EUR"),
        "jpy" | "yen" => Some("JPY"),
        "sgd" => Some("SGD"),
        _ => None,
    }
}

/// Kurs live dari open.er-api.com (HTTPS). Mengembalikan None bila gagal
/// (pemanggil jatuh ke kurs statis bawaan).
fn live_convert(value: f64, from: &str, to: &str) -> Option<f64> {
    let text = http_get("https://open.er-api.com/v6/latest/USD").ok()?;
    let v: JsonValue = parse(&text).ok()?;
    let rates = v.get("rates")?;
    let rf = rates.get(currency_code(from)?)?.as_f64()?;
    let rt = rates.get(currency_code(to)?)?.as_f64()?;
    if rf == 0.0 {
        return None;
    }
    Some(value * rt / rf)
}

#[derive(Clone, Copy, PartialEq)]
enum Category {
    Length,
    Weight,
    Time,
    Data,
    Temperature,
    Currency,
}

fn lookup(unit: &str) -> Option<(Category, f64, &'static str)> {
    // (kategori, faktor ke satuan dasar) ; suhu & kurs ditangani khusus
    let raw = unit.to_ascii_lowercase();
    let u = match raw.as_str() {
        "gram" | "grams" => "g".to_string(),
        "kilogram" | "kilograms" => "kg".to_string(),
        "pound" | "pounds" => "lb".to_string(),
        "ons" => "oz".to_string(),
        "inches" => "inch".to_string(),
        "feet" => "ft".to_string(),
        "yards" => "yard".to_string(),
        "miles" => "mile".to_string(),
        "ms" => "ms".to_string(),
        "s" => "s".to_string(),
        "seconds" => "s".to_string(),
        "minutes" => "menit".to_string(),
        "hours" => "hour".to_string(),
        "days" => "day".to_string(),
        "weeks" => "week".to_string(),
        "bytes" => "b".to_string(),
        "kilobytes" => "kb".to_string(),
        "megabytes" => "mb".to_string(),
        "gigabytes" => "gb".to_string(),
        "terabytes" => "tb".to_string(),
        "dollars" => "usd".to_string(),
        "euros" => "eur".to_string(),
        "celsius" | "celcius" => "celsius".to_string(),
        _ => raw.strip_suffix('s').map(|x| x.to_string()).unwrap_or(raw.clone()),
    };
    let len_units = [
        ("mm", 0.001, "milimeter"),
        ("cm", 0.01, "centimeter"),
        ("m", 1.0, "meter"),
        ("km", 1000.0, "kilometer"),
        ("inch", 0.0254, "inci"),
        ("ft", 0.3048, "feet"),
        ("yard", 0.9144, "yard"),
        ("mile", 1609.34, "mil"),
    ];
    for (name, f, label) in len_units {
        if u == name {
            return Some((Category::Length, f, label));
        }
    }
    let w_units = [
        ("g", 0.001, "gram"),
        ("kg", 1.0, "kilogram"),
        ("ton", 1000.0, "ton"),
        ("lb", 0.453592, "pound"),
        ("oz", 0.0283495, "ons"),
    ];
    for (name, f, label) in w_units {
        if u == name {
            return Some((Category::Weight, f, label));
        }
    }
    let t_units = [
        ("ms", 0.001, "milidetik"),
        ("s", 1.0, "detik"),
        ("menit", 60.0, "menit"),
        ("min", 60.0, "menit"),
        ("jam", 3600.0, "jam"),
        ("hour", 3600.0, "jam"),
        ("hari", 86400.0, "hari"),
        ("day", 86400.0, "hari"),
        ("minggu", 604800.0, "minggu"),
        ("week", 604800.0, "minggu"),
    ];
    for (name, f, label) in t_units {
        if u == name {
            return Some((Category::Time, f, label));
        }
    }
    let d_units = [
        ("b", 1.0, "byte"),
        ("kb", 1024.0, "kilobyte"),
        ("mb", 1024.0f64.powi(2), "megabyte"),
        ("gb", 1024.0f64.powi(3), "gigabyte"),
        ("tb", 1024.0f64.powi(4), "terabyte"),
        ("bit", 0.125, "bit"),
    ];
    for (name, f, label) in d_units {
        if u == name {
            return Some((Category::Data, f, label));
        }
    }
    match u.as_str() {
        "c" | "celsius" | "celcius" => Some((Category::Temperature, 0.0, "°C")),
        "f" | "fahrenheit" => Some((Category::Temperature, 0.0, "°F")),
        "k" | "kelvin" => Some((Category::Temperature, 0.0, "K")),
        // kurs statis contoh terhadap USD (bukan data live!)
        "usd" | "dollar" => Some((Category::Currency, 1.0, "USD")),
        "idr" | "rupiah" => Some((Category::Currency, 1.0 / 16_000.0, "IDR")),
        "eur" | "euro" => Some((Category::Currency, 1.09, "EUR")),
        "jpy" | "yen" => Some((Category::Currency, 1.0 / 155.0, "JPY")),
        "sgd" => Some((Category::Currency, 1.0 / 1.28, "SGD")),
        _ => None,
    }
}

fn to_celsius(v: f64, unit: &str) -> f64 {
    match unit.to_ascii_lowercase().as_str() {
        "f" | "fahrenheit" => (v - 32.0) * 5.0 / 9.0,
        "k" | "kelvin" => v - 273.15,
        _ => v,
    }
}

fn from_celsius(c: f64, unit: &str) -> f64 {
    match unit.to_ascii_lowercase().as_str() {
        "f" | "fahrenheit" => c * 9.0 / 5.0 + 32.0,
        "k" | "kelvin" => c + 273.15,
        _ => c,
    }
}

fn fmt(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        let s = format!("{v:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn print_units() {
    println!("Satuan yang didukung:");
    println!("  panjang : mm cm m km inch ft yard mile");
    println!("  berat   : g kg ton lb oz");
    println!("  waktu   : ms s menit/min jam/hour hari/day minggu/week");
    println!("  data    : bit b kb mb gb tb");
    println!("  suhu    : celsius/c, fahrenheit/f, kelvin/k");
    println!("  uang    : usd idr eur jpy sgd  (statis; tambah --live untuk kurs terbaru dari internet)");
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("unit-converter <nilai> <dari> <ke>   contoh: unit-converter 10 km m");
        print_units();
        return;
    }
    if a.first().map(|s| s.as_str()) == Some("list") {
        print_units();
        return;
    }
    let (Some(vs), Some(from), Some(to)) = (a.first(), a.get(1), a.get(2)) else {
        println!("Contoh: unit-converter 10 km m  (atau: unit-converter list)");
        return;
    };
    let Ok(value) = vs.parse::<f64>() else {
        println!("Nilai tidak valid: {vs}");
        return;
    };
    let (Some((cat_f, factor_f, _)), Some((cat_t, factor_t, _))) =
        (lookup(from), lookup(to))
    else {
        println!("Satuan tidak dikenal. Lihat: unit-converter list");
        return;
    };
    if cat_f != cat_t {
        // pengecualian: suhu vs suhu sudah satu kategori; lainnya harus sama
        println!("Kategori satuan tidak cocok ({from} → {to}).");
        return;
    }
    let mut result = match cat_f {
        Category::Temperature => from_celsius(to_celsius(value, from), to),
        _ => value * factor_f / factor_t,
    };
    let mut live_note = "";
    if cat_f == Category::Currency && has_flag(&a, "--live") {
        match live_convert(value, from, to) {
            Some(v) => {
                result = v;
                live_note = "  (kurs live open.er-api.com)";
            }
            None => eprintln!("(kurs live gagal diambil — memakai kurs statis bawaan)"),
        }
    }
    let note = if cat_f == Category::Currency && live_note.is_empty() {
        "  (kurs statis contoh — bukan nilai live)"
    } else {
        ""
    };
    println!("{value} {from} = {} {to}{note}{live_note}", fmt(result));
}
