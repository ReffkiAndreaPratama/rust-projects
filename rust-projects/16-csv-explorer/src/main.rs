//! CSV Explorer — jelajahi file CSV dari terminal: preview, filter,
//! sortir, dan statistik kolom.
//! Contoh: csv-explorer --file data.csv --limit 20
//!         csv-explorer --file data.csv --filter kota=Jakarta --sort harga
//!         csv-explorer --file data.csv --stats

use std::collections::{HashMap, HashSet};
use std::fs;
use tools_shared::{args, csv_escape, flag_value, has_flag, parse_csv};

fn col_index(headers: &[String], spec: &str) -> Option<usize> {
    if let Ok(i) = spec.parse::<usize>() {
        return if i >= 1 && i <= headers.len() {
            Some(i - 1)
        } else {
            None
        };
    }
    headers
        .iter()
        .position(|h| h.eq_ignore_ascii_case(spec.trim()))
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("csv-explorer — jelajah CSV tanpa spreadsheet");
        println!("  --file <path>          file CSV (atau argumen posisi pertama)");
        println!("  --filter <kolom>=<nilai>  saring baris (sama persis)");
        println!("  --sort <kolom>         urutkan (angka sorts numerik otomatis)");
        println!("  --limit <n>            batasi baris tampil (default 20)");
        println!("  --stats                statistik tiap kolom, bukan preview");
        return;
    }
    let file = flag_value(&a, "--file")
        .or_else(|| tools_shared::first_positional(&a));
    let Some(file) = file else {
        println!("Sebutkan file CSV: csv-explorer --file data.csv");
        return;
    };
    let text = match fs::read_to_string(&file) {
        Ok(t) => t,
        Err(e) => {
            println!("Gagal membaca {file}: {e}");
            return;
        }
    };
    let rows = parse_csv(&text);
    if rows.is_empty() {
        println!("{file} kosong.");
        return;
    }
    let headers = rows[0].clone();
    let mut data: Vec<&Vec<String>> = rows.iter().skip(1).collect();

    if has_flag(&a, "--stats") {
        println!("{} baris data, {} kolom\n", data.len(), headers.len());
        for (ci, h) in headers.iter().enumerate() {
            let vals: Vec<&str> = data
                .iter()
                .filter_map(|r| r.get(ci).map(|s| s.as_str()))
                .collect();
            let nums: Vec<f64> = vals.iter().filter_map(|v| v.parse().ok()).collect();
            if !nums.is_empty() && nums.len() * 2 >= vals.len() {
                let avg = nums.iter().sum::<f64>() / nums.len() as f64;
                let min = nums.iter().cloned().fold(f64::INFINITY, f64::min);
                let max = nums.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                println!(
                    "{h:<20} angka x{}  rata-rata {avg:.2}  min {min}  max {max}",
                    nums.len()
                );
            } else {
                let mut uniq: Vec<&str> = vals.clone();
                uniq.sort_unstable();
                uniq.dedup();
                println!("{h:<20} teks, {} nilai unik, contoh: {:?}", uniq.len(), uniq.iter().take(3).collect::<Vec<_>>());
            }
        }
        return;
    }

    if let Some(f) = flag_value(&a, "--filter") {
        if let Some((col, val)) = f.split_once('=') {
            match col_index(&headers, col) {
                Some(ci) => data.retain(|r| r.get(ci).map(|v| v.trim()) == Some(val.trim())),
                None => {
                    println!("Kolom '{col}' tidak ditemukan. Header: {headers:?}");
                    return;
                }
            }
        }
    }
    if let Some(col) = flag_value(&a, "--sort") {
        match col_index(&headers, &col) {
            Some(ci) => {
                data.sort_by(|x, y| {
                    let (xv, yv) = (x.get(ci).cloned().unwrap_or_default(), y.get(ci).cloned().unwrap_or_default());
                    match (xv.trim().parse::<f64>(), yv.trim().parse::<f64>()) {
                        (Ok(a), Ok(b)) => a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal),
                        _ => xv.cmp(&yv),
                    }
                });
            }
            None => {
                println!("Kolom sortir '{col}' tidak ditemukan.");
                return;
            }
        }
    }

    if let Some(col) = flag_value(&a, "--unique") {
        match col_index(&headers, &col) {
            Some(ci) => {
                let mut set: HashSet<String> = HashSet::new();
                for r in &data {
                    if let Some(v) = r.get(ci) {
                        set.insert(v.clone());
                    }
                }
                let mut vals: Vec<String> = set.into_iter().collect();
                vals.sort();
                println!("{} nilai unik di kolom {col}:", vals.len());
                for v in &vals {
                    println!("  {v}");
                }
            }
            None => println!("Kolom '{col}' tidak ditemukan. Header: {headers:?}"),
        }
        return;
    }

    if let Some(col) = flag_value(&a, "--groupby") {
        match col_index(&headers, &col) {
            Some(ci) => {
                // hitung per grup; jumlahkan semua kolom numerik lain per grup? cukup: count + sum kolom terakhir numerik bila ada
                let mut groups: HashMap<String, (usize, f64, usize)> = HashMap::new();
                for r in &data {
                    let key = r.get(ci).cloned().unwrap_or_default();
                    let e = groups.entry(key).or_insert((0, 0.0, 0));
                    e.0 += 1;
                    // jumlahkan kolom numerik pertama selain kolom grup
                    for (cj, cell) in r.iter().enumerate() {
                        if cj != ci {
                            if let Ok(v) = cell.trim().parse::<f64>() {
                                e.1 += v;
                                e.2 += 1;
                                break;
                            }
                        }
                    }
                }
                let mut v: Vec<_> = groups.iter().collect();
                v.sort_by_key(|(_, (n, _, _))| std::cmp::Reverse(*n));
                println!("Group by {col} ({} grup):", v.len());
                for (key, (n, sum, nnum)) in v {
                    if *nnum > 0 {
                        println!("  {:<24} x{:<4} jumlah kolom numerik pertama: {:.2}", key, n, sum);
                    } else {
                        println!("  {:<24} x{}", key, n);
                    }
                }
            }
            None => println!("Kolom groupby '{col}' tidak ditemukan. Header: {headers:?}"),
        }
        return;
    }

    if let Some(out_path) = flag_value(&a, "--export") {
        let mut text = String::new();
        text.push_str(
            &headers
                .iter()
                .map(|h| csv_escape(h))
                .collect::<Vec<_>>()
                .join(","),
        );
        text.push('\n');
        for r in &data {
            text.push_str(
                &r.iter()
                    .map(|c| csv_escape(c))
                    .collect::<Vec<_>>()
                    .join(","),
            );
            text.push('\n');
        }
        match fs::write(&out_path, text) {
            Ok(()) => println!("Diekspor {} baris ke {out_path}.", data.len()),
            Err(e) => println!("Gagal export: {e}"),
        }
        return;
    }

    let limit: usize = flag_value(&a, "--limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(20);
    // lebar kolom = maks lebar header & baris tampil, maks 30
    let shown: Vec<&&Vec<String>> = data.iter().take(limit).collect();
    let widths: Vec<usize> = headers
        .iter()
        .enumerate()
        .map(|(ci, h)| {
            let w = shown
                .iter()
                .map(|r| r.get(ci).map(|s| s.chars().count()).unwrap_or(0))
                .max()
                .unwrap_or(0)
                .max(h.chars().count());
            w.min(30)
        })
        .collect();
    let render = |cells: &[String]| {
        cells
            .iter()
            .enumerate()
            .map(|(ci, c)| {
                let w = widths.get(ci).copied().unwrap_or(10);
                format!("{:<width$}", c.chars().take(w).collect::<String>(), width = w)
            })
            .collect::<Vec<_>>()
            .join(" | ")
    };
    println!("{}", render(&headers));
    println!("{}", widths.iter().map(|w| "-".repeat(*w)).collect::<Vec<_>>().join("-+-"));
    for row in &shown {
        println!("{}", render(row));
    }
    println!("\nMenampilkan {} dari {} baris.", shown.len(), data.len());
}
