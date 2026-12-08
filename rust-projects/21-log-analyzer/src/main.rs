//! Log Analyzer — ringkas file log: hitung level, pesan tersering, rentang waktu.
//! Contoh: log-analyzer app.log
//!         log-analyzer app.log --level ERROR

use std::collections::HashMap;
use std::fs;
use tools_shared::{args, bar, flag_value, json_escape};

const LEVELS: [&str; 5] = ["FATAL", "ERROR", "WARN", "INFO", "DEBUG"];

fn level_of(line: &str) -> &'static str {
    let up = line.to_ascii_uppercase();
    for l in LEVELS {
        if up.contains(l) {
            return match l {
                "FATAL" => "FATAL",
                "ERROR" => "ERROR",
                "WARN" => "WARN",
                "INFO" => "INFO",
                _ => "DEBUG",
            };
        }
    }
    "LAINNYA"
}

fn normalize(line: &str) -> String {
    // buang token waktu di awal & kata level, sisakan inti pesannya
    let mut tokens: Vec<&str> = line.split_whitespace().collect();
    while tokens.first().map(|t| t.chars().any(|c| c.is_ascii_digit()) && t.contains(['-', ':', '/'])).unwrap_or(false) {
        tokens.remove(0);
    }
    if let Some(pos) = tokens
        .iter()
        .position(|t| LEVELS.contains(&t.trim_matches(|c: char| !c.is_alphabetic()).to_ascii_uppercase().as_str()))
    {
        tokens.remove(pos);
    }
    let joined = tokens.join(" ");
    joined.chars().take(90).collect()
}

fn main() {
    let a = args();
    let file = a.iter().find(|w| !w.starts_with('-')).cloned();
    if a.iter().any(|x| x == "--help" || x == "-h") || file.is_none() {
        println!("log-analyzer <file.log> [--level ERROR|WARN|INFO|...] [--since 2026-01-01T08:00:00] [--json-out ringkasan.json]");
        return;
    }
    let file = file.unwrap();
    let text = match fs::read_to_string(&file) {
        Ok(t) => t,
        Err(e) => {
            println!("Gagal membaca {file}: {e}");
            return;
        }
    };
    let since = flag_value(&a, "--since");
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| match &since {
            None => true,
            Some(s) => {
                // banding leksikal timestamp ISO di awal baris; baris tanpa
                // timestamp di awal selalu ikut (log campuran)
                if l.len() >= 19 && l[..4].chars().all(|c| c.is_ascii_digit()) {
                    &l[..19.min(l.len())] >= s.as_str()
                } else {
                    true
                }
            }
        })
        .collect();
    if lines.is_empty() {
        println!("{file} kosong.");
        return;
    }
    if let Some(level) = flag_value(&a, "--level") {
        let want = level.to_ascii_uppercase();
        let mut n = 0;
        for line in &lines {
            if level_of(line) == want || line.to_ascii_uppercase().contains(&want) {
                println!("{line}");
                n += 1;
            }
        }
        println!("\n{n} baris level {want}.");
        return;
    }

    let mut counts: HashMap<&str, usize> = HashMap::new();
    let mut messages: HashMap<String, usize> = HashMap::new();
    for line in &lines {
        *counts.entry(level_of(line)).or_default() += 1;
        *messages.entry(normalize(line)).or_default() += 1;
    }
    if let Some(out_path) = flag_value(&a, "--json-out") {
        let count_str = |name: &str| counts.get(name).copied().unwrap_or(0);
        let mut top_sorted: Vec<_> = messages.iter().collect();
        top_sorted.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
        let top_str: Vec<String> = top_sorted
            .iter()
            .take(15)
            .map(|(m, n)| format!("{{\"message\":\"{}\",\"count\":{}}}", json_escape(m), n))
            .collect();
        let json = format!(
            "{{\"file\":\"{}\",\"total_lines\":{},\"fatal\":{},\"error\":{},\"warn\":{},\"info\":{},\"debug\":{},\"other\":{},\"top_messages\":[{}]}}",
            json_escape(&file),
            lines.len(),
            count_str("FATAL"),
            count_str("ERROR"),
            count_str("WARN"),
            count_str("INFO"),
            count_str("DEBUG"),
            count_str("LAINNYA"),
            top_str.join(",")
        );
        match fs::write(&out_path, json) {
            Ok(()) => eprintln!("Ringkasan JSON disimpan ke {out_path}"),
            Err(e) => eprintln!("Gagal menulis {out_path}: {e}"),
        }
    }
    println!("Analisis: {file} ({} baris{}", lines.len(), if since.is_some() { " setelah filter --since" } else { "" });
    println!("  Pertama : {}", lines.first().unwrap_or(&""));
    println!("  Terakhir: {}\n", lines.last().unwrap_or(&""));
    for l in ["FATAL", "ERROR", "WARN", "INFO", "DEBUG", "LAINNYA"] {
        if let Some(n) = counts.get(l) {
            let pct = *n as f64 / lines.len().max(1) as f64 * 100.0;
            println!(
                "  {l:<8} {n:>6} ({pct:4.1}%)  {}",
                bar(*n as f64, lines.len() as f64, 24)
            );
        }
    }
    let mut top: Vec<_> = messages.iter().collect();
    top.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
    println!("\nPesan tersering:");
    for (msg, n) in top.iter().take(15) {
        println!("  x{n:<4} {msg}");
    }
}
