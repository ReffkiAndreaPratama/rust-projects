//! Reaction Timer — ukur waktu reaksi: tekan Enter secepatnya saat sinyal muncul.
//! Contoh: reaction-timer            (main interaktif berulang)
//!         reaction-timer --rounds 3
//!         reaction-timer --auto 5   (simulasi data deterministik)

use std::thread::sleep;
use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, has_flag, prompt, Rng};

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("reaction-timer — uji kecepatan reaksi");
        println!("  reaction-timer [--rounds N]   main interaktif");
        println!("  reaction-timer --auto N       simulasi N percobaan (demo)");
        return;
    }
    let mut rng = Rng::from_system();

    if let Some(n) = flag_value(&a, "--auto").and_then(|v| v.parse::<usize>().ok()) {
        let mut times: Vec<u128> = Vec::new();
        for _ in 0..n.max(1) {
            times.push(180 + rng.below(160) as u128);
        }
        for (i, t) in times.iter().enumerate() {
            println!("Percobaan {} (simulasi): {} ms", i + 1, t);
        }
        print_stats(&times);
        return;
    }

    let rounds: usize = flag_value(&a, "--rounds")
        .and_then(|v| v.parse().ok())
        .unwrap_or(usize::MAX);
    let mut times: Vec<u128> = Vec::new();
    loop {
        if times.len() >= rounds {
            break;
        }
        let ready = prompt("Tekan Enter untuk mulai, lalu tunggu sinyal... ");
        if ready.trim().eq_ignore_ascii_case("q") {
            break;
        }
        let delay_ms = 1000 + rng.below(3000) as u64;
        sleep(Duration::from_millis(delay_ms));
        println!("\n>>> TEKAN SEKARANG! <<<");
        let t0 = Instant::now();
        let _ = prompt("");
        let ms = t0.elapsed().as_millis();
        times.push(ms);
        println!("Waktu reaksimu: {ms} ms");
        if times.len() < rounds {
            let again = prompt("Lagi? (y/n): ");
            if !again.trim().eq_ignore_ascii_case("y") {
                break;
            }
        }
    }
    if times.is_empty() {
        println!("Tidak ada percobaan tercatat.");
        return;
    }
    print_stats(&times);
}

fn print_stats(times: &[u128]) {
    let min = *times.iter().min().unwrap();
    let max = *times.iter().max().unwrap();
    let avg = times.iter().sum::<u128>() as f64 / times.len() as f64;
    println!("\nStatistik ({} percobaan):", times.len());
    println!("  Tercepat : {min} ms");
    println!("  Rata-rata: {avg:.0} ms");
    println!("  Terlambat: {max} ms");
    let label = if avg < 200.0 {
        "refleks luar biasa"
    } else if avg < 280.0 {
        "cepat, di atas rata-rata manusia (~273 ms)"
    } else if avg < 400.0 {
        "normal"
    } else {
        "santai — coba lagi, fokus ke sinyalnya ya!"
    };
    println!("  Penilaian: {label}");
}
