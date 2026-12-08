//! Fuel Calculator — estimasi bensin & biaya perjalanan.
//! Contoh: fuel-calculator 350 --consumption 12 --price 10000
//!         fuel-calculator 100 --consumption 15 --price 13500 --roundtrip

use tools_shared::{args, flag_value, has_flag};

fn rupiah(n: f64) -> String {
    let v = n.round() as i64;
    let digits = v.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    format!("Rp{out}")
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("fuel-calculator — estimasi bahan bakar perjalanan");
        println!("  fuel-calculator <jarak km> [--consumption km/liter] [--price Rp/liter] [--roundtrip]");
        println!("Contoh: fuel-calculator 350 --consumption 12 --price 10000");
        return;
    }
    let distance: f64 = flag_value(&a, "--distance")
        .and_then(|v| v.parse().ok())
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).and_then(|s| s.parse().ok()))
        .unwrap_or(0.0);
    if distance <= 0.0 {
        println!("Sebutkan jarak dalam km. Contoh: fuel-calculator 350 --consumption 12");
        return;
    }
    let consumption: f64 = flag_value(&a, "--consumption")
        .and_then(|v| v.parse().ok())
        .unwrap_or(12.0);
    let price: f64 = flag_value(&a, "--price").and_then(|v| v.parse().ok()).unwrap_or(10000.0);
    let roundtrip = has_flag(&a, "--roundtrip");
    if consumption <= 0.0 {
        println!("Konsumsi harus lebih dari 0 km/liter.");
        return;
    }
    let total_distance = if roundtrip { distance * 2.0 } else { distance };
    let liters = total_distance / consumption;
    let cost = liters * price;
    println!(
        "Jarak {total_distance} km ({}), konsumsi {consumption} km/l, harga {}",
        if roundtrip { "pulang-pergi" } else { "sekali jalan" },
        rupiah(price)
    );
    println!("  Bensin dibutuhkan : {liters:.2} liter");
    println!("  Biaya             : {}", rupiah(cost));
    println!("  Biaya per km      : {}", rupiah(cost / total_distance));
}
