//! Geography Quiz — tebak ibu kota (atau sebaliknya) dari daftar negara.
//! Contoh: geography-quiz --count 8
//!         geography-quiz --reverse --auto

use tools_shared::{args, flag_value, has_flag, prompt, Rng};

const COUNTRIES: [(&str, &str); 24] = [
    ("Indonesia", "Jakarta"),
    ("Malaysia", "Kuala Lumpur"),
    ("Singapura", "Singapura"),
    ("Thailand", "Bangkok"),
    ("Vietnam", "Hanoi"),
    ("Filipina", "Manila"),
    ("Jepang", "Tokyo"),
    ("Korea Selatan", "Seoul"),
    ("Tiongkok", "Beijing"),
    ("India", "New Delhi"),
    ("Australia", "Canberra"),
    ("Selandia Baru", "Wellington"),
    ("Amerika Serikat", "Washington DC"),
    ("Kanada", "Ottawa"),
    ("Brasil", "Brasilia"),
    ("Argentina", "Buenos Aires"),
    ("Mesir", "Kairo"),
    ("Nigeria", "Abuja"),
    ("Kenya", "Nairobi"),
    ("Afrika Selatan", "Pretoria"),
    ("Inggris", "London"),
    ("Prancis", "Paris"),
    ("Jerman", "Berlin"),
    ("Italia", "Roma"),
];

fn normalize(s: &str) -> String {
    s.trim().to_ascii_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("geography-quiz — tebak ibu kota dunia");
        println!("  --reverse     tanya negara dari ibu kotanya");
        println!("  --count N     jumlah soal (default 10)");
        println!("  --seed N      deterministik");
        println!("  --auto        demo jawaban sempurna");
        return;
    }
    let mut rng = match flag_value(&a, "--seed").and_then(|v| v.parse::<u64>().ok()) {
        Some(s) => Rng::new(s),
        None => Rng::from_system(),
    };
    let reverse = has_flag(&a, "--reverse");
    let auto = has_flag(&a, "--auto");
    let count: usize = flag_value(&a, "--count")
        .and_then(|v| v.parse().ok())
        .unwrap_or(10)
        .clamp(1, COUNTRIES.len());
    let mut indices: Vec<usize> = (0..COUNTRIES.len()).collect();
    rng.shuffle(&mut indices);
    indices.truncate(count);

    let mut correct = 0usize;
    for (i, &ci) in indices.iter().enumerate() {
        let (country, capital) = COUNTRIES[ci];
        let (question, answer) = if reverse {
            (format!("Negara apa ibu kota {capital}?"), country)
        } else {
            (format!("Apa ibu kota {country}?"), capital)
        };
        if auto {
            println!("Soal {}: {question} -> {answer} (otomatis)", i + 1);
            correct += 1;
            continue;
        }
        let input = prompt(&format!("Soal {}/{}: {question} ", i + 1, count));
        if normalize(&input) == normalize(answer) {
            correct += 1;
            println!("  ✅ Benar!");
        } else {
            println!("  ❌ Salah — jawabannya: {answer}");
        }
    }
    println!("\nSkor: {correct}/{count}");
}
