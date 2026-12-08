//! Hangman — tebak kata huruf demi huruf sebelum gambarnya lengkap.
//! Contoh: hangman-game
//!         hangman-game --auto --word RUST

use std::collections::HashSet;
use tools_shared::{args, flag_value, has_flag, prompt, Rng};

const WORDS: [&str; 24] = [
    "KOMPUTER", "PROGRAM", "JENDELA", "PELANGI", "GUNUNG", "SUNGAI", "HUTAN", "SAMUDRA",
    "KUPUKUPU", "KELINCI", "MATAHARI", "BULAN", "BINTANG", "HUJAN", "PETIR", "BADAI",
    "JEMBATAN", "ISTANA", "PERPUSTAKAAN", "SEKOLAH", "SAHABAT", "PETUALANG", "PESAWAT", "KERETA",
];

const STAGES: [&str; 8] = [
    "  +---+\n  |   |\n      |\n      |\n      |\n      |\n=========",
    "  +---+\n  |   |\n  O   |\n      |\n      |\n      |\n=========",
    "  +---+\n  |   |\n  O   |\n  |   |\n      |\n      |\n=========",
    "  +---+\n  |   |\n  O   |\n /|   |\n      |\n      |\n=========",
    "  +---+\n  |   |\n  O   |\n /|\\  |\n      |\n      |\n=========",
    "  +---+\n  |   |\n  O   |\n /|\\  |\n /    |\n      |\n=========",
    "  +---+\n  |   |\n  O   |\n /|\\  |\n / \\  |\n      |\n=========",
    "  +---+\n  |   |\n  O   |\n /|\\  |\n / \\  |\n      |\n=========\n  GAME OVER",
];

fn display_word(target: &str, guessed: &HashSet<char>) -> String {
    target
        .chars()
        .map(|c| if guessed.contains(&c) { c.to_string() } else { "_".to_string() })
        .collect::<Vec<_>>()
        .join(" ")
}

fn run_auto(target: &str, lives: usize) -> bool {
    // Solver berbasis kandidat: saring kata kamus yang konsisten dengan
    // huruf yang sudah terungkap/salah, lalu tebak huruf yang paling
    // sering muncul di kandidat tersisa. Kata di luar kamus memakai
    // pola yang sama semampunya (kandidat kosong -> frekuensi global).
    let mut guessed: HashSet<char> = HashSet::new();
    let mut wrong = 0usize;
    loop {
        if wrong >= lives || target.chars().all(|c| guessed.contains(&c)) {
            break;
        }
        let wrong_letters: HashSet<char> =
            guessed.iter().copied().filter(|c| !target.contains(*c)).collect();
        let known: HashSet<char> =
            guessed.iter().copied().filter(|c| target.contains(*c)).collect();
        let tchars: Vec<char> = target.chars().collect();
        let candidates: Vec<&&str> = WORDS
            .iter()
            .filter(|w| {
                let wc: Vec<char> = w.chars().collect();
                wc.len() == tchars.len()
                    && wc.iter().enumerate().all(|(i, c)| {
                        !wrong_letters.contains(c)
                            && (!known.contains(&tchars[i]) || wc[i] == tchars[i])
                    })
            })
            .collect();
        let next_letter: Option<char> = {
            let mut best: Option<(char, usize)> = None;
            for ch in 'A'..='Z' {
                if guessed.contains(&ch) {
                    continue;
                }
                let n = candidates.iter().filter(|w| w.contains(ch)).count();
                if best.map(|(_, bn)| n > bn).unwrap_or(true) {
                    best = Some((ch, n));
                }
            }
            match best {
                Some((ch, n)) if n > 0 => Some(ch),
                _ => {
                    // fallback: frekuensi global di seluruh kamus
                    let mut freq = [0usize; 26];
                    for w in WORDS {
                        for c in w.chars() {
                            if c.is_ascii_uppercase() {
                                freq[(c as u8 - b'A') as usize] += 1;
                            }
                        }
                    }
                    ('A'..='Z')
                        .filter(|c| !guessed.contains(c))
                        .max_by_key(|c| freq[(*c as u8 - b'A') as usize])
                }
            }
        };
        let Some(ch) = next_letter else { break };
        guessed.insert(ch);
        if !target.contains(ch) {
            wrong += 1;
        }
        println!("tebak {ch}: {} (salah {wrong}/{lives})", display_word(target, &guessed));
    }
    target.chars().all(|c| guessed.contains(&c))
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("hangman-game — tebak kata huruf demi huruf");
        println!("  --word <KATA>  kata pasti (untuk latihan/tes)");
        println!("  --seed N       pilihan kata deterministik");
        println!("  --lives N      nyawa sebelum kalah (default 7, maks 7)");
        println!("  --auto         demo komputer menebak dengan strategi huruf tersering");
        return;
    }
    let mut rng = match flag_value(&a, "--seed").and_then(|v| v.parse::<u64>().ok()) {
        Some(s) => Rng::new(s),
        None => Rng::from_system(),
    };
    let target = flag_value(&a, "--word")
        .map(|w| w.to_ascii_uppercase())
        .unwrap_or_else(|| WORDS[rng.below(WORDS.len())].to_string());
    if target.is_empty() || !target.chars().all(|c| c.is_ascii_alphabetic()) {
        println!("Kata harus berupa huruf A–Z.");
        return;
    }
    let lives: usize = flag_value(&a, "--lives")
        .and_then(|v| v.parse().ok())
        .unwrap_or(7)
        .clamp(1, 7);

    if has_flag(&a, "--auto") {
        let won = run_auto(&target, lives);
        println!("\nKata: {target} — {}", if won { "komputer MENANG" } else { "komputer kalah" });
        return;
    }

    let mut guessed: HashSet<char> = HashSet::new();
    let mut wrong = 0usize;
    loop {
        let stage = (wrong * 7 / lives.max(1)).min(7);
        println!("\n{}\nKata: {}", STAGES[stage], display_word(&target, &guessed));
        println!("Tebakan salah tersisa: {} | Sudah ditebak: {}", lives - wrong, guessed.iter().collect::<Vec<_>>().iter().map(|c| c.to_string()).collect::<Vec<_>>().join(", "));
        if target.chars().all(|c| guessed.contains(&c)) {
            println!("🎉 Kamu menang! Katanya memang {target}.");
            return;
        }
        if wrong >= lives {
            println!("Kamu kalah. Katanya: {target}");
            return;
        }
        let input = prompt("Huruf: ").trim().to_ascii_uppercase();
        if input == "QUIT" || input == "Q" {
            println!("Keluar. Katanya: {target}");
            return;
        }
        let Some(ch) = input.chars().next().filter(|c| c.is_ascii_alphabetic()) else {
            println!("Ketik satu huruf A–Z ya.");
            continue;
        };
        if !guessed.insert(ch) {
            println!("Huruf {ch} sudah pernah ditebak.");
            continue;
        }
        if !target.contains(ch) {
            wrong += 1;
            println!("Tidak ada huruf {ch}.");
        } else {
            println!("Ada huruf {ch}!");
        }
    }
}
