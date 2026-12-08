//! Lorem Gen — generator teks lorem ipsum deterministik (seedable).
//! Contoh: lorem-gen --paragraphs 2
//!         lorem-gen --sentences 5 --seed 7
//!         lorem-gen --words 50

use tools_shared::{args, flag_value, has_flag, Rng};

const WORDS: [&str; 64] = [
    "lorem", "ipsum", "dolor", "sit", "amet", "consectetur", "adipiscing", "elit", "sed", "do",
    "eiusmod", "tempor", "incididunt", "ut", "labore", "et", "dolore", "magna", "aliqua", "enim",
    "ad", "minim", "veniam", "quis", "nostrud", "exercitation", "ullamco", "laboris", "nisi",
    "aliquip", "ex", "ea", "commodo", "consequat", "duis", "aute", "irure", "in", "reprehenderit",
    "voluptate", "velit", "esse", "cillum", "eu", "fugiat", "nulla", "pariatur", "excepteur",
    "sint", "occaecat", "cupidatat", "non", "proident", "sunt", "culpa", "qui", "officia",
    "deserunt", "mollit", "anim", "id", "est", "laborum", "perspiciatis",
];

fn sentence(rng: &mut Rng) -> String {
    let n = 5 + rng.below(9); // 5..13 kata
    let mut words: Vec<String> = (0..n).map(|_| WORDS[rng.below(WORDS.len())].to_string()).collect();
    if let Some(first) = words.first_mut() {
        let mut cs = first.chars();
        if let Some(f) = cs.next() {
            *first = f.to_uppercase().collect::<String>() + cs.as_str();
        }
    }
    format!("{}.", words.join(" "))
}

fn paragraph(rng: &mut Rng) -> String {
    let n = 4 + rng.below(4); // 4..7 kalimat
    (0..n).map(|_| sentence(rng)).collect::<Vec<_>>().join(" ")
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("lorem-gen — generator teks lorem ipsum");
        println!("  --paragraphs N   jumlah paragraf (default 1)");
        println!("  --sentences N    jumlah kalimat (mengabaikan paragraphs bila diisi)");
        println!("  --words N        jumlah kata (mengabaikan keduanya bila diisi)");
        println!("  --seed N         deterministik");
        return;
    }
    let mut rng = match flag_value(&a, "--seed").and_then(|v| v.parse::<u64>().ok()) {
        Some(s) => Rng::new(s),
        None => Rng::from_system(),
    };
    if let Some(n) = flag_value(&a, "--words").and_then(|v| v.parse::<usize>().ok()) {
        let text: Vec<&str> = (0..n.max(1)).map(|_| WORDS[rng.below(WORDS.len())]).collect();
        println!("{}", text.join(" "));
        return;
    }
    if let Some(n) = flag_value(&a, "--sentences").and_then(|v| v.parse::<usize>().ok()) {
        for _ in 0..n.max(1) {
            println!("{}", sentence(&mut rng));
        }
        return;
    }
    let paragraphs: usize = flag_value(&a, "--paragraphs")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1)
        .clamp(1, 100);
    for i in 0..paragraphs {
        if i > 0 {
            println!();
        }
        println!("{}", paragraph(&mut rng));
    }
}
