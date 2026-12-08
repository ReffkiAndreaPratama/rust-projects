//! Cipher Tool — Caesar & Vigenère (edukasi klasik cipher).
//! Contoh: cipher-tool caesar 3 "Halo dunia"        -> Kdo wired...
//!         cipher-tool caesar 3 "Kdo..." --decrypt
//!         cipher-tool vigenere kunci "pesan rahasia"

use tools_shared::{args, has_flag};

fn shift_char(c: char, shift: i32) -> char {
    if c.is_ascii_uppercase() {
        let base = 'A' as i32;
        let v = (c as i32 - base + shift).rem_euclid(26) + base;
        char::from_u32(v as u32).unwrap_or(c)
    } else if c.is_ascii_lowercase() {
        let base = 'a' as i32;
        let v = (c as i32 - base + shift).rem_euclid(26) + base;
        char::from_u32(v as u32).unwrap_or(c)
    } else {
        c
    }
}

fn caesar(text: &str, shift: i32) -> String {
    text.chars().map(|c| shift_char(c, shift)).collect()
}

fn vigenere(text: &str, key: &str, decrypt: bool) -> String {
    let key_shifts: Vec<i32> = key
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| (c.to_ascii_uppercase() as i32) - ('A' as i32))
        .collect();
    if key_shifts.is_empty() {
        return text.to_string();
    }
    let mut ki = 0usize;
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphabetic() {
            let s = key_shifts[ki % key_shifts.len()];
            out.push(shift_char(c, if decrypt { -s } else { s }));
            ki += 1;
        } else {
            out.push(c);
        }
    }
    out
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("cipher-tool — Caesar & Vigenère");
        println!("  cipher-tool caesar <geser> <teks...> [--decrypt]");
        println!("  cipher-tool vigenere <kunci> <teks...> [--decrypt]");
        return;
    }
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("");
    let decrypt = has_flag(&a, "--decrypt");
    let clean: Vec<String> = a
        .iter()
        .filter(|w| !w.starts_with('-'))
        .cloned()
        .collect();
    // clean[0] = perintah
    match cmd {
        "caesar" => {
            let Some(shift) = clean.get(1).and_then(|s| s.parse::<i32>().ok()) else {
                println!("Contoh: cipher-tool caesar 3 \"Halo dunia\"");
                return;
            };
            let text = clean[2.min(clean.len())..].join(" ");
            println!("{}", caesar(&text, if decrypt { -shift } else { shift }));
        }
        "vigenere" => {
            let Some(key) = clean.get(1) else {
                println!("Contoh: cipher-tool vigenere kunci \"pesan rahasia\"");
                return;
            };
            let text = clean[2.min(clean.len())..].join(" ");
            println!("{}", vigenere(&text, key, decrypt));
        }
        _ => println!("Perintah tak dikenal: '{cmd}' (pakai caesar/vigenere, lihat --help)"),
    }
}
