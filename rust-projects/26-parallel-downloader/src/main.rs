//! Parallel Downloader — unduh file HTTP dengan beberapa chunk Range
//! secara paralel (thread::scope), fallback unduhan biasa bila server
//! tidak mendukung Range.
//! Contoh: parallel-downloader http://example.com/file.zip --threads 8

use std::fs;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use sha2::{Digest, Sha256};
use tools_shared::{args, flag_value, format_size, http_get_bytes, http_get_range};

fn parse_total(headers: &str) -> Option<u64> {
    // Content-Range: bytes 0-0/12345
    for line in headers.lines() {
        if let Some((_, rest)) = line.split_once(':') {
            let rest = rest.trim();
            if rest.starts_with("bytes ") {
                if let Some(total) = rest.rsplit('/').next() {
                    return total.trim().parse().ok();
                }
            }
        }
    }
    None
}

fn status_code(headers: &str) -> Option<u16> {
    headers.lines().next()?.split_whitespace().nth(1)?.parse().ok()
}

fn default_name(url: &str) -> String {
    let base = url.rsplit('/').next().unwrap_or("download.bin");
    let base = base.split('?').next().unwrap_or(base);
    if base.is_empty() {
        "download.bin".into()
    } else {
        base.to_string()
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("parallel-downloader <url> [output] [--threads N] [--sha256 <hex>]");
        println!("Unduh paralel memakai HTTP Range. Otomatis fallback bila server menolak Range.");
        return;
    }
    let Some(url) = a.iter().find(|w| !w.starts_with('-')).cloned() else {
        println!("Sebutkan URL. Contoh: parallel-downloader http://example.com/file.zip");
        return;
    };
    let url = url; // HTTP & HTTPS dua-duanya didukung (shared http_get_range)
    let out = flag_value(&a, "--out")
        .or_else(|| {
            a.iter()
                .skip(1)
                .find(|w| !w.starts_with('-') && !w.contains("://"))
                .cloned()
        })
        .unwrap_or_else(|| default_name(&url));
    let threads: usize = flag_value(&a, "--threads")
        .and_then(|v| v.parse().ok())
        .unwrap_or(4)
        .clamp(1, 32);

    // probe range dulu
    let (headers, first_body) = match http_get_range(&url, 0, 0) {
        Ok(r) => r,
        Err(e) => {
            println!("Gagal menghubungi server: {e}");
            return;
        }
    };
    let code = status_code(&headers).unwrap_or(0);
    let total = parse_total(&headers);

    let bytes: Vec<u8> = if code == 206 {
        match total {
            None => {
                println!("Server tidak memberi ukuran — unduh biasa saja.");
                match http_get_bytes(&url) {
                    Ok(b) => b,
                    Err(e) => {
                        println!("Unduhan gagal: {e}");
                        return;
                    }
                }
            }
            Some(total) => {
        let chunk_count = (threads * 4).max(1);
        let chunk_size = total.div_ceil(chunk_count as u64).max(1);
        let mut ranges: Vec<(u64, u64)> = Vec::new();
        let mut s = 0u64;
        while s < total {
            let e = (s + chunk_size - 1).min(total - 1);
            ranges.push((s, e));
            s = e + 1;
        }
        println!(
            "Mengunduh {} dalam {} chunk paralel...",
            format_size(total),
            ranges.len()
        );
        let done = Arc::new(AtomicU64::new(first_body.len() as u64));
        let results: Vec<Result<Vec<u8>, String>> = std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for (idx, (start, end)) in ranges.iter().enumerate() {
                let url = url.clone();
                let done = Arc::clone(&done);
                let total_v = total;
                handles.push(scope.spawn(move || {
                    if idx == 0 {
                        // chunk pertama sudah sebagian terunduh dari probe (byte 0)
                        // — ambil ulang rentangnya agar utuh, sederhana & benar.
                    }
                    let mut res = http_get_range(&url, *start, *end).map(|(_, b)| b);
                    if res.is_err() {
                        // satu kali coba lagi untuk chunk ini
                        res = http_get_range(&url, *start, *end).map(|(_, b)| b);
                    }
                    if let Ok(b) = &res {
                        let d = done.fetch_add(b.len() as u64, Ordering::Relaxed)
                            + b.len() as u64;
                        eprint!("\r{:.1}% ({}/{})", d as f64 / total_v as f64 * 100.0, format_size(d), format_size(total_v));
                        let _ = std::io::stderr().flush();
                    }
                    res
                }));
            }
            handles
                .into_iter()
                .map(|h| h.join().unwrap_or_else(|_| Err("thread panik".into())))
                .collect()
        });
        eprintln!();
        let mut all = Vec::with_capacity(total as usize);
        for r in results {
            match r {
                Ok(b) => all.extend(b),
                Err(e) => {
                    println!("Sebuah chunk gagal ({e}). Unduhan dibatalkan.");
                    return;
                }
            }
        }
        all
            }
        }
    } else {
        // server mengabaikan Range (200): first_body sebenarnya sudah file lengkap
        println!("Server tidak mendukung Range paralel — unduh biasa ({}).", format_size(first_body.len() as u64));
        if code == 200 && !first_body.is_empty() {
            first_body
        } else {
            match http_get_bytes(&url) {
                Ok(b) => b,
                Err(e) => {
                    println!("Unduhan gagal: {e}");
                    return;
                }
            }
        }
    };

    let digest = Sha256::digest(&bytes);
    let hex = format!("{digest:x}");
    println!("SHA256: {hex}");
    match fs::File::create(&out).and_then(|mut f| f.write_all(&bytes)) {
        Ok(()) => println!("Selesai: {} -> {} ({})", url, out, format_size(bytes.len() as u64)),
        Err(e) => println!("Gagal menulis {out}: {e}"),
    }
    if let Some(expected) = flag_value(&a, "--sha256") {
        if expected.trim().to_ascii_lowercase() != hex {
            eprintln!("PERINGATAN: SHA-256 tidak cocok! diharapkan {}, dapat {hex}", expected.trim());
            std::process::exit(1);
        }
        println!("SHA-256 terverifikasi cocok.");
    }
}
