//! Simon Game — ingat & ulangi urutan warna yang makin panjang.
//! Contoh: simon-game
//!         simon-game --auto   (demo pemain sempurna 5 ronde)

use std::thread::sleep;
use std::time::Duration;
use tools_shared::{args, has_flag, prompt, Rng};

const COLORS: [(&str, &str); 4] = [
    ("merah", "🔴"),
    ("biru", "🔵"),
    ("hijau", "🟢"),
    ("kuning", "🟡"),
];

fn name_of(i: usize) -> &'static str {
    COLORS[i].0
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("simon-game — ingat urutan warna yang ditampilkan");
        println!("  Jawab dengan nomor 1-4, pisah spasi (atau huruf r/b/h/k).");
        println!("  --auto  demo pemain sempurna");
        return;
    }
    let auto = has_flag(&a, "--auto");
    let mut rng = Rng::from_system();
    let mut sequence: Vec<usize> = Vec::new();
    let mut round = 0usize;

    loop {
        round += 1;
        sequence.push(rng.below(4));
        println!("\nRonde {round} — perhatikan urutannya:");
        for (i, &c) in sequence.iter().enumerate() {
            println!("  {}. {} {}", i + 1, COLORS[c].1, COLORS[c].0);
            if !auto {
                sleep(Duration::from_millis(350));
            }
        }

        if auto {
            if round >= 5 {
                println!("Demo selesai: pemain sempurna mencapai ronde 5.");
                return;
            }
            continue;
        }

        let input = prompt("Ulangi urutannya (pisah spasi): ");
        let answers: Vec<usize> = input
            .split_whitespace()
            .filter_map(|t| match t.trim().to_ascii_lowercase().as_str() {
                "1" | "r" | "merah" => Some(0),
                "2" | "b" | "biru" => Some(1),
                "3" | "h" | "hijau" => Some(2),
                "4" | "k" | "kuning" => Some(3),
                _ => None,
            })
            .collect();
        if answers == sequence {
            println!("✅ Benar! Lanjut ronde berikutnya.");
        } else {
            println!(
                "❌ Salah di ronde {round}. Urutan yang benar: {}",
                sequence.iter().map(|&c| name_of(c)).collect::<Vec<_>>().join(" ")
            );
            println!("Skor akhir: {} ronde berhasil.", round - 1);
            return;
        }
    }
}
