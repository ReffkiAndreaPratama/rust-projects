//! Morse Tool — encode/decode kode Morse, opsional dibunyikan (Windows beep).
//! Contoh: morse-tool encode "Halo dunia"
//!         morse-tool decode ".... .- .-.. --- / -.. ..- -. .. .-"
//!         morse-tool encode SOS --beep

use tools_shared::{args, has_flag};

const MORSE: &[(char, &str)] = &[
    ('A', ".-"), ('B', "-..."), ('C', "-.-."), ('D', "-.."), ('E', "."), ('F', "..-."),
    ('G', "--."), ('H', "...."), ('I', ".."), ('J', ".---"), ('K', "-.-"), ('L', ".-.."),
    ('M', "--"), ('N', "-."), ('O', "---"), ('P', ".--."), ('Q', "--.-"), ('R', ".-."),
    ('S', "..."), ('T', "-"), ('U', "..-"), ('V', "...-"), ('W', ".--"), ('X', "-..-"),
    ('Y', "-.--"), ('Z', "--.."),
    ('0', "-----"), ('1', ".----"), ('2', "..---"), ('3', "...--"), ('4', "....-"),
    ('5', "....."), ('6', "-...."), ('7', "--..."), ('8', "---.."), ('9', "----."),
    ('.', ".-.-.-"), (',', "--..--"), ('?', "..--.."), ('!', "-.-.--"), ('/', "-..-."),
    ('-', "-....-"), ('(', "-.--."), (')', "-.--.-"), ('"', ".-..-."), ('=', "-...-"),
    ('+', ".-.-."), ('@', ".--.-."),
];

fn encode_char(c: char) -> Option<&'static str> {
    let up = c.to_ascii_uppercase();
    MORSE.iter().find(|(ch, _)| *ch == up).map(|(_, code)| *code)
}

fn decode_token(token: &str) -> Option<char> {
    if token == "/" {
        return Some(' ');
    }
    MORSE.iter().find(|(_, code)| *code == token).map(|(ch, _)| *ch)
}

fn encode_text(text: &str) -> String {
    let mut words: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let mut codes: Vec<&str> = Vec::new();
        for c in word.chars() {
            match encode_char(c) {
                Some(code) => codes.push(code),
                None => eprintln!("peringatan: karakter '{c}' tidak ada di tabel Morse, dilewati"),
            }
        }
        words.push(codes.join(" "));
    }
    words.join(" / ")
}

fn beep_morse(code: &str) {
    #[cfg(windows)]
    {
        use std::process::Command;
        for token in code.split(' ') {
            if token == "/" {
                std::thread::sleep(std::time::Duration::from_millis(210));
                continue;
            }
            for sym in token.chars() {
                let dur = if sym == '-' { 270 } else { 90 };
                let _ = Command::new("powershell")
                    .args(["-NoProfile", "-Command", &format!("[console]::beep(700, {dur})")])
                    .status();
                std::thread::sleep(std::time::Duration::from_millis(90));
            }
            std::thread::sleep(std::time::Duration::from_millis(90));
        }
    }
    #[cfg(not(windows))]
    {
        let _ = code;
        eprintln!("--beep hanya didukung di Windows.");
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("morse-tool — kode Morse encode/decode");
        println!("  morse-tool encode <teks...> [--beep]");
        println!("  morse-tool decode <morse...>");
        return;
    }
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("encode");
    let rest: Vec<String> = a[1.min(a.len())..]
        .iter()
        .filter(|w| !w.starts_with('-'))
        .cloned()
        .collect();
    match cmd {
        "encode" => {
            let text = rest.join(" ");
            if text.is_empty() {
                println!("Contoh: morse-tool encode \"Halo dunia\"");
                return;
            }
            let code = encode_text(&text);
            println!("{code}");
            if has_flag(&a, "--beep") {
                beep_morse(&code);
            }
        }
        "decode" => {
            let input = rest.join(" ");
            if input.is_empty() {
                println!("Contoh: morse-tool decode \".... .- .-.. ---\"");
                return;
            }
            let mut out = String::new();
            for token in input.split_whitespace() {
                match decode_token(token) {
                    Some(c) => out.push(c),
                    None => out.push('�'),
                }
            }
            println!("{}", out.trim());
        }
        other => println!("Perintah tak dikenal: {other} (pakai encode/decode)"),
    }
}
