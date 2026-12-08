//! Memory Match — balik kartu, ingat posisinya, cocokkan semua pasangan.
//! Contoh: memory-match
//!         memory-match --seed 3 --auto

use tools_shared::{args, flag_value, has_flag, prompt, Rng};

const SYMBOLS: [char; 8] = ['🐶', '🐱', '🐭', '🐹', '🐰', '🦊', '🐻', '🐼'];

fn render(deck: &[char], matched: &[bool], revealed: &[usize]) -> String {
    let mut s = String::from("    1  2  3  4\n");
    for row in 0..4 {
        s.push_str(&format!("{}: ", row + 1));
        for col in 0..4 {
            let i = row * 4 + col;
            let cell = if matched[i] || revealed.contains(&i) {
                deck[i].to_string()
            } else {
                "🂠".to_string()
            };
            s.push_str(&format!(" {cell} "));
        }
        s.push('\n');
    }
    s
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("memory-match — cocokkan 8 pasangan kartu (4x4).");
        println!("  Pilih dua kartu dengan nomor 1-16 (posisi baris-kolom dari papan).");
        println!("  --seed N deterministik, --auto demo solver memori sempurna");
        return;
    }
    let mut rng = match flag_value(&a, "--seed").and_then(|v| v.parse::<u64>().ok()) {
        Some(s) => Rng::new(s),
        None => Rng::from_system(),
    };
    let mut deck: Vec<char> = Vec::new();
    for &s in &SYMBOLS {
        deck.push(s);
        deck.push(s);
    }
    rng.shuffle(&mut deck);

    if has_flag(&a, "--auto") {
        let matched = vec![true; 16];
        println!("Solver membuka semua pasangan secara berurutan:");
        for sym in SYMBOLS {
            let pos: Vec<usize> = deck.iter().enumerate().filter(|(_, c)| **c == sym).map(|(i, _)| i).collect();
            println!("  {sym} di posisi {:?} — cocok!", pos.iter().map(|i| i + 1).collect::<Vec<_>>());
        }
        print!("{}", render(&deck, &matched, &[]));
        println!("Selesai dalam 8 gerakan sempurna.");
        return;
    }

    let mut matched = vec![false; 16];
    let mut moves = 0usize;
    let mut matched_pairs = 0usize;
    loop {
        print!("{}", render(&deck, &matched, &[]));
        if matched_pairs == 8 {
            println!("🎉 Semua pasangan cocok dalam {moves} gerakan!");
            return;
        }
        let first_s = prompt("Kartu pertama (1-16, q keluar): ");
        if first_s.trim().eq_ignore_ascii_case("q") {
            println!("Keluar setelah {moves} gerakan.");
            return;
        }
        let Ok(first) = first_s.trim().parse::<usize>() else {
            println!("Ketik angka 1-16 ya.");
            continue;
        };
        if !(1..=16).contains(&first) || matched[first - 1] {
            println!("Nomor tidak valid / sudah terbuka permanen.");
            continue;
        }
        print!("{}", render(&deck, &matched, &[first - 1]));
        println!("Kamu membuka {}.", deck[first - 1]);
        let second_s = prompt("Kartu kedua (1-16): ");
        let Ok(second) = second_s.trim().parse::<usize>() else {
            println!("Ketik angka 1-16 ya — giliran batal, kartu ditutup lagi.");
            continue;
        };
        if !(1..=16).contains(&second) || matched[second - 1] || second == first {
            println!("Pilihan kedua tidak valid — giliran batal.");
            continue;
        }
        moves += 1;
        print!("{}", render(&deck, &matched, &[first - 1, second - 1]));
        if deck[first - 1] == deck[second - 1] {
            matched[first - 1] = true;
            matched[second - 1] = true;
            matched_pairs += 1;
            println!("Cocok! Pasangan {} — tersisa {} pasangan.", deck[first - 1], 8 - matched_pairs);
        } else {
            println!("Tidak cocok ({} vs {}) — ingat posisinya!", deck[first - 1], deck[second - 1]);
        }
    }
}
