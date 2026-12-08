//! Password Generator v2 — password acak, passphrase kata, PIN,
//! dan pemeriksa kekuatan password.
//! Contoh: password-generator --length 20 --count 5
//!         password-generator --words 6 --separator "-"
//!         password-generator --pin
//!         password-generator check "katasandi123!"

use tools_shared::{args, flag_value, has_flag, Rng};

fn pick(rng: &mut Rng, charset: &[char]) -> char {
    charset[rng.below(charset.len())]
}

fn make(rng: &mut Rng, length: usize, symbols: bool, ambiguous: bool) -> String {
    let lower: Vec<char> = if ambiguous {
        "abcdefghijklmnopqrstuvwxyz".chars().collect()
    } else {
        "abcdefghijkmnopqrstuvwxyz".chars().collect()
    };
    let upper: Vec<char> = if ambiguous {
        "ABCDEFGHIJKLMNOPQRSTUVWXYZ".chars().collect()
    } else {
        "ABCDEFGHJKLMNPQRSTUVWXYZ".chars().collect()
    };
    let digits: Vec<char> = if ambiguous {
        "0123456789".chars().collect()
    } else {
        "23456789".chars().collect()
    };
    let sym: Vec<char> = "!@#$%^&*()-_=+[]{}<>?".chars().collect();

    let mut pool: Vec<char> = Vec::new();
    pool.extend(&lower);
    pool.extend(&upper);
    pool.extend(&digits);
    if symbols {
        pool.extend(&sym);
    }
    let mut pwd: Vec<char> = vec![pick(rng, &lower), pick(rng, &upper), pick(rng, &digits)];
    if symbols {
        pwd.push(pick(rng, &sym));
    }
    while pwd.len() < length {
        pwd.push(pick(rng, &pool));
    }
    rng.shuffle(&mut pwd);
    pwd.truncate(length);
    pwd.into_iter().collect()
}

const WORDS: &str = "alpha bravo cedar delta ember falcon garnet harbor island jungle karma lagoon maple nutmeg ocean pioneer quartz river solar tundra umbra velvet walnut xenon yarrow zephyr amber birch cobalt dagger eclipse flint glacier harvest indigo jasper kettle lantern mosaic nectar onyx pebble quiver raven saffron topaz urban violet willow yellow zinc atlas beacon cinder dune elm fjord grove hollow iris juniper kestrel linden marble nomad opal prairie ridge sable";
const WORDS_EXTRA: &str = "anchor basket canyon cascade cobble cosmos creek cradle crystal cypress desert glade granite grotto havana apricot";

fn word_list() -> Vec<String> {
    let mut words: Vec<String> = WORDS
        .split_whitespace()
        .map(|w| w.trim_end_matches(|c: char| !c.is_ascii_alphabetic()).to_ascii_lowercase())
        .filter(|w| w.len() >= 3)
        .collect();
    for w in WORDS_EXTRA.split_whitespace() {
        words.push(w.to_ascii_lowercase());
    }
    words.sort();
    words.dedup();
    words
}

fn check_password(pw: &str) -> (f64, String) {
    let mut pool = 0f64;
    if pw.chars().any(|c| c.is_ascii_lowercase()) {
        pool += 26.0;
    }
    if pw.chars().any(|c| c.is_ascii_uppercase()) {
        pool += 26.0;
    }
    if pw.chars().any(|c| c.is_ascii_digit()) {
        pool += 10.0;
    }
    if pw.chars().any(|c| !c.is_ascii_alphanumeric()) {
        pool += 33.0;
    }
    if pool == 0.0 {
        return (0.0, "kosong".into());
    }
    let entropy = (pool as f64).log2() * pw.chars().count() as f64;
    // tebakan per detik asumsi penyerang offline modern
    let guesses = (2f64).powf(entropy) / 2.0;
    let secs = guesses / 1e10;
    let years = secs / 31_557_600.0;
    let verdict = if entropy >= 100.0 {
        format!("sangat kuat (butuh ~{years:.3e} tahun untuk brute-force)")
    } else if entropy >= 70.0 {
        format!("kuat (~{years:.3e} tahun)")
    } else if entropy >= 45.0 {
        format!("sedang (~{years:.3e} tahun) — perpanjang lagi")
    } else if entropy >= 28.0 {
        format!("lemah (~{:.3e} tahun)", years.max(0.0))
    } else {
        "sangat lemah — mudah ditebak, jangan dipakai!".to_string()
    };
    (entropy, verdict)
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("password-generator — password acak, passphrase, PIN, dan cek kekuatan");
        println!("  password-generator [--length N] [--count N] [--no-symbols] [--no-ambiguous]");
        println!("  password-generator --words N [--separator x] [--count N]   passphrase kata");
        println!("  password-generator --pin [--length N]                     PIN digit");
        println!("  password-generator check <password>                       periksa kekuatan");
        return;
    }
    if a.first().map(|s| s.as_str()) == Some("check") {
        let pw = a[1..].join(" ");
        if pw.is_empty() {
            println!("Contoh: password-generator check \"Katasandi123!\"");
            return;
        }
        let (entropy, verdict) = check_password(&pw);
        println!("Password: {pw}");
        println!("Estimasi entropi: {entropy:.0} bit — {verdict}");
        if pw.len() < 8 {
            println!("Panjang < 8 karakter selalu dianggap lemah, berapa pun kombinasinya.");
        }
        return;
    }

    let mut rng = Rng::from_system();
    let count: usize = flag_value(&a, "--count")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1)
        .clamp(1, 100);

    if has_flag(&a, "--pin") {
        let length: usize = flag_value(&a, "--length")
            .and_then(|v| v.parse().ok())
            .unwrap_or(6)
            .clamp(3, 64);
        for _ in 0..count {
            let pin: String = (0..length).map(|_| char::from_digit(rng.below(10) as u32, 10).unwrap()).collect();
            println!("{pin}");
        }
        eprintln!("\nPIN {length} digit: entropi hanya {:.0} bit — cocok untuk kunci perangkat, bukan akun penting.", (10f64).log2() * length as f64);
        return;
    }

    if has_flag(&a, "--words") {
        let n_words: usize = flag_value(&a, "--words")
            .and_then(|v| v.parse().ok())
            .unwrap_or(5)
            .clamp(2, 20);
        let sep = flag_value(&a, "--separator").unwrap_or_else(|| "-".into());
        let words = word_list();
        for _ in 0..count {
            let parts: Vec<String> = (0..n_words).map(|_| words[rng.below(words.len())].clone()).collect();
            println!("{}", parts.join(&sep));
        }
        let entropy = (words.len() as f64).log2() * n_words as f64;
        eprintln!("\nPassphrase {n_words} kata dari daftar {} kata: entropi ~{entropy:.0} bit.", words.len());
        return;
    }

    let length: usize = flag_value(&a, "--length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(16)
        .max(4);
    let symbols = !has_flag(&a, "--no-symbols");
    let no_ambig = has_flag(&a, "--no-ambiguous");
    let pool_size = if no_ambig { 57 } else { 62 } + if symbols { 20 } else { 0 };
    let entropy = (pool_size as f64).log2() * length as f64;
    let strength = if entropy >= 100.0 {
        "sangat kuat"
    } else if entropy >= 70.0 {
        "kuat"
    } else if entropy >= 45.0 {
        "sedang — pertimbangkan lebih panjang"
    } else {
        "lemah — perpanjang passwordmu!"
    };
    for _ in 0..count {
        println!("{}", make(&mut rng, length, symbols, !no_ambig));
    }
    eprintln!("\nEstimasi entropi: {entropy:.0} bit ({strength})");
    eprintln!("Catatan: jangan pakai ulang password yang sama di banyak situs.");
}
