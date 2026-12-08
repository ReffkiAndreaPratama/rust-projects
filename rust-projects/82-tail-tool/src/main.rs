//! Tail Tool — tampilkan baris terakhir file dan ikuti perubahan (follow).
//! Contoh: tail-tool app.log --lines 20
//!         tail-tool app.log --lines 5 --follow --grep ERROR

use std::fs;
use std::thread::sleep;
use std::time::Duration;
use tools_shared::{args, flag_value, has_flag};

fn read_lines(path: &str) -> Option<Vec<String>> {
    fs::read_to_string(path)
        .ok()
        .map(|t| t.lines().map(|s| s.to_string()).collect())
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("tail-tool <file> [--lines N] [--grep <teks>] [--follow] [--interval <detik>]");
        return;
    }
    let Some(file) = a.iter().find(|w| !w.starts_with('-')).cloned() else {
        println!("Contoh: tail-tool app.log --lines 20 --follow");
        return;
    };
    let n: usize = flag_value(&a, "--lines")
        .and_then(|v| v.parse().ok())
        .unwrap_or(10);
    let grep = flag_value(&a, "--grep");
    let matches = |line: &str| match &grep {
        None => true,
        Some(g) => line.contains(g),
    };

    let Some(all) = read_lines(&file) else {
        println!("File tidak ditemukan / tidak bisa dibaca: {file}");
        return;
    };
    for line in all.iter().rev().take(n).rev() {
        if matches(line) {
            println!("{line}");
        }
    }
    if !has_flag(&a, "--follow") {
        return;
    }
    let secs: u64 = flag_value(&a, "--interval")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1)
        .max(1);
    println!("--- mengikuti {file} (Ctrl+C berhenti) ---");
    let mut seen = all.len();
    loop {
        sleep(Duration::from_secs(secs));
        let Some(current) = read_lines(&file) else { continue };
        if current.len() < seen {
            seen = 0; // file dipotong/rotasi
        }
        for line in current.iter().skip(seen) {
            if matches(line) {
                println!("{line}");
            }
        }
        seen = current.len();
    }
}
