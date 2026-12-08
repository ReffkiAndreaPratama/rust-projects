//! Text Tool — pisau Swiss teks: hitung kata, ganti case, slugify,
//! base64 encode/decode, dan balik teks.
//! Contoh: text-tool count "halo dunia apa kabar"
//!         text-tool case camel HaloDuniaResmi
//!         text-tool slug "Judul Artikel yang Menarik!"
//!         text-tool encode "pesan rahasia"
//!         text-tool decode aGFsbw==

use std::fs;
use tools_shared::{args, flag_value};

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn b64_encode(data: &[u8]) -> String {
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { B64[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { B64[n as usize & 63] as char } else { '=' });
    }
    out
}

fn b64_val(c: u8) -> Option<u32> {
    match c {
        b'A'..=b'Z' => Some((c - b'A') as u32),
        b'a'..=b'z' => Some((c - b'a' + 26) as u32),
        b'0'..=b'9' => Some((c - b'0' + 52) as u32),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

fn b64_decode(s: &str) -> Result<Vec<u8>, String> {
    let clean: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if clean.len() % 4 != 0 {
        return Err("panjang base64 harus kelipatan 4 (termasuk padding =)".into());
    }
    let mut out: Vec<u8> = Vec::new();
    for chunk in clean.chunks(4) {
        let mut vals = [0u32; 4];
        let mut pad = 0usize;
        for (i, &c) in chunk.iter().enumerate() {
            if c == b'=' {
                pad += 1;
                vals[i] = 0;
            } else {
                vals[i] = b64_val(c).ok_or_else(|| format!("karakter base64 tidak valid: {}", c as char))?;
            }
        }
        let n = (vals[0] << 18) | (vals[1] << 12) | (vals[2] << 6) | vals[3];
        out.push((n >> 16) as u8);
        if pad < 2 {
            out.push((n >> 8) as u8);
        }
        if pad < 1 {
            out.push(n as u8);
        }
    }
    Ok(out)
}

/// Pecah teks jadi kata (token alfanumerik), sekaligus pisah camelCase.
fn tokens(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut prev_lower = false;
    for c in text.chars() {
        if c.is_alphanumeric() {
            if c.is_uppercase() && prev_lower && !cur.is_empty() {
                out.push(cur.to_lowercase());
                cur = String::new();
            }
            cur.push(c);
            prev_lower = c.is_lowercase() || c.is_ascii_digit();
        } else {
            if !cur.is_empty() {
                out.push(cur.to_lowercase());
                cur.clear();
            }
            prev_lower = false;
        }
    }
    if !cur.is_empty() {
        out.push(cur.to_lowercase());
    }
    out
}

fn cap_word(w: &str) -> String {
    let mut chars = w.chars();
    match chars.next() {
        Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn convert_case(style: &str, text: &str) -> String {
    let words = tokens(text);
    match style.to_ascii_lowercase().as_str() {
        "upper" | "uppercase" => text.to_uppercase(),
        "lower" | "lowercase" => text.to_lowercase(),
        "title" => text
            .split_whitespace()
            .map(|w| {
                let mut cs = w.chars();
                match cs.next() {
                    Some(f) => f.to_uppercase().collect::<String>() + &cs.as_str().to_lowercase(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
        "camel" | "camelcase" => words
            .iter()
            .enumerate()
            .map(|(i, w)| if i == 0 { w.clone() } else { cap_word(w) })
            .collect(),
        "pascal" => words.iter().map(|w| cap_word(w)).collect(),
        "snake" => words.join("_"),
        "kebab" => words.join("-"),
        "upper_snake" | "screaming" => words.join("_").to_uppercase(),
        _ => text.to_string(),
    }
}

fn main() {
    let a = args();
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("");
    if matches!(cmd, "--help" | "-h" | "help") || cmd.is_empty() {
        println!("text-tool — perkakas teks serbaguna");
        println!("  text-tool count <teks...>            jumlah karakter/kata/baris/kalimat");
        println!("  text-tool case <style> <teks...>     style: upper lower title camel pascal snake kebab upper_snake");
        println!("  text-tool slug <teks...>             buat slug URL");
        println!("  text-tool encode <teks...>           base64 encode");
        println!("  text-tool decode <base64>            base64 decode");
        println!("  text-tool reverse <teks...>          balik teks");
        println!("Semua perintah juga mendukung --file <path> sebagai sumber teks.");
        return;
    }

    let file_text = flag_value(&a, "--file").map(|f| {
        fs::read_to_string(&f).unwrap_or_else(|e| {
            eprintln!("gagal membaca file: {e}");
            String::new()
        })
    });

    // teks input: dari file, atau semua argumen posisi setelah perintah/style
    let mut words: Vec<String> = Vec::new();
    let mut skip_next = false;
    for (i, w) in a.iter().enumerate() {
        if i == 0 {
            continue;
        }
        if skip_next {
            skip_next = false;
            continue;
        }
        if w == "--file" {
            skip_next = true;
            continue;
        }
        if w.starts_with('-') {
            continue;
        }
        words.push(w.clone());
    }

    match cmd {
        "count" | "case" | "slug" | "encode" | "decode" | "reverse" => {
            let text = file_text.unwrap_or_else(|| words.join(" "));
            match cmd {
                "count" => {
                    let chars = text.chars().count();
                    let words_n = text.split_whitespace().count();
                    let lines = if text.is_empty() { 0 } else { text.lines().count() };
                    let sentences = text
                        .split(['.', '!', '?'])
                        .filter(|s| !s.trim().is_empty())
                        .count();
                    println!("karakter : {chars}");
                    println!("byte     : {}", text.len());
                    println!("kata     : {words_n}");
                    println!("baris    : {lines}");
                    println!("kalimat  : {sentences}");
                }
                "case" => {
                    // style = token pertama bila dikenal, selain itu default upper
                    let styles = ["upper", "lower", "title", "camel", "pascal", "snake", "kebab", "upper_snake", "uppercase", "lowercase", "camelcase", "screaming"];
                    let (style, body) = if !words.is_empty()
                        && styles.contains(&words[0].to_ascii_lowercase().as_str())
                    {
                        (words[0].clone(), words[1..].join(" "))
                    } else if file_text_is_some(&a) {
                        ("upper".to_string(), text.clone())
                    } else {
                        ("upper".to_string(), text.clone())
                    };
                    let body = if body.is_empty() { text.clone() } else { body };
                    println!("{}", convert_case(&style, &body));
                }
                "slug" => {
                    let slug: Vec<String> = tokens(&text)
                        .iter()
                        .map(|w| w.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>())
                        .filter(|w| !w.is_empty())
                        .collect();
                    println!("{}", slug.join("-"));
                }
                "encode" => println!("{}", b64_encode(text.as_bytes())),
                "decode" => {
                    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
                    match b64_decode(&compact) {
                        Ok(bytes) => println!("{}", String::from_utf8_lossy(&bytes)),
                        Err(e) => println!("Gagal decode: {e}"),
                    }
                }
                "reverse" => println!("{}", text.chars().rev().collect::<String>()),
                _ => unreachable!(),
            }
        }
        other => println!("Perintah tak dikenal: {other} (coba --help)"),
    }
}

fn file_text_is_some(a: &[String]) -> bool {
    a.iter().any(|w| w == "--file" || w.starts_with("--file="))
}
