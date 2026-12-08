//! Stopwatch & Timer — stopwatch dengan lap (Enter) dan timer hitung mundur.
//! Contoh: stopwatch                 (Enter = lap, r = reset, q = berhenti)
//!         stopwatch --timer 120     (timer 120 detik)

use std::io::{self, Write};
use std::thread::sleep;
use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, has_flag, prompt};

fn fmt_dur(d: Duration) -> String {
    let total_secs = d.as_secs();
    let h = total_secs / 3600;
    let m = (total_secs % 3600) / 60;
    let s = total_secs % 60;
    let ms = d.subsec_millis();
    if h > 0 {
        format!("{h}:{m:02}:{s:02}.{ms:03}")
    } else {
        format!("{m:02}:{s:02}.{ms:03}")
    }
}

fn run_timer(total_secs: u64) {
    println!("Timer {total_secs} detik dimulai...");
    for remaining in (0..=total_secs).rev() {
        print!("\rSisa: {:02}:{:02}  ", remaining / 60, remaining % 60);
        let _ = io::stdout().flush();
        if remaining > 0 {
            sleep(Duration::from_secs(1));
        }
    }
    println!("\n\u{7}Waktu habis!");
}

fn run_stopwatch() {
    println!("Stopwatch dimulai. Enter = lap, r = reset, q = berhenti.");
    let mut start = Instant::now();
    let mut laps: Vec<Duration> = Vec::new();
    loop {
        let input = prompt(&format!("{} (Enter lap / r reset / q berhenti): ", fmt_dur(start.elapsed())));
        match input.trim().to_ascii_lowercase().as_str() {
            "q" | "quit" | "keluar" => break,
            "r" | "reset" => {
                start = Instant::now();
                laps.clear();
                println!("Direset.");
            }
            _ => {
                let total = start.elapsed();
                let lap_dur = match laps.last() {
                    Some(prev) => total - *prev,
                    None => total,
                };
                laps.push(total);
                println!("  Lap {}: {} (kumulatif {})", laps.len(), fmt_dur(lap_dur), fmt_dur(total));
            }
        }
    }
    if laps.is_empty() {
        println!("Tidak ada lap tercatat.");
        return;
    }
    println!("\nHasil akhir ({} lap):", laps.len());
    let mut prev = Duration::ZERO;
    let mut splits: Vec<Duration> = Vec::new();
    for (i, &total) in laps.iter().enumerate() {
        let split = total - prev;
        prev = total;
        splits.push(split);
        println!("  Lap {}: {} (total {})", i + 1, fmt_dur(split), fmt_dur(total));
    }
    let fastest = splits.iter().enumerate().min_by_key(|(_, d)| *d);
    let slowest = splits.iter().enumerate().max_by_key(|(_, d)| *d);
    if let Some((i, d)) = fastest {
        println!("Tercepat: lap {} ({})", i + 1, fmt_dur(*d));
    }
    if let Some((i, d)) = slowest {
        println!("Terlambat: lap {} ({})", i + 1, fmt_dur(*d));
    }
    println!("Total waktu: {}", fmt_dur(*laps.last().unwrap()));
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("stopwatch — stopwatch lap & timer mundur");
        println!("  stopwatch              stopwatch interaktif (Enter=lap, r=reset, q=quit)");
        println!("  stopwatch --timer N    timer mundur N detik");
        return;
    }
    if let Some(secs) = flag_value(&a, "--timer").and_then(|v| v.parse::<u64>().ok()) {
        run_timer(secs);
        return;
    }
    run_stopwatch();
}
