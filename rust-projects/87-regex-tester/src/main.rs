//! Regex Tester — uji pola regex terhadap teks: semua kecocokan
//! (beserta capture group bila diminta) atau cek cocok-tidak.
//! Contoh: regex-tester '\d+' "pesan 123 dan 45"
//!         regex-tester --groups '(\w+)@(\w+)' "kirim ke tama@mail.id"
//!         regex-tester --test '^halo.*' "halo dunia"

use tools_shared::{args, flag_value, has_flag};

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("regex-tester <pola> <teks...> [--groups] [--test]");
        println!("  --groups   tampilkan capture group tiap kecocokan");
        println!("  --test     hanya laporkan cocok / tidak (boolean)");
        return;
    }
    // pola = argumen posisi pertama; teks = sisanya (tanpa flag)
    let mut positional: Vec<String> = Vec::new();
    let mut skip = false;
    for w in &a {
        if skip {
            skip = false;
            continue;
        }
        if w == "--text" {
            skip = true;
            continue;
        }
        if !w.starts_with('-') {
            positional.push(w.clone());
        }
    }
    let Some(pattern) = flag_value(&a, "--pattern").or_else(|| positional.first().cloned()) else {
        println!("Contoh: regex-tester '\\d+' \"ada 123 di sini\"");
        return;
    };
    let text_from_flag = flag_value(&a, "--text");
    let text = text_from_flag.unwrap_or_else(|| {
        if positional.first().map(|p| p == &pattern).unwrap_or(false) {
            positional[1.min(positional.len())..].join(" ")
        } else {
            positional.join(" ")
        }
    });
    if text.is_empty() && flag_value(&a, "--text").is_none() && positional.len() < 2 {
        println!("Sebutkan teks yang diuji setelah pola.");
        return;
    }

    let re = match regex::Regex::new(&pattern) {
        Ok(r) => r,
        Err(e) => {
            println!("Pola tidak valid: {e}");
            std::process::exit(1);
        }
    };

    if has_flag(&a, "--test") {
        println!("{}", re.is_match(&text));
        return;
    }

    if has_flag(&a, "--groups") {
        let mut n = 0usize;
        for cap in re.captures_iter(&text) {
            n += 1;
            println!("Kecocokan {n} (rentang {:?}):", cap.get(0).map(|m| (m.start(), m.end())));
            for (i, g) in cap.iter().enumerate() {
                match g {
                    Some(m) => println!("  ${i} = {:?}", m.as_str()),
                    None => println!("  ${i} = (tidak ikut)"),
                }
            }
        }
        if n == 0 {
            println!("Tidak ada kecocokan.");
        }
        return;
    }

    let matches: Vec<_> = re.find_iter(&text).collect();
    if matches.is_empty() {
        println!("Tidak ada kecocokan.");
        return;
    }
    for (i, m) in matches.iter().enumerate() {
        println!("Kecocokan {}: {:?} (rentang {}..{})", i + 1, m.as_str(), m.start(), m.end());
    }
    println!("Total: {} kecocokan.", matches.len());
}
