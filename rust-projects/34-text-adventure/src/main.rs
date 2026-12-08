//! Text Adventure v2 — petualangan bercabang di terminal.
//! Cerita bawaan ada di kode, atau muat dari file JSON dengan --story:
//!
//! ```json
//! [
//!   {"id":"start","title":"Judul","text":"Isi...","gives_key":false,
//!    "choices":[{"label":"Ke kiri","next":"left","needs_key":false}]},
//!   {"id":"left","title":"Akhir","text":"...","choices":[]}
//! ]
//! ```
//!
//! Contoh: text-adventure
//!         text-adventure --story ceritaku.json
//!         text-adventure --auto (jalur pertama sampai ending)

use std::fs;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value, has_flag, prompt};

#[derive(Clone)]
struct Choice {
    label: String,
    next: String,
    needs_key: bool,
}

#[derive(Clone)]
struct Node {
    id: String,
    title: String,
    text: String,
    gives_key: bool,
    choices: Vec<Choice>,
}

fn ch(label: &str, next: &str, needs_key: bool) -> Choice {
    Choice {
        label: label.into(),
        next: next.into(),
        needs_key,
    }
}

fn node(
    id: &str,
    title: &str,
    text: &str,
    gives_key: bool,
    choices: Vec<Choice>,
) -> Node {
    Node {
        id: id.into(),
        title: title.into(),
        text: text.into(),
        gives_key,
        choices,
    }
}

fn builtin_story() -> Vec<Node> {
    vec![
        node(
            "start",
            "Gerbang Hutan",
            "Kamu berdiri di tepi Hutan Kabut. Di tanganmu hanya obor kecil. Dua jalur terbentang: kiri menuju gua gelap, kanan ke sungai berkilau.",
            false,
            vec![
                ch("Masuk gua gelap", "cave", false),
                ch("Menyusuri sungai", "river", false),
            ],
        ),
        node(
            "cave",
            "Gua Gelap",
            "Di dalam gua kamu menemukan peti tua. Isinya kunci perunggu berkilau. Kamu mengambilnya. Dari dalam gua terdengar tetesan air — mungkin jalan keluar lain.",
            true,
            vec![ch("Keluar gua ke hutan", "forest", false)],
        ),
        node(
            "river",
            "Tepi Sungai",
            "Sungai jernih mengalir tenang. Seekor kura-kura tua menatapmu. 'Bawa aku menyeberang,' katanya, 'dan kau akan tahu gerbang rahasia.'",
            false,
            vec![
                ch("Bantu kura-kura menyeberang", "turtle", false),
                ch("Ikuti arus ke hilir", "forest", false),
            ],
        ),
        node(
            "turtle",
            "Hadiah Kura-kura",
            "Kura-kura itu tersenyum dan menunjukkan jalan setapak tersembunyi menuju gerbang batu besar di tengah hutan.",
            false,
            vec![ch("Menuju gerbang batu", "gate", false)],
        ),
        node(
            "forest",
            "Tengah Hutan",
            "Kamu sampai di tengah hutan. Sebuah gerbang batu tua menjulang, dengan lubang kunci perunggu di tengahnya.",
            false,
            vec![
                ch("Buka gerbang dengan kunci perunggu", "win", true),
                ch("Kembali ke gerbang awal", "start", false),
            ],
        ),
        node(
            "gate",
            "Gerbang Batu",
            "Gerbang batu itu sama seperti di tengah hutan — terkunci. Kamu butuh kunci perunggu yang mungkin ada di gua.",
            false,
            vec![
                ch("Buka dengan kunci perunggu", "win", true),
                ch("Pergi ke gua mencari kunci", "cave", false),
            ],
        ),
        node(
            "win",
            "🏆 Menang!",
            "Klik! Gerbang terbuka menampilkan padang bunga matahari dan langit biru. Petualanganmu berakhir dengan bahagia. Terima kasih sudah bermain!",
            false,
            vec![],
        ),
    ]
}

fn load_story(path: &str) -> Option<Vec<Node>> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            println!("Gagal membaca cerita {path}: {e}");
            return None;
        }
    };
    let value = match parse(&text) {
        Ok(v) => v,
        Err(e) => {
            println!("File cerita bukan JSON valid: {e}");
            return None;
        }
    };
    let JsonValue::Arr(items) = value else {
        println!("Format cerita salah: harus berupa array node JSON.");
        return None;
    };
    let mut nodes: Vec<Node> = Vec::new();
    for item in &items {
        let get_str = |key: &str| {
            item.get(key)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        let gives_key = matches!(item.get("gives_key"), Some(JsonValue::Bool(true)));
        let mut choices: Vec<Choice> = Vec::new();
        if let Some(JsonValue::Arr(cs)) = item.get("choices") {
            for c in cs {
                choices.push(Choice {
                    label: c.get("label").and_then(|v| v.as_str()).unwrap_or("?").to_string(),
                    next: c.get("next").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    needs_key: matches!(c.get("needs_key"), Some(JsonValue::Bool(true))),
                });
            }
        }
        nodes.push(Node {
            id: get_str("id"),
            title: get_str("title"),
            text: get_str("text"),
            gives_key,
            choices,
        });
    }
    if nodes.is_empty() || !nodes.iter().any(|n| n.id == "start") {
        println!("Cerita harus punya node dengan id \"start\".");
        return None;
    }
    Some(nodes)
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("text-adventure — petualangan teks bercabang. Ketik nomor pilihan.");
        println!("  --story <file.json>   muat cerita sendiri (format: array node)");
        println!("  --auto                jalankan demo jalur pertama sampai ending");
        return;
    }
    let nodes: Vec<Node> = match flag_value(&a, "--story") {
        Some(path) => match load_story(&path) {
            Some(n) => n,
            None => return,
        },
        None => builtin_story(),
    };
    let auto = has_flag(&a, "--auto");
    let mut current = "start".to_string();
    let mut has_key = false;

    loop {
        let Some(node) = nodes.iter().find(|n| n.id == current) else {
            println!("Cerita berakhir di tempat tak dikenal ('{current}').");
            return;
        };
        let node = node.clone();
        if node.gives_key && !has_key {
            has_key = true;
            println!("[Kamu mendapatkan: Kunci Perunggu 🔑]");
        }
        println!("\n=== {} ===\n{}", node.title, node.text);
        if node.choices.is_empty() {
            println!("\n— TAMAT —");
            return;
        }
        for (i, c) in node.choices.iter().enumerate() {
            println!("  {}. {}", i + 1, c.label);
        }
        let pick: usize = if auto {
            node.choices
                .iter()
                .position(|c| !c.needs_key || has_key)
                .map(|p| p + 1)
                .unwrap_or(1)
        } else {
            loop {
                let s = prompt("Pilih nomor: ");
                if s == "q" || s == "quit" {
                    println!("Keluar dari petualangan.");
                    return;
                }
                if let Ok(n) = s.parse::<usize>() {
                    if (1..=node.choices.len()).contains(&n) {
                        break n;
                    }
                }
                println!("Ketik nomor antara 1 dan {}.", node.choices.len());
            }
        };
        let choice = &node.choices[pick - 1];
        if choice.needs_key && !has_key {
            println!("Terkunci! Kamu butuh Kunci Perunggu. Cari di gua gelap.");
            if auto {
                current = "cave".to_string();
                continue;
            }
            continue;
        }
        current = choice.next.clone();
        if auto && current == "start" {
            current = "cave".to_string();
        }
    }
}
