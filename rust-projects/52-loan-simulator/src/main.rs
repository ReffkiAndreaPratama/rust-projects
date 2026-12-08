//! Loan Simulator — simulasi cicilan (KPR/pinjaman) dengan bunga menurun,
//! cicilan ekstra opsional, dan ringkasan per tahun.
//! Contoh: loan-simulator 500000000 --rate 6.5 --years 20
//!         loan-simulator 100000000 --rate 9 --years 5 --extra 500000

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
        println!("loan-simulator <pokok> [--rate %/tahun] [--years N] [--extra Rp/bulan]");
        println!("Contoh: loan-simulator 500000000 --rate 6.5 --years 20 --extra 1000000");
        return;
    }
    let principal: f64 = flag_value(&a, "--amount")
        .and_then(|v| parse_amount(&v))
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).and_then(|s| parse_amount(s)))
        .unwrap_or(0.0);
    if principal <= 0.0 {
        println!("Sebutkan pokok pinjaman. Contoh: loan-simulator 500000000 --rate 6.5 --years 20");
        return;
    }
    let annual_rate: f64 = flag_value(&a, "--rate")
        .and_then(|v| v.parse().ok())
        .unwrap_or(6.5);
    let years: u32 = flag_value(&a, "--years")
        .and_then(|v| v.parse().ok())
        .unwrap_or(15)
        .clamp(1, 50);
    let extra: f64 = flag_value(&a, "--extra")
        .and_then(|v| parse_amount(&v))
        .unwrap_or(0.0);

    let r = annual_rate / 100.0 / 12.0;
    let n = years * 12;
    let payment = if r == 0.0 {
        principal / n as f64
    } else {
        principal * r / (1.0 - (1.0 + r).powi(-(n as i32)))
    };

    let mut balance = principal;
    let mut total_interest = 0.0f64;
    let mut total_paid = 0.0f64;
    let mut months = 0u32;
    // per tahun: (bunga tahun itu, sisa saldo akhir tahun)
    let mut yearly: Vec<(f64, f64)> = Vec::new();
    let mut year_interest = 0.0f64;
    while balance > 0.005 && months < n + 120 {
        let interest = balance * r;
        let mut principal_paid = payment - interest + extra;
        total_paid += interest + principal_paid.min(balance + interest);
        if principal_paid > balance {
            principal_paid = balance;
        }
        balance -= principal_paid;
        total_interest += interest;
        year_interest += interest;
        months += 1;
        if months % 12 == 0 || balance <= 0.005 {
            yearly.push((year_interest, balance.max(0.0)));
            year_interest = 0.0;
        }
    }

    println!("Simulasi pinjaman:");
    println!("  Pokok            : {}", rupiah(principal));
    println!("  Bunga            : {annual_rate}%/tahun ({:.4}%/bulan)", r * 100.0);
    println!("  Tenor            : {years} tahun ({n} bulan){}", if extra > 0.0 { format!(", cicilan ekstra {}", rupiah(extra)) } else { String::new() });
    println!("  Cicilan/bulan    : {}", rupiah(payment));
    println!("  Selesai dalam    : {months} bulan ({:.1} tahun)", months as f64 / 12.0);
    println!("  Total bunga      : {}", rupiah(total_interest));
    println!("  Total dibayar    : {}", rupiah(total_paid));
    println!("\nPer tahun:");
    for (i, (interest, bal)) in yearly.iter().enumerate() {
        println!("  Tahun {:>2}: bunga {:>14}  sisa saldo {}", i + 1, rupiah(*interest), rupiah(*bal));
    }
}
