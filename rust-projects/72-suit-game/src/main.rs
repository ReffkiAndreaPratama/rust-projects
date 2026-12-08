//! Suit Game — Gunting Batu Kertas lawan komputer, skor & streak, mode best-of.
//! Contoh: suit-game
//!         suit-game --best-of 3
//!         suit-game --auto 10     (10 ronde otomatis)

use tools_shared::{args, flag_value, has_flag, prompt, Rng};

const CHOICES: [&str; 3] = ["gunting", "batu", "kertas"];

fn normalize(s: &str) -> Option<&'static str> {
    match s.trim().to_ascii_lowercase().as_str() {
        "gunting" | "scissors" | "g" => Some("gunting"),
        "batu" | "rock" | "b" => Some("batu"),
        "kertas" | "paper" | "k" => Some("kertas"),
        _ => None,
    }
}

fn beats(a: &str, b: &str) -> bool {
    matches!(
        (a, b),
        ("gunting", "kertas") | ("kertas", "batu") | ("batu", "gunting")
    )
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("suit-game — gunting batu kertas lawan komputer");
        println!("  suit-game [--best-of N]   main interaktif (ketik gunting/batu/kertas, q keluar)");
        println!("  suit-game --auto <ronde>  simulasi otomatis N ronde");
        return;
    }
    let mut rng = Rng::from_system();
    let auto_n: Option<usize> = flag_value(&a, "--auto").and_then(|v| v.parse().ok());
    let best_of: usize = flag_value(&a, "--best-of")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let target_wins = if best_of > 0 { best_of / 2 + 1 } else { usize::MAX };

    let (mut wins, mut losses, mut draws, mut streak) = (0usize, 0usize, 0usize, 0i32);
    let mut round = 0usize;
    loop {
        round += 1;
        if let Some(n) = auto_n {
            if round > n {
                break;
            }
        }
        let player = if auto_n.is_some() {
            CHOICES[rng.below(3)].to_string()
        } else {
            let input = prompt(&format!(
                "Ronde {round} — gunting/batu/kertas (skor {wins}-{losses}, seri {draws}): "
            ));
            if input.trim().eq_ignore_ascii_case("q") {
                break;
            }
            match normalize(&input) {
                Some(c) => c.to_string(),
                None => {
                    println!("Pilihan tidak dikenal: '{}'", input.trim());
                    continue;
                }
            }
        };
        let computer = CHOICES[rng.below(3)];
        let result = if player == computer {
            draws += 1;
            streak = 0;
            "Seri"
        } else if beats(&player, computer) {
            wins += 1;
            streak += 1;
            "Menang"
        } else {
            losses += 1;
            streak -= 1;
            "Kalah"
        };
        println!("Kamu: {player} vs Komputer: {computer} -> {result}");
        if wins >= target_wins || losses >= target_wins {
            println!(
                "Pertandingan selesai (best-of {best_of}): {} {}",
                if wins > losses { "KAMU MENANG" } else { "komputer menang" },
                format!("{wins}-{losses}")
            );
            break;
        }
        if auto_n.is_none() && best_of == 0 {
            // main bebas: lanjut sampai q
            continue;
        }
    }
    println!("Akhir: menang {wins}, kalah {losses}, seri {draws}, streak {streak:+}.");
}
