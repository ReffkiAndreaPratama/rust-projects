//! Cron Next — hitung waktu jalan berikutnya dari ekspresi cron 5-field.
//! Field: menit jam hari-bulan bulan hari-minggu (0=Minggu; 7 juga Minggu).
//! Sintaks per field: * | a | a-b | a-b/n | */n | daftar koma.
//! Contoh: cron-next "*/15 * * * *"
//!         cron-next "0 9 * * 1-5" --from "2026-12-08 10:00" --count 3

use chrono::{Datelike, NaiveDateTime, Timelike};
use std::collections::HashSet;
use tools_shared::{args, flag_value, has_flag};

fn parse_field(spec: &str, min: i64, max: i64) -> Result<HashSet<i64>, String> {
    let mut out: HashSet<i64> = HashSet::new();
    for part in spec.split(',') {
        let part = part.trim();
        if part.is_empty() {
            return Err("field kosong".into());
        }
        let (range, step) = match part.split_once('/') {
            Some((r, s)) => {
                let step: i64 = s.parse().map_err(|_| format!("langkah tidak valid: {s}"))?;
                if step <= 0 {
                    return Err("langkah harus > 0".into());
                }
                (r, step)
            }
            None => (part, 1),
        };
        let (lo, hi) = if range == "*" {
            (min, max)
        } else if let Some((a, b)) = range.split_once('-') {
            (
                a.parse::<i64>().map_err(|_| format!("nilai tidak valid: {a}"))?,
                b.parse::<i64>().map_err(|_| format!("nilai tidak valid: {b}"))?,
            )
        } else {
            let v: i64 = range
                .parse()
                .map_err(|_| format!("nilai tidak valid: {range}"))?;
            (v, v)
        };
        if lo < min || hi > max || lo > hi {
            return Err(format!("rentang {lo}-{hi} di luar {min}-{max}"));
        }
        let mut v = lo;
        while v <= hi {
            out.insert(v);
            v += step;
        }
    }
    Ok(out)
}

fn base_time(a: &[String]) -> NaiveDateTime {
    if let Some(s) = flag_value(a, "--from") {
        for fmt in ["%Y-%m-%d %H:%M", "%Y-%m-%dT%H:%M", "%Y-%m-%d %H:%M:%S", "%Y-%m-%d"] {
            if let Ok(dt) = NaiveDateTime::parse_from_str(&s, fmt) {
                return dt;
            }
            if let Ok(d) = chrono::NaiveDate::parse_from_str(&s, fmt) {
                return d.and_hms_opt(0, 0, 0).unwrap();
            }
        }
        eprintln!("peringatan: format --from tidak dikenali, memakai waktu sekarang");
    }
    chrono::Local::now().naive_local()
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("cron-next \"<menit> <jam> <tgl> <bulan> <hari>\" [--from \"YYYY-MM-DD HH:MM\"] [--count N]");
        println!("Contoh: cron-next \"0 9 * * 1-5\" --from \"2026-12-08 10:00\"");
        return;
    }
    let mut expr_parts: Vec<String> = Vec::new();
    let mut skip = false;
    for w in &a {
        if skip {
            skip = false;
            continue;
        }
        if w == "--from" || w == "--count" {
            skip = true;
            continue;
        }
        if !w.starts_with('-') {
            expr_parts.push(w.clone());
        }
    }
    let expr: String = expr_parts.join(" ");
    let fields: Vec<&str> = expr.split_whitespace().collect();
    if fields.len() != 5 {
        println!("Ekspresi cron harus tepat 5 field. Contoh: cron-next \"*/15 * * * *\"");
        return;
    }
    let count: usize = flag_value(&a, "--count")
        .and_then(|v| v.parse().ok())
        .unwrap_or(5)
        .clamp(1, 100);

    let minutes = match parse_field(fields[0], 0, 59) {
        Ok(v) => v,
        Err(e) => {
            println!("Field menit tidak valid: {e}");
            return;
        }
    };
    let hours = match parse_field(fields[1], 0, 23) {
        Ok(v) => v,
        Err(e) => {
            println!("Field jam tidak valid: {e}");
            return;
        }
    };
    let doms = match parse_field(fields[2], 1, 31) {
        Ok(v) => v,
        Err(e) => {
            println!("Field tanggal tidak valid: {e}");
            return;
        }
    };
    let months = match parse_field(fields[3], 1, 12) {
        Ok(v) => v,
        Err(e) => {
            println!("Field bulan tidak valid: {e}");
            return;
        }
    };
    let dows_raw = match parse_field(fields[4], 0, 7) {
        Ok(v) => v,
        Err(e) => {
            println!("Field hari tidak valid: {e}");
            return;
        }
    };
    let dows: HashSet<i64> = dows_raw.iter().map(|&d| if d == 7 { 0 } else { d }).collect();

    let dom_restricted = fields[2] != "*";
    let dow_restricted = fields[4] != "*";

    let mut cur = base_time(&a) + chrono::Duration::minutes(1);
    // normalisasi ke awal menit
    cur = cur
        .with_second(0)
        .and_then(|d| d.with_nanosecond(0))
        .unwrap_or(cur);

    let mut found: Vec<NaiveDateTime> = Vec::new();
    let mut scanned: u64 = 0;
    while found.len() < count && scanned < 4 * 366 * 24 * 60 {
        let dom_ok = doms.contains(&(cur.day() as i64));
        let dow_ok = dows.contains(&(cur.weekday().num_days_from_sunday() as i64));
        let day_ok = if dom_restricted && dow_restricted {
            dom_ok || dow_ok
        } else {
            dom_ok && dow_ok
        };
        if minutes.contains(&(cur.minute() as i64))
            && hours.contains(&(cur.hour() as i64))
            && months.contains(&(cur.month() as i64))
            && day_ok
        {
            found.push(cur);
        }
        cur += chrono::Duration::minutes(1);
        scanned += 1;
    }

    if found.is_empty() {
        println!("Tidak ada waktu yang cocok dalam 4 tahun ke depan.");
        return;
    }
    for dt in &found {
        println!("{}", dt.format("%Y-%m-%d %H:%M (%a)"));
    }
}
