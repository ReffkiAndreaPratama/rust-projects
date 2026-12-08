//! Math Drill — latihan aritmetika cepat dengan skor & waktu.
//! Contoh: math-drill --op mul --count 10
//!         math-drill --auto   (demo jawaban sempurna)

use std::time::Instant;
use tools_shared::{args, flag_value, has_flag, prompt, Rng};

struct Question {
    text: String,
    answer: f64,
}

fn make_question(rng: &mut Rng, op: &str) -> Question {
    let op = if op == "mix" || op.is_empty() {
        ["add", "sub", "mul", "div"][rng.below(4)]
    } else {
        op
    };
    match op {
        "sub" => {
            let (a, b) = (rng.below(100) as i64 + 10, rng.below(100) as i64);
            let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
            Question {
                text: format!("{hi} - {lo}"),
                answer: (hi - lo) as f64,
            }
        }
        "mul" => {
            let (a, b) = (rng.below(20) as i64 + 2, rng.below(20) as i64 + 2);
            Question {
                text: format!("{a} × {b}"),
                answer: (a * b) as f64,
            }
        }
        "div" => {
            let b = (rng.below(12) as i64) + 2;
            let q = (rng.below(20) as i64) + 1;
            Question {
                text: format!("{} ÷ {b}", q * b),
                answer: q as f64,
            }
        }
        _ => {
            let (a, b) = (rng.below(200) as i64, rng.below(200) as i64);
            Question {
                text: format!("{a} + {b}"),
                answer: (a + b) as f64,
            }
        }
    }
}

fn fmt_answer(v: f64) -> String {
    if v == v.trunc() && v.abs() < 9e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("math-drill — latihan hitung cepat");
        println!("  --op add|sub|mul|div|mix   operasi (default mix)");
        println!("  --count N                  jumlah soal (default 10)");
        println!("  --seed N                   deterministik");
        println!("  --auto                     demo jawaban sempurna");
        return;
    }
    let op = flag_value(&a, "--op").unwrap_or_else(|| "mix".into()).to_ascii_lowercase();
    let count: usize = flag_value(&a, "--count")
        .and_then(|v| v.parse().ok())
        .unwrap_or(10)
        .clamp(1, 1000);
    let mut rng = match flag_value(&a, "--seed").and_then(|v| v.parse::<u64>().ok()) {
        Some(s) => Rng::new(s),
        None => Rng::from_system(),
    };
    let auto = has_flag(&a, "--auto");
    let questions: Vec<Question> = (0..count).map(|_| make_question(&mut rng, &op)).collect();

    let start = Instant::now();
    let mut correct = 0usize;
    for (i, q) in questions.iter().enumerate() {
        if auto {
            println!("Soal {}: {} = {} (otomatis)", i + 1, q.text, fmt_answer(q.answer));
            correct += 1;
            continue;
        }
        let input = prompt(&format!("Soal {}/{}: {} = ", i + 1, count, q.text));
        match input.trim().replace(',', ".").parse::<f64>() {
            Ok(v) if (v - q.answer).abs() < 0.001 => {
                correct += 1;
                println!("  ✅");
            }
            _ => println!("  ❌ (jawaban: {})", fmt_answer(q.answer)),
        }
    }
    let secs = start.elapsed().as_secs_f64();
    if auto {
        println!("Demo selesai: {correct}/{count} benar (otomatis).");
    } else {
        println!(
            "\nSkor: {correct}/{count} ({:.0}%) dalam {secs:.1} detik",
            correct as f64 / count as f64 * 100.0
        );
    }
}
