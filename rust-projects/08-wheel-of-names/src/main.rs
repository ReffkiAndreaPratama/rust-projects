//! Wheel of Names v2 — undian nama dengan banyak pemenang tanpa pengulangan,
//! daftar exclude, dan riwayat pemenang.
//! Contoh: wheel-of-names Alice Bob Citra Dedi
//!         wheel-of-names --file peserta.txt --count 3 --exclude Bob
//!         wheel-of-names --history

use std::collections::HashSet;
use std::io::{self, Write};
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;
use tools_shared::{append_line, args, flag_value, read_lines, today_string, Rng};

const HISTORY: &str = "wheel-history.txt";

fn main() {
    let a = args();
    if a.first().map(|s| s.as_str()) == Some("--history") {
        let lines = read_lines(Path::new(HISTORY));
        if lines.is_empty() {
            println!("Belum ada riwayat undian.");
        }
        for l in lines.iter().rev().take(20).rev() {
            println!("  {l}");
        }
        return;
    }
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("wheel-of-names — undian nama acak");
        println!("  wheel-of-names <nama...> [--count N] [--exclude <nama>]...");
        println!("  wheel-of-names --file peserta.txt [--count N]");
        println!("  wheel-of-names --history               riwayat pemenang");
        return;
    }

    // parse: kumpulkan nama sambil melewati flag & nilainya
    let mut excludes: Vec<String> = Vec::new();
    let mut i = 0;
    while i < a.len() {
        if a[i] == "--exclude" {
            if let Some(v) = a.get(i + 1) {
                excludes.push(v.to_ascii_lowercase());
            }
            i += 2;
        } else if let Some(v) = a[i].strip_prefix("--exclude=") {
            excludes.push(v.to_ascii_lowercase());
            i += 1;
        } else {
            i += 1;
        }
    }
    let file_names: Option<Vec<String>> = flag_value(&a, "--file").map(|f| read_lines(Path::new(&f)));
    let names: Vec<String> = match file_names {
        Some(v) => v,
        None => {
            let mut out: Vec<String> = Vec::new();
            let mut idx = 0;
            while idx < a.len() {
                let w = &a[idx];
                if w == "--count" || w == "--file" || w == "--exclude" {
                    idx += 2;
                    continue;
                }
                if !w.starts_with('-') {
                    out.push(w.clone());
                }
                idx += 1;
            }
            out
        }
    };
    // dedup (pertahankan urutan) + buang yang di-exclude
    let mut seen: HashSet<String> = HashSet::new();
    let mut pool: Vec<String> = Vec::new();
    for n in names {
        let key = n.to_ascii_lowercase();
        if seen.insert(key.clone()) && !excludes.contains(&key) {
            pool.push(n);
        }
    }
    let mut pool = pool;
    if pool.len() < 2 {
        pool = vec![
            "Alice".into(),
            "Bob".into(),
            "Citra".into(),
            "Dedi".into(),
            "Eka".into(),
            "Fajar".into(),
        ];
        pool.retain(|n| !excludes.contains(&n.to_ascii_lowercase()));
        println!("(pakai peserta contoh — beri nama sendiri sebagai argumen)\n");
    }

    let count: usize = flag_value(&a, "--count")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1)
        .clamp(1, pool.len());

    let mut rng = Rng::from_system();
    let mut indices: Vec<usize> = (0..pool.len()).collect();
    rng.shuffle(&mut indices);
    let winners: Vec<String> = indices[..count].iter().map(|&i| pool[i].clone()).collect();

    for (wi, winner) in winners.iter().enumerate() {
        if count > 1 {
            println!("\n--- Pemenang {}/{} ---", wi + 1, count);
        }
        print!("🎡 Berputar");
        let _ = io::stdout().flush();
        for k in 0..20 {
            let shown = &pool[rng.below(pool.len())];
            print!("\r🎡 {shown:<24}");
            let _ = io::stdout().flush();
            sleep(Duration::from_millis(35 + k as u64 * 10));
        }
        println!("\r🎉 PEMENANG: {winner:<24}");
        let _ = append_line(Path::new(HISTORY), &format!("{}|{}", today_string(), winner));
    }
    println!("\nDari {} peserta, {} pemenang dicatat di riwayat.", pool.len(), winners.len());
}
