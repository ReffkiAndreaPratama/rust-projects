//! Electricity Calculator — estimasi biaya listrik alat per bulan/tahun.
//! Contoh: electricity-calculator 1000 --hours 8 --count 1 --tariff 1500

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
        println!("electricity-calculator — estimasi biaya listrik");
        println!("  electricity-calculator <watt> [--hours <jam/hari>] [--count N] [--tariff Rp/kWh]");
        println!("Contoh: electricity-calculator 1000 --hours 8 --tariff 1500");
        return;
    }
    let watts: f64 = flag_value(&a, "--watts")
        .and_then(|v| v.parse().ok())
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).and_then(|s| s.parse().ok()))
        .unwrap_or(0.0);
    if watts <= 0.0 {
        println!("Sebutkan daya alat dalam watt. Contoh: electricity-calculator 1000 --hours 8");
        return;
    }
    let hours: f64 = flag_value(&a, "--hours").and_then(|v| v.parse().ok()).unwrap_or(24.0);
    let count: f64 = flag_value(&a, "--count").and_then(|v| v.parse().ok()).unwrap_or(1.0);
    let tariff: f64 = flag_value(&a, "--tariff").and_then(|v| v.parse().ok()).unwrap_or(1500.0);

    let kwh_day = watts * count * hours / 1000.0;
    let kwh_month = kwh_day * 30.0;
    let cost_month = kwh_month * tariff;
    println!("Daya: {watts} W x {count} unit x {hours} jam/hari (tarif {})", rupiah(tariff));
    println!("  per hari : {kwh_day:.2} kWh = {}", rupiah(kwh_day * tariff));
    println!("  per bulan: {kwh_month:.1} kWh = {}", rupiah(cost_month));
    println!("  per tahun: {:.0} kWh = {}", kwh_month * 12.0, rupiah(cost_month * 12.0));
}
