//! Wordle clone di terminal — tebak kata 5 huruf dalam 6 kesempatan.
//! Contoh main: wordle-game
//!         wordle-game --word APPLE   (untuk latihan/tes dengan kata pasti)

use std::collections::HashMap;
use std::path::Path;
use tools_shared::{args, flag_value, has_flag, prompt, read_lines, write_lines, Rng};

const STATS_FILE: &str = "wordle-stats.txt";

fn load_stats() -> (usize, usize, usize, usize) {
    let line = read_lines(Path::new(STATS_FILE))
        .into_iter()
        .next()
        .unwrap_or_default();
    let p: Vec<usize> = line.split('|').filter_map(|s| s.parse().ok()).collect();
    match p.len() {
        4 => (p[0], p[1], p[2], p[3]),
        _ => (0, 0, 0, 0),
    }
}

fn record_result(win: bool) {
    let (played, wins, streak, best) = load_stats();
    let new_streak = if win { streak + 1 } else { 0 };
    let rec = (
        played + 1,
        wins + if win { 1 } else { 0 },
        new_streak,
        best.max(new_streak),
    );
    let _ = write_lines(
        Path::new(STATS_FILE),
        &[format!("{}|{}|{}|{}", rec.0, rec.1, rec.2, rec.3)],
    );
}

const WORDS: [&str; 40] = [
    "APPLE", "BRAIN", "CRANE", "DREAM", "EAGLE", "FLAME", "GRAPE", "HEART", "IVORY", "JUICE",
    "KOALA", "LEMON", "MANGO", "NIGHT", "OCEAN", "PIANO", "QUEEN", "RIVER", "STONE", "TIGER",
    "ULTRA", "VIVID", "WATER", "YOUTH", "ZEBRA", "CLOUD", "EMBER", "FROST", "GLOBE", "HONEY",
    "IRISX", "JOLLY", "KARMA", "LUNAR", "MAPLE", "NOBLE", "ONYXQ", "PEARL", "QUILT", "ROBIN",
];

/// 2 = tepat posisi, 1 = ada di kata (belum terpakai), 0 = tidak ada
fn marks_of(target: &str, guess: &str) -> [u8; 5] {
    let t: Vec<char> = target.chars().collect();
    let g: Vec<char> = guess.chars().collect();
    let mut marks = [0u8; 5];
    let mut used = [false; 5];
    for i in 0..5 {
        if g[i] == t[i] {
            marks[i] = 2;
            used[i] = true;
        }
    }
    for i in 0..5 {
        if marks[i] == 2 {
            continue;
        }
        for j in 0..5 {
            if !used[j] && g[i] == t[j] {
                marks[i] = 1;
                used[j] = true;
                break;
            }
        }
    }
    marks
}

fn feedback(target: &str, guess: &str) -> String {
    marks_of(target, guess)
        .iter()
        .map(|m| match m {
            2 => '🟩',
            1 => '🟨',
            _ => '⬜',
        })
        .collect()
}

/// Hard mode: huruf hijau harus tetap di posisi yang sama, huruf kuning/hijau
/// sebelumnya wajib ikut dipakai lagi.
fn hard_ok(target: &str, history: &[String], guess: &str) -> bool {
    let g: Vec<char> = guess.chars().collect();
    let mut required: HashMap<char, usize> = HashMap::new();
    for prev in history {
        let marks = marks_of(target, prev);
        let pc: Vec<char> = prev.chars().collect();
        let mut needed: HashMap<char, usize> = HashMap::new();
        for i in 0..5 {
            if marks[i] == 2 && g[i] != pc[i] {
                return false;
            }
            if marks[i] >= 1 {
                *needed.entry(pc[i]).or_default() += 1;
            }
        }
        for (ch, n) in needed {
            let e = required.entry(ch).or_default();
            *e = (*e).max(n);
        }
    }
    for (ch, n) in required {
        if g.iter().filter(|c| **c == ch).count() < n {
            return false;
        }
    }
    true
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("wordle-game — tebak kata 5 huruf, 6 kesempatan. 🟩 tepat, 🟨 salah posisi, ⬜ tidak ada.");
        println!("  --word <KATA>   pakai kata pasti (5 huruf)");
        println!("  --seed <angka>  buat pilihan kata deterministik (untuk tes)");
        println!("  --attempts <n>  jumlah kesempatan (default 6)");
        println!("  --hard          hard mode: huruf terungkap wajib dipakai lagi");
        println!("[stats] dimainkan/menang/streak tersimpan di wordle-stats.txt");
        return;
    }
    let mut rng = match flag_value(&a, "--seed").and_then(|v| v.parse::<u64>().ok()) {
        Some(s) => Rng::new(s),
        None => Rng::from_system(),
    };
    let target = flag_value(&a, "--word")
        .map(|w| w.to_ascii_uppercase())
        .unwrap_or_else(|| WORDS[rng.below(WORDS.len())].to_string());
    if target.len() != 5 || !target.chars().all(|c| c.is_ascii_alphabetic()) {
        println!("Kata harus tepat 5 huruf A–Z.");
        return;
    }

    let attempts: usize = flag_value(&a, "--attempts")
        .and_then(|v| v.parse().ok())
        .unwrap_or(6)
        .clamp(1, 12);
    let hard = has_flag(&a, "--hard");
    let mut history: Vec<String> = Vec::new();

    println!("Selamat datang di Wordle terminal! Tebak kata 5 huruf (atau 'quit' untuk keluar).");
    for attempt in 1..=attempts {
        let guess = prompt(&format!("Percobaan {attempt}/{attempts}: ")).to_ascii_uppercase();
        if guess == "QUIT" || guess == "Q" || guess.is_empty() {
            println!("Kamu keluar. Kata jawabannya: {target}");
            return;
        }
        if guess.len() != 5 || !guess.chars().all(|c| c.is_ascii_alphabetic()) {
            println!("Harus 5 huruf A–Z ya (percobaan tidak terhitung).");
            // ulangi tanpa mengurangi jatah: sederhanakan dengan attempt manual
            // (loop for tidak bisa mundur — jadi langsung minta lagi di sini)
            let mut g = guess;
            while g.len() != 5 || !g.chars().all(|c| c.is_ascii_alphabetic()) {
                g = prompt("Lagi (5 huruf): ").to_ascii_uppercase();
                if g == "QUIT" {
                    println!("Kamu keluar. Jawaban: {target}");
                    return;
                }
            }
            if hard && !hard_ok(&target, &history, &g) {
                println!("Hard mode: tebakan harus memakai huruf/posisi yang sudah terungkap.");
                continue;
            }
            println!("{} {}", feedback(&target, &g), g);
            if g == target {
                println!("🎉 Benar dalam {attempt} percobaan!");
                record_result(true);
                return;
            }
            history.push(g);
            continue;
        }
        if hard && !hard_ok(&target, &history, &guess) {
            println!("Hard mode: tebakan harus memakai huruf/posisi yang sudah terungkap.");
            continue;
        }
        println!("{} {}", feedback(&target, &guess), guess);
        if guess == target {
            println!("🎉 Benar dalam {attempt} percobaan!");
            record_result(true);
            return;
        }
        history.push(guess);
    }
    record_result(false);
    println!("Kesempatan habis. Kata jawabannya: {target}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feedback_marks() {
        assert_eq!(feedback("APPLE", "APPLE"), "🟩🟩🟩🟩🟩");
        assert_eq!(feedback("APPLE", "PPPPP"), "⬜🟩🟩⬜⬜");
        assert_eq!(feedback("APPLE", "LEMON"), "🟨🟨⬜⬜⬜");
    }
}
