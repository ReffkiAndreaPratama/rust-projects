//! Calendar Gen — kalender bulan/tahun di terminal (hari ini ditandai *).
//! Contoh: calendar-gen                 (bulan ini)
//!         calendar-gen 2026 12         (Desember 2026)
//!         calendar-gen --year 2026     (setahun penuh)

use tools_shared::{args, flag_value, has_flag, today_string, days_from_ymd};

const MONTH_NAMES_ID: [&str; 12] = [
    "Januari", "Februari", "Maret", "April", "Mei", "Juni", "Juli", "Agustus", "September",
    "Oktober", "November", "Desember",
];
const WEEKDAYS_ID: [&str; 7] = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"]; // Senin..Minggu

fn days_in_month(y: i64, m: i64) -> i64 {
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    days_from_ymd(ny, nm, 1) - days_from_ymd(y, m, 1)
}

/// indeks hari: 0=Senin .. 6=Minggu (epoch 1970-01-01 = Kamis)
fn monday_index(days_since_epoch: i64) -> i64 {
    (days_since_epoch + 3).rem_euclid(7)
}

fn print_month(year: i64, month: i64, today: Option<(i64, i64, i64)>) {
    println!("    {} {}", MONTH_NAMES_ID[(month - 1) as usize], year);
    for name in WEEKDAYS_ID {
        print!("{name:<3}");
    }
    println!();
    let first = days_from_ymd(year, month, 1);
    let lead = monday_index(first);
    let dim = days_in_month(year, month);
    let mut cell = 0i64;
    for _ in 0..lead {
        print!("   ");
        cell += 1;
    }
    for day in 1..=dim {
        let mark = match today {
            Some((ty, tm, td)) if ty == year && tm == month && td == day => "*",
            _ => " ",
        };
        print!("{day:>2}{mark}");
        cell += 1;
        if cell % 7 == 0 {
            println!();
        }
    }
    if cell % 7 != 0 {
        println!();
    }
    println!();
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("calendar-gen — kalender terminal bahasa Indonesia");
        println!("  calendar-gen                    bulan ini (hari ini ditandai *)");
        println!("  calendar-gen <tahun> <bulan>    bulan tertentu");
        println!("  calendar-gen --year <tahun>     kalender setahun");
        return;
    }
    let today_s = today_string();
    let tp: Vec<i64> = today_s.split('-').filter_map(|s| s.parse().ok()).collect();
    let today: Option<(i64, i64, i64)> = if tp.len() == 3 {
        Some((tp[0], tp[1], tp[2]))
    } else {
        None
    };
    let cur_year = today.map(|t| t.0).unwrap_or(2026);
    let cur_month = today.map(|t| t.1).unwrap_or(12);

    if let Some(y) = flag_value(&a, "--year").and_then(|v| v.parse::<i64>().ok()) {
        for m in 1..=12 {
            print_month(y, m, today);
        }
        return;
    }
    let positional: Vec<String> = a
        .iter()
        .filter(|w| !w.starts_with('-'))
        .cloned()
        .collect();
    if positional.len() >= 2 {
        let (Ok(y), Ok(m)) = (positional[0].parse::<i64>(), positional[1].parse::<i64>()) else {
            println!("Contoh: calendar-gen 2026 12");
            return;
        };
        if !(1..=12).contains(&m) {
            println!("Bulan harus 1-12.");
            return;
        }
        print_month(y, m, today);
        return;
    }
    if let Some(m) = flag_value(&a, "--month").and_then(|v| v.parse::<i64>().ok()) {
        if !(1..=12).contains(&m) {
            println!("Bulan harus 1-12.");
            return;
        }
        print_month(cur_year, m, today);
        return;
    }
    print_month(cur_year, cur_month, today);
}
