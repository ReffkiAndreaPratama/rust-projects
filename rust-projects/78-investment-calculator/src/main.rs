//! Investment Calculator — simulasi pertumbuhan investasi (bunga majemuk)
//! dengan setoran bulanan: saldo akhir, total kontribusi, bunga, per tahun.
//! Contoh: investment-calculator 10000000 --rate 7 --years 10 --monthly 1000000

use tools_shared::{args, flag_value, has_flag};

fn parse_amount(s: &str) -> Option<f64> {
    s.replace('.', "").replace(',', "").parse().ok()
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

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("investment-calculator — simulasi bunga majemuk + setoran bulanan");
        println!("  investment-calculator <modal awal> [--rate %/tahun] [--years N] [--monthly Rp]");
        println!("Contoh: investment-calculator 10000000 --rate 7 --years 10 --monthly 1000000");
        return;
    }
    let principal: f64 = flag_value(&a, "--principal")
        .and_then(|v| parse_amount(&v))
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).and_then(|s| parse_amount(s)))
        .unwrap_or(0.0);
    if principal <= 0.0 {
        println!("Sebutkan modal awal. Contoh: investment-calculator 10000000 --rate 7 --years 10");
        return;
    }
    let annual: f64 = flag_value(&a, "--rate").and_then(|v| v.parse().ok()).unwrap_or(7.0);
    let years: u32 = flag_value(&a, "--years")
        .and_then(|v| v.parse().ok())
        .unwrap_or(10)
        .clamp(1, 60);
    let monthly: f64 = flag_value(&a, "--monthly")
        .and_then(|v| parse_amount(&v))
        .unwrap_or(0.0);

    let r = annual / 100.0 / 12.0;
    let mut balance = principal;
    let mut contributions = principal;
    println!(
        "Modal awal {} | return {annual}%/tahun | setoran bulanan {} | {years} tahun",
        rupiah(principal),
        rupiah(monthly)
    );
    println!("\n Tahun   Saldo akhir        Kontribusi total   Bunga kumulatif");
    for year in 1..=years {
        for _ in 0..12 {
            balance = balance * (1.0 + r) + monthly;
            contributions += monthly;
        }
        let interest = balance - contributions;
        println!(
            "  {:>2}    {:>16}   {:>16}   {}",
            year,
            rupiah(balance),
            rupiah(contributions),
            rupiah(interest)
        );
    }
    println!(
        "\nAkhir: saldo {} (kontribusi {}, bunga {})",
        rupiah(balance),
        rupiah(contributions),
        rupiah(balance - contributions)
    );
}
