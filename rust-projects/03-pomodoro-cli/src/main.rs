//! Pomodoro CLI — timer fokus dengan hitungan mundur di terminal.
//! Contoh: pomodoro-cli --minutes 25 --break 5
//!         pomodoro-cli --seconds 10   (mode demo/tes cepat)

use std::io::{self, Write};
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;
use tools_shared::{append_line, args, flag_value, read_lines, today_string};

fn countdown(total_secs: u64, label: &str) {
    println!("{label} — mulai {} detik. Fokus!", total_secs);
    for remaining in (0..=total_secs).rev() {
        let m = remaining / 60;
        let s = remaining % 60;
        print!("\r{label}: {m:02}:{s:02}  ");
        let _ = io::stdout().flush();
        if remaining > 0 {
            sleep(Duration::from_secs(1));
        }
    }
    println!("\nSelesai!");
}

fn sesi_hari_ini() -> usize {
    let today = today_string();
    read_lines(Path::new("sessions.txt"))
        .iter()
        .filter(|l| l.starts_with(&today))
        .count()
}

fn stats() {
    use std::collections::HashMap;
    let today = today_string();
    let mut count = 0usize;
    let mut total_secs: u64 = 0;
    let mut by_label: HashMap<String, (usize, u64)> = HashMap::new();
    for line in read_lines(Path::new("sessions.txt")) {
        if !line.starts_with(&today) {
            continue;
        }
        count += 1;
        let mut p = line.split('|');
        let secs: u64 = p.nth(1).and_then(|s| s.parse().ok()).unwrap_or(0);
        total_secs += secs;
        let label = p.next().unwrap_or("").to_string();
        let e = by_label.entry(label).or_insert((0, 0));
        e.0 += 1;
        e.1 += secs;
    }
    println!("Statistik hari ini ({today}):");
    println!("  Sesi fokus : {count}");
    println!("  Total fokus: {} menit", total_secs / 60);
    for (label, (n, secs)) in by_label.iter().filter(|(l, _)| !l.is_empty()) {
        println!("  {label:<20} {n} sesi, {} menit", secs / 60);
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("pomodoro-cli — timer fokus teknik Pomodoro");
        println!("  --minutes N        durasi fokus (default 25)");
        println!("  --break N          durasi istirahat (default 5)");
        println!("  --cycles N         jumlah siklus fokus+istirahat (default 1)");
        println!("  --seconds N        override durasi fokus dalam detik (untuk demo)");
        println!("  --break-seconds N  override durasi istirahat dalam detik");
        println!("  --long-break N     istirahat panjang tiap 4 siklus (default 15 menit)");
        println!("  --label <teks>     label sesi (mis. \"belajar-rust\")");
        println!("  stats              tampilkan statistik hari ini");
        return;
    }
    if a.first().map(|s| s.as_str()) == Some("stats") {
        stats();
        return;
    }
    let parse = |name: &str, default: u64| -> u64 {
        flag_value(&a, name)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };
    let focus = flag_value(&a, "--seconds")
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| parse("--minutes", 25) * 60);
    let brk = flag_value(&a, "--break-seconds")
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| parse("--break", 5) * 60);
    let cycles = parse("--cycles", 1).max(1);
    let long_brk = flag_value(&a, "--long-break-seconds")
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| parse("--long-break", 15) * 60);
    let label = flag_value(&a, "--label").unwrap_or_default();

    println!("Sesi fokus selesai hari ini: {}", sesi_hari_ini());
    for cycle in 1..=cycles {
        println!("\n=== Siklus {cycle}/{cycles} ===");
        countdown(focus, "Fokus");
        let _ = append_line(
            Path::new("sessions.txt"),
            &format!("{}|{}|{}", today_string(), focus, label),
        );
        if cycle < cycles {
            if cycle % 4 == 0 {
                countdown(long_brk, "Istirahat panjang");
            } else {
                countdown(brk, "Istirahat");
            }
        }
        // bunyi bel sederhana via terminal bell (BEL)
        print!("\u{7}");
        let _ = io::stdout().flush();
    }
    println!(
        "\nTotal sesi fokus hari ini: {} — istirahat yang layak didapat!",
        sesi_hari_ini()
    );
}
