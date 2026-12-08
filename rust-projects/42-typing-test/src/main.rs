//! Typing Test v2 — ukur WPM & akurasi, multi-round, riwayat tersimpan.
//! Contoh: typing-test                      (1 ronde)
//!         typing-test --rounds 3           (3 ronde berturut-turut)
//!         typing-test --text "halo dunia"  (kalimat sendiri)
//!         typing-test stats                (riwayat & rekor)

use std::path::Path;
use std::time::Instant;
use tools_shared::{append_line, args, flag_value, prompt, read_lines, today_string, Rng};

const SENTENCES: [&str; 8] = [
    "Rust adalah bahasa pemrograman yang mengutamakan keamanan dan kecepatan",
    "Program yang baik itu sederhana mudah dibaca dan mudah dirawat",
    "Belajar pemrograman butuh latihan setiap hari sedikit demi sedikit",
    "Terminal adalah antarmuka teks yang sangat kuat untuk bekerja",
    "Konsistensi kecil setiap hari mengalahkan semangat besar sesekali",
    "Dokumentasi yang baik membuat project mudah dipahami orang lain",
    "Kode yang jelas lebih berharga daripada kode yang pintar tapi rumit",
    "Gunakan waktu belajarmu untuk membangun sesuatu yang nyata",
];

const HISTORY: &str = "typing-history.txt";

fn run_round(target: &str, round: usize, rounds: usize) -> (f64, f64) {
    println!("Ronde {round}/{rounds} — ketik kalimat ini persis seperti tertulis:\n\n  {target}\n");
    println!("(timer mulai saat kamu mulai mengetik — tekan Enter bila selesai)");
    let t0 = Instant::now();
    let typed = prompt("> ");
    let secs = t0.elapsed().as_secs_f64().max(0.1);

    let t_chars: Vec<char> = target.chars().collect();
    let y_chars: Vec<char> = typed.chars().collect();
    let correct = t_chars
        .iter()
        .zip(y_chars.iter())
        .filter(|(a, b)| a == b)
        .count();
    let accuracy = correct as f64 / t_chars.len().max(1) as f64 * 100.0;
    let wpm = (correct as f64 / 5.0) / (secs / 60.0);

    println!("\nHasil ronde {round}:");
    println!("  Waktu       : {secs:.1} detik");
    println!("  Ketepatan   : {accuracy:.1}% ({correct}/{} karakter)", t_chars.len());
    println!("  Kecepatan   : {wpm:.0} WPM bersih");
    if typed != target {
        for i in 0..t_chars.len().max(y_chars.len()) {
            let (tc, yc) = (t_chars.get(i), y_chars.get(i));
            if tc != yc {
                println!(
                    "  Salah pertama di karakter {}: diharapkan {:?}, ketikanmu {:?}",
                    i + 1,
                    tc,
                    yc
                );
                break;
            }
        }
    }
    (wpm, accuracy)
}

fn print_stats() {
    let lines = read_lines(Path::new(HISTORY));
    if lines.is_empty() {
        println!("Belum ada riwayat. Mainkan satu ronde dulu.");
        return;
    }
    let mut wpms: Vec<f64> = Vec::new();
    let mut accs: Vec<f64> = Vec::new();
    for l in &lines {
        let p: Vec<&str> = l.split('|').collect();
        if p.len() >= 3 {
            if let (Ok(w), Ok(acc)) = (p[1].parse::<f64>(), p[2].parse::<f64>()) {
                wpms.push(w);
                accs.push(acc);
            }
        }
    }
    if wpms.is_empty() {
        println!("Riwayat kosong/tidak valid.");
        return;
    }
    let avg_w = wpms.iter().sum::<f64>() / wpms.len() as f64;
    let avg_a = accs.iter().sum::<f64>() / accs.len() as f64;
    let best = wpms.iter().cloned().fold(0.0, f64::max);
    println!("Riwayat typing-test ({} ronde):", wpms.len());
    println!("  Rata-rata : {avg_w:.0} WPM, {avg_a:.1}% akurat");
    println!("  Terbaik   : {best:.0} WPM");
    println!("  Terakhir  : {}", lines.last().unwrap_or(&String::new()));
}

fn main() {
    let a = args();
    if a.first().map(|s| s.as_str()) == Some("stats") {
        print_stats();
        return;
    }
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("typing-test — ketik ulang kalimat secepat & setepat mungkin.");
        println!("  --text \"<kalimat>\"   pakai kalimat sendiri");
        println!("  --seed N          pilih kalimat deterministik");
        println!("  --rounds N        jumlah ronde (default 1)");
        println!("  stats             lihat riwayat & rekor");
        return;
    }
    let mut rng = match flag_value(&a, "--seed").and_then(|v| v.parse::<u64>().ok()) {
        Some(s) => Rng::new(s),
        None => Rng::from_system(),
    };
    let fixed = flag_value(&a, "--text");
    let rounds: usize = flag_value(&a, "--rounds")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1)
        .clamp(1, 20);

    let mut results: Vec<(f64, f64)> = Vec::new();
    for round in 1..=rounds {
        let target = match &fixed {
            Some(t) => t.clone(),
            None => SENTENCES[rng.below(SENTENCES.len())].to_string(),
        };
        let (wpm, acc) = run_round(&target, round, rounds);
        let _ = append_line(
            Path::new(HISTORY),
            &format!("{}|{}|{}", today_string(), wpm.round() as i64, acc.round() as i64),
        );
        results.push((wpm, acc));
        println!();
    }
    if rounds > 1 {
        let avg_w = results.iter().map(|r| r.0).sum::<f64>() / results.len() as f64;
        let avg_a = results.iter().map(|r| r.1).sum::<f64>() / results.len() as f64;
        println!("Rata-rata {rounds} ronde: {avg_w:.0} WPM, {avg_a:.1}% akurat. Riwayat tersimpan (typing-test stats).");
    }
}
