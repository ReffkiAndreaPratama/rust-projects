//! Quiz Trivia — uji pengetahuan umum, opsi diacak, skor di akhir.
//! Contoh: quiz-trivia [--seed 5]

use std::path::Path;
use std::time::Instant;
use tools_shared::{args, flag_value, prompt, read_lines, write_lines, Rng};

const CATEGORIES: [&str; 10] = [
    "rust", "general", "rust", "general", "general", "general", "general", "rust", "general",
    "rust",
];
const BEST_FILE: &str = "quiz-best.txt";

struct Question {
    text: &'static str,
    options: [&'static str; 4],
    correct: usize, // indeks di options asli
}

const QUESTIONS: [Question; 10] = [
    Question { text: "Bahasa pemrograman apa yang terkenal dengan borrow checker dan kepemilikan?", options: ["Go", "Rust", "Python", "Java"], correct: 1 },
    Question { text: "Ibu kota Australia adalah?", options: ["Sydney", "Melbourne", "Canberra", "Perth"], correct: 2 },
    Question { text: "Dalam Rust, `cargo` adalah...", options: ["Editor kode", "Package manager & build tool", "Database", "Sistem operasi"], correct: 1 },
    Question { text: "Planet terdekat dengan Matahari adalah?", options: ["Venus", "Merkurius", "Mars", "Bumi"], correct: 1 },
    Question { text: "Simbol kimia emas adalah?", options: ["Ag", "Fe", "Au", "Gd"], correct: 2 },
    Question { text: "Web browser pertama di dunia dibuat oleh?", options: ["Bill Gates", "Tim Berners-Lee", "Steve Jobs", "Linus Torvalds"], correct: 1 },
    Question { text: "Berapa sisi yang dimiliki heksagon?", options: ["5", "6", "7", "8"], correct: 1 },
    Question { text: "Di Rust, tipe yang bisa berubah nilainya setelah dibuat disebut...", options: ["immutable", "static", "mutable", "constant"], correct: 2 },
    Question { text: "Laut terbesar di dunia adalah?", options: ["Laut Mediterania", "Samudra Atlantik", "Samudra Pasifik", "Laut Cina Selatan"], correct: 2 },
    Question { text: "Fungsi utama `main()` dalam program Rust adalah...", options: ["Entry point program", "Menghapus file", "Memformat kode", "Mengompilasi crate"], correct: 0 },
];

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("quiz-trivia — jawab dengan huruf a/b/c/d. --seed N untuk urutan deterministik.");
        println!("  --category rust|general   filter kategori soal");
        println!("  --count N                 jumlah soal (default semua)");
        return;
    }
    let mut rng = match flag_value(&a, "--seed").and_then(|v| v.parse::<u64>().ok()) {
        Some(s) => Rng::new(s),
        None => Rng::from_system(),
    };
    let category_filter = flag_value(&a, "--category").map(|s| s.to_ascii_lowercase());
    let mut order: Vec<usize> = (0..QUESTIONS.len())
        .filter(|&i| match &category_filter {
            None => true,
            Some(c) => CATEGORIES[i] == c,
        })
        .collect();
    if order.is_empty() {
        println!("Tidak ada soal untuk kategori itu. Pilihan: rust, general.");
        return;
    }
    rng.shuffle(&mut order);
    let count: usize = flag_value(&a, "--count")
        .and_then(|v| v.parse().ok())
        .unwrap_or(order.len())
        .clamp(1, order.len());
    order.truncate(count);
    let total = order.len();
    let quiz_start = Instant::now();

    let mut score = 0usize;
    for (i, qi) in order.iter().enumerate() {
        let q = &QUESTIONS[*qi];
        let mut opts: Vec<(usize, &str)> = q.options.iter().enumerate().map(|(i, o)| (i, *o)).collect();
        rng.shuffle(&mut opts);
        let q_start = Instant::now();
        println!("Soal {}/{}: {}", i + 1, total, q.text);
        for (j, (_, o)) in opts.iter().enumerate() {
            println!("  {}. {}", (b'a' + j as u8) as char, o);
        }
        let ans = prompt("Jawaban (a/b/c/d): ").to_ascii_lowercase();
        let picked = ans.chars().next().and_then(|c| {
            let idx = (c as u32).wrapping_sub('a' as u32) as usize;
            if idx < opts.len() {
                Some(opts[idx].0)
            } else {
                None
            }
        });
        println!("  ({:.1} detik)", q_start.elapsed().as_secs_f64());
        if picked == Some(q.correct) {
            score += 1;
            println!("✅ Benar!");
        } else {
            println!("❌ Salah. Jawaban benar: {}", q.options[q.correct]);
        }
        println!();
    }
    let percent = score * 100 / total.max(1);
    let best: usize = read_lines(Path::new(BEST_FILE))
        .first()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let (best, is_record) = if percent > best {
        let _ = write_lines(Path::new(BEST_FILE), &[percent.to_string()]);
        (percent, true)
    } else {
        (best, false)
    };
    println!(
        "Skor akhir: {score}/{total} ({percent}%) dalam {:.1} detik",
        quiz_start.elapsed().as_secs_f64()
    );
    if is_record {
        println!("🏅 Rekor baru!");
    } else {
        println!("Rekor terbaikmu: {best}%");
    }
    if score == total {
        println!("🏆 Sempurna! Kamu master trivia!");
    } else if percent >= 70 {
        println!("👏 Hebat, hampir sempurna.");
    } else {
        println!("💪 Terus berlatih, coba lagi!");
    }
}
