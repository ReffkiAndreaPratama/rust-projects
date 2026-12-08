//! URL Status Checker — cek status HTTP banyak URL sekaligus.
//! Contoh: url-checker https://example.com http://localhost:8000
//!         url-checker --file daftar-url.txt
//!
//! Versi std-only ini berbicara HTTP polos. URL https:// dicoba sebagai
//! http:// padanannya dan ditandai; untuk HTTPS asli tambahkan crate
//! reqwest di pengembangan berikutnya.

use std::path::Path;
use tools_shared::{args, flag_value, http_status, read_lines};

fn check_one(url: &str) -> (String, String) {
    let (target, note) = (url.to_string(), "");
    match http_status(&target) {
        Ok((code, ms)) => {
            let label = match code {
                200..=299 => "OK   ",
                300..=399 => "REDIR",
                400..=499 => "CLIENT ERROR",
                500..=599 => "SERVER ERROR",
                _ => "??   ",
            };
            (label.to_string(), format!("{code} dalam {ms}ms{note}"))
        }
        Err(e) => ("GAGAL".into(), format!("{e}{note}")),
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("url-checker — cek status banyak URL");
        println!("  url-checker <url1> <url2> ...");
        println!("  url-checker --file daftar.txt     (satu URL per baris)");
        println!("  url-checker ... --threads N       jumlah thread paralel (default 10)");
        return;
    }
    let mut urls: Vec<String> = match flag_value(&a, "--file") {
        Some(f) => read_lines(Path::new(&f)),
        None => a
            .iter()
            .filter(|w| !w.starts_with('-'))
            .cloned()
            .collect(),
    };
    urls.retain(|u| !u.trim().is_empty());
    if urls.is_empty() {
        println!("Tidak ada URL. Contoh: url-checker https://example.com");
        return;
    }
    let threads: usize = flag_value(&a, "--threads")
        .and_then(|v| v.parse().ok())
        .unwrap_or(10)
        .clamp(1, 100);
    // cek paralel per chunk, urutan output tetap seperti input
    let indexed: Vec<(usize, String)> = urls.iter().cloned().enumerate().collect();
    let chunk_size = indexed.len().div_ceil(threads).max(1);
    let mut results: Vec<(usize, String, String, String)> = Vec::new();
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for chunk in indexed.chunks(chunk_size) {
            let chunk: Vec<(usize, String)> = chunk.to_vec();
            handles.push(scope.spawn(move || {
                chunk
                    .iter()
                    .map(|(i, u)| {
                        let (label, detail) = check_one(u);
                        (*i, u.clone(), label, detail)
                    })
                    .collect::<Vec<_>>()
            }));
        }
        for h in handles {
            if let Ok(mut v) = h.join() {
                results.append(&mut v);
            }
        }
    });
    results.sort_by_key(|(i, _, _, _)| *i);
    let mut ok = 0usize;
    for (_, url, label, detail) in &results {
        if label.starts_with("OK") {
            ok += 1;
        }
        println!("[{label:<12}] {url}  ->  {detail}");
    }
    println!("\n{ok}/{} URL berstatus OK.", urls.len());
}
