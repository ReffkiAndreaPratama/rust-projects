//! Date Tool — selisih hari, tambah hari, nama hari, dan umur.
//! Contoh: date-tool diff 2026-01-01 2026-12-08
//!         date-tool add 2026-12-08 30
//!         date-tool weekday 2026-12-08
//!         date-tool age 2000-05-17

use tools_shared::{args, has_flag, parse_date, today_string, ymd_from_days, days_from_ymd};

const WEEKDAYS: [&str; 7] = ["Kamis", "Jumat", "Sabtu", "Minggu", "Senin", "Selasa", "Rabu"];

fn fmt(days: i64) -> String {
    let (y, m, d) = ymd_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn weekday_name(days: i64) -> &'static str {
    WEEKDAYS[days.rem_euclid(7) as usize]
}

fn days_in_month(y: i64, m: i64) -> i64 {
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    days_from_ymd(ny, nm, 1) - days_from_ymd(y, m, 1)
}

fn age_parts(birth: i64, refd: i64) -> (i64, i64, i64) {
    let (by, bm, bd) = ymd_from_days(birth);
    let (ry, rm, rd) = ymd_from_days(refd);
    let (mut y, mut m, mut d) = (ry - by, rm as i64 - bm as i64, rd as i64 - bd as i64);
    if d < 0 {
        m -= 1;
        let (py, pm) = if rm == 1 { (ry - 1, 12) } else { (ry, rm as i64 - 1) };
        d += days_in_month(py, pm);
    }
    if m < 0 {
        y -= 1;
        m += 12;
    }
    (y, m, d)
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") || a.is_empty() {
        println!("date-tool — kalkulator tanggal");
        println!("  date-tool diff <tgl1> <tgl2>     selisih hari (format YYYY-MM-DD)");
        println!("  date-tool add <tgl> <±hari>      tambah/kurangi hari");
        println!("  date-tool weekday <tgl>          nama hari");
        println!("  date-tool age <tgl-lahir> [tgl-ref]  umur tahun/bulan/hari (ref default hari ini)");
        return;
    }
    let cmd = a[0].as_str();
    let parse = |s: &str| parse_date(s);
    match cmd {
        "diff" => {
            let (Some(d1), Some(d2)) = (a.get(1).and_then(|s| parse(s)), a.get(2).and_then(|s| parse(s))) else {
                println!("Contoh: date-tool diff 2026-01-01 2026-12-08");
                return;
            };
            println!("{} -> {}: {} hari", fmt(d1), fmt(d2), d2 - d1);
            println!("(nilai mutlak: {} hari)", (d2 - d1).abs());
        }
        "add" => {
            let (Some(d), Some(n)) = (
                a.get(1).and_then(|s| parse(s)),
                a.get(2).and_then(|s| s.parse::<i64>().ok()),
            ) else {
                println!("Contoh: date-tool add 2026-12-08 30   (atau -7)");
                return;
            };
            let target = d + n;
            println!("{} {:+} hari = {} ({})", fmt(d), n, fmt(target), weekday_name(target));
        }
        "weekday" => {
            let target = a.get(1).filter(|s| !s.starts_with('-')).and_then(|s| parse(s))
                .or_else(|| parse(&today_string()));
            match target {
                Some(d) => println!("{} adalah hari {}", fmt(d), weekday_name(d)),
                None => println!("Format tanggal YYYY-MM-DD tidak valid."),
            }
        }
        "age" => {
            let Some(birth) = a.get(1).and_then(|s| parse(s)) else {
                println!("Contoh: date-tool age 2000-05-17");
                return;
            };
            let refd = a.get(2).and_then(|s| parse(s)).unwrap_or_else(|| parse(&today_string()).unwrap_or(birth));
            if refd < birth {
                println!("Tanggal referensi sebelum tanggal lahir.");
                return;
            }
            let (y, m, d) = age_parts(birth, refd);
            println!(
                "Umur pada {}: {} tahun, {} bulan, {} hari (total {} hari)",
                fmt(refd),
                y,
                m,
                d,
                refd - birth
            );
        }
        other => println!("Perintah tak dikenal: {other} (coba --help)"),
    }
}
