//! Mood Tracker — catat suasana hati 1–5 tiap hari + lihat polanya.
//! Contoh: mood-tracker log 4 "Hari ini lumayan produktif"

use std::path::Path;
use tools_shared::{args, bar, read_lines, today_string, write_lines};

const FILE: &str = "mood.txt";

struct Entry {
    date: String,
    score: u8,
    note: String,
}

fn load() -> Vec<Entry> {
    read_lines(Path::new(FILE))
        .iter()
        .filter_map(|l| {
            let p: Vec<&str> = l.splitn(3, '|').collect();
            if p.len() < 3 {
                return None;
            }
            Some(Entry {
                date: p[0].into(),
                score: p[1].parse().ok()?,
                note: p[2].into(),
            })
        })
        .collect()
}

fn face(score: u8) -> &'static str {
    match score {
        1 => "😞",
        2 => "🙁",
        3 => "😐",
        4 => "🙂",
        _ => "😄",
    }
}

fn main() {
    let a = args();
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("stats");
    match cmd {
        "--help" | "-h" | "help" => {
            println!("mood-tracker — jurnal suasana hati harian");
            println!("  mood-tracker log <1-5> [catatan]   catat mood hari ini");
            println!("  mood-tracker list                 entri terakhir");
            println!("  mood-tracker stats                rata-rata & distribusi");
            println!("  mood-tracker chart                grafik 7 entri terakhir");
        }
        "log" => {
            let Some(score) = a.get(1).and_then(|s| s.parse::<u8>().ok()).filter(|s| (1..=5).contains(s)) else {
                println!("Skor harus 1–5. Contoh: mood-tracker log 4 \"Lumayan\"");
                return;
            };
            let note = a[2.min(a.len())..].join(" ");
            let today = today_string();
            let prefix = format!("{today}|");
            let mut lines = read_lines(Path::new(FILE));
            let had_today = lines.iter().any(|l| l.starts_with(&prefix));
            lines.retain(|l| !l.starts_with(&prefix));
            lines.push(format!("{today}|{score}|{note}"));
            write_lines(Path::new(FILE), &lines).expect("gagal menyimpan");
            println!(
                "Mood hari ini: {} ({}/5) — {}",
                face(score),
                score,
                if had_today { "diperbarui" } else { "tercatat" }
            );
        }
        "list" => {
            let entries = load();
            for e in entries.iter().rev().take(14) {
                println!("{} {} ({}/5)  {}", e.date, face(e.score), e.score, e.note);
            }
            if entries.is_empty() {
                println!("Belum ada entri. Mulai dengan: mood-tracker log 3");
            }
        }
        "chart" => {
            let entries = load();
            if entries.is_empty() {
                println!("Belum ada data untuk grafik.");
                return;
            }
            println!("7 entri terakhir:");
            for e in entries.iter().rev().take(7).rev() {
                println!(
                    "{} {} ({}/5) {}",
                    e.date,
                    face(e.score),
                    e.score,
                    bar(e.score as f64, 5.0, 20)
                );
            }
        }
        "stats" => {
            let entries = load();
            if entries.is_empty() {
                println!("Belum ada data. Catat dulu dengan: mood-tracker log 3");
                return;
            }
            let avg: f64 = entries.iter().map(|e| e.score as f64).sum::<f64>() / entries.len() as f64;
            println!("Total entri: {}  |  Rata-rata: {:.2}/5  {}", entries.len(), avg, face(avg.round().clamp(1.0, 5.0) as u8));
            for score in 1..=5u8 {
                let n = entries.iter().filter(|e| e.score == score).count();
                println!("  {} {} × {:<3} {}", score, face(score), n, bar(n as f64, entries.len() as f64, 24));
            }
            if entries.len() >= 14 {
                let n = entries.len();
                let avg_of = |slice: &[Entry]| -> f64 {
                    slice.iter().map(|e| e.score as f64).sum::<f64>() / slice.len() as f64
                };
                let recent = avg_of(&entries[n - 7..]);
                let prev = avg_of(&entries[n - 14..n - 7]);
                println!("\n7 entri terakhir vs 7 sebelumnya: {recent:.2} vs {prev:.2} ({:+.2})", recent - prev);
            }
            if let Some(last) = entries.last() {
                println!("\nTerakhir: {} — {} ({})", last.date, face(last.score), last.note);
            }
        }
        other => println!("Perintah tak dikenal: {other} (coba --help)"),
    }
}
