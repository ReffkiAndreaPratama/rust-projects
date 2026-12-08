//! World Clock v2 — waktu sekarang di kota-kota dunia dengan zona waktu
//! IANA asli (`chrono-tz`), jadi daylight saving ikut diperhitungkan.
//! Contoh: world-clock
//!         world-clock Jakarta Tokyo "New York"

use chrono::{DateTime, Offset, Utc};
use chrono_tz::Tz;
use std::str::FromStr;
use tools_shared::args;

const CITIES: [(&str, &str); 12] = [
    ("Los Angeles", "America/Los_Angeles"),
    ("Honolulu", "Pacific/Honolulu"),
    ("New York", "America/New_York"),
    ("London", "Europe/London"),
    ("Berlin", "Europe/Berlin"),
    ("Moskow", "Europe/Moscow"),
    ("Dubai", "Asia/Dubai"),
    ("Jakarta", "Asia/Jakarta"),
    ("Singapura", "Asia/Singapore"),
    ("Tokyo", "Asia/Tokyo"),
    ("Sydney", "Australia/Sydney"),
    ("UTC", "UTC"),
];

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("world-clock [kota...] — zona IANA via chrono-tz (DST-aware).");
        println!("Tanpa argumen menampilkan semua kota. Contoh: world-clock Jakarta Tokyo");
        return;
    }
    let now: DateTime<Utc> = Utc::now();
    let utc_date = now.date_naive();

    let wanted: Vec<String> = a
        .iter()
        .filter(|w| !w.starts_with('-'))
        .map(|w| w.to_ascii_lowercase())
        .collect();

    let mut rows: Vec<(String, i32, String, String)> = Vec::new();
    for (name, tz_name) in CITIES {
        if !wanted.is_empty()
            && !wanted.iter().any(|w| name.to_ascii_lowercase().contains(w))
        {
            continue;
        }
        let Ok(tz) = Tz::from_str(tz_name) else { continue };
        let local = now.with_timezone(&tz);
        let offset_secs = local.offset().fix().local_minus_utc();
        let stamp = local.format("%Y-%m-%d %H:%M:%S").to_string();
        let rel = match local.date_naive().signed_duration_since(utc_date).num_days() {
            -1 => " (kemarin)",
            1 => " (besok)",
            _ => "",
        };
        rows.push((name.to_string(), offset_secs, stamp, rel.to_string()));
    }
    rows.sort_by_key(|r| r.1);
    if rows.is_empty() {
        println!("Kota tidak ditemukan. Coba: world-clock --help");
        return;
    }
    for (name, offset_secs, stamp, rel) in &rows {
        let sign = if *offset_secs < 0 { "-" } else { "+" };
        let abs = offset_secs.abs();
        let hh = abs / 3600;
        let mm = (abs % 3600) / 60;
        let offset_str = if mm == 0 {
            format!("UTC{sign}{hh}")
        } else {
            format!("UTC{sign}{hh}:{mm:02}")
        };
        println!("{name:<14} {offset_str:<9} {stamp}{rel}");
    }
}
