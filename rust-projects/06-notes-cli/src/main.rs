//! Notes CLI — catatan teks sederhana dengan judul, isi, dan pencarian.
//! Contoh: notes-cli add "Ide project" "Bikin aplikasi catatan pakai Rust"
//!         notes-cli search rust

use std::collections::HashMap;
use std::path::Path;
use tools_shared::{args, prompt, read_lines, today_string, write_lines};

const FILE: &str = "notes.txt";

struct Note {
    title: String,
    tags: Vec<String>,
    body: String,
}

fn load() -> Vec<Note> {
    let mut notes: Vec<Note> = Vec::new();
    let mut fresh = false; // baris berikutnya boleh jadi baris "Tags: ..."
    for line in read_lines(Path::new(FILE)) {
        if let Some(t) = line.strip_prefix("# ") {
            notes.push(Note {
                title: t.to_string(),
                tags: Vec::new(),
                body: String::new(),
            });
            fresh = true;
        } else if fresh {
            fresh = false;
            if let Some(raw) = line.strip_prefix("Tags: ") {
                if let Some(last) = notes.last_mut() {
                    last.tags = raw
                        .split(',')
                        .map(|s| s.trim().trim_start_matches('#').to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                }
            } else if let Some(last) = notes.last_mut() {
                last.body = line;
            }
        } else if let Some(last) = notes.last_mut() {
            if !last.body.is_empty() {
                last.body.push('\n');
            }
            last.body.push_str(&line);
        }
    }
    notes
}

fn save(notes: &[Note]) {
    let mut lines: Vec<String> = Vec::new();
    for n in notes {
        lines.push(format!("# {}", n.title));
        if !n.tags.is_empty() {
            lines.push(format!("Tags: {}", n.tags.join(", ")));
        }
        if !n.body.is_empty() {
            lines.extend(n.body.lines().map(|l| l.to_string()));
        }
    }
    write_lines(Path::new(FILE), &lines).expect("gagal menyimpan notes.txt");
}

fn main() {
    let a = args();
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("list");
    let mut notes = load();
    match cmd {
        "--help" | "-h" | "help" => {
            println!("notes-cli — catatan teks mini");
            println!("  notes-cli add <judul> [isi...] [--tag x]...  tambah catatan");
            println!("  notes-cli list [--tag x]         daftar judul (bisa difilter tag)");
            println!("  notes-cli tags                   semua tag & jumlahnya");
            println!("  notes-cli tag <nomor> <tag...>   tambah tag ke catatan");
            println!("  notes-cli edit <nomor> [isi...]  ganti isi catatan");
            println!("  notes-cli show <nomor>           tampilkan isi catatan");
            println!("  notes-cli search <kata kunci>    cari di judul & isi");
            println!("  notes-cli delete <nomor>         hapus catatan");
        }
        "add" => {
            let mut tags: Vec<String> = Vec::new();
            let mut positional: Vec<String> = Vec::new();
            let mut i = 1;
            while i < a.len() {
                let w = &a[i];
                if w == "--tag" {
                    if let Some(v) = a.get(i + 1) {
                        tags.push(v.trim_start_matches('#').to_string());
                    }
                    i += 2;
                    continue;
                }
                if let Some(v) = w.strip_prefix("--tag=") {
                    tags.push(v.trim_start_matches('#').to_string());
                    i += 1;
                    continue;
                }
                if !w.starts_with('-') {
                    positional.push(w.clone());
                }
                i += 1;
            }
            if positional.is_empty() {
                println!("Contoh: notes-cli add \"Ide project\" \"isi catatannya\" --tag ide");
                return;
            }
            let title = format!("{} ({})", positional[0], today_string());
            let body = if positional.len() > 1 {
                positional[1..].join(" ")
            } else {
                prompt("Isi catatan: ")
            };
            notes.push(Note { title, tags, body });
            save(&notes);
            println!("Catatan nomor {} disimpan.", notes.len());
        }
        "list" => {
            let tag_filter = a
                .iter()
                .position(|w| w == "--tag")
                .and_then(|i| a.get(i + 1))
                .cloned();
            let mut any = false;
            for (i, n) in notes.iter().enumerate() {
                if let Some(tf) = &tag_filter {
                    if !n.tags.iter().any(|t| t.eq_ignore_ascii_case(tf.trim_start_matches('#'))) {
                        continue;
                    }
                }
                any = true;
                let preview: String = n.body.chars().take(60).collect();
                let tags = if n.tags.is_empty() {
                    String::new()
                } else {
                    format!(" [#{}]", n.tags.join(", #"))
                };
                println!("{}. {} — {}{}", i + 1, n.title, preview, tags);
            }
            if !any {
                println!("Tidak ada catatan yang cocok.");
            }
        }
        "show" => {
            let Some(n) = a.get(1).and_then(|s| s.parse::<usize>().ok()) else {
                println!("Sebutkan nomornya: notes-cli show 1");
                return;
            };
            match notes.get(n - 1) {
                Some(note) => {
                    println!("# {}", note.title);
                    if !note.tags.is_empty() {
                        println!("Tags: {}", note.tags.join(", "));
                    }
                    println!("\n{}", note.body);
                }
                None => println!("Tidak ada catatan nomor {n}."),
            }
        }
        "delete" | "remove" => {
            let Some(n) = a.get(1).and_then(|s| s.parse::<usize>().ok()) else {
                println!("Sebutkan nomornya: notes-cli delete 1");
                return;
            };
            if (1..=notes.len()).contains(&n) {
                let removed = notes.remove(n - 1);
                save(&notes);
                println!("Dihapus: {}", removed.title);
            } else {
                println!("Tidak ada catatan nomor {n}.");
            }
        }
        "search" => {
            let kw = a[1..].join(" ").to_lowercase();
            if kw.trim().is_empty() {
                println!("Kata kunci kosong.");
                return;
            }
            let mut found = 0;
            for (i, n) in notes.iter().enumerate() {
                if n.title.to_lowercase().contains(&kw)
                    || n.body.to_lowercase().contains(&kw)
                    || n.tags.iter().any(|t| t.to_lowercase().contains(&kw))
                {
                    println!("{}. {} — {}", i + 1, n.title, n.body.lines().next().unwrap_or(""));
                    found += 1;
                }
            }
            println!("Ditemukan {found} catatan.");
        }
        "tags" => {
            let mut counts: HashMap<String, usize> = HashMap::new();
            for n in &notes {
                for t in &n.tags {
                    *counts.entry(t.clone()).or_default() += 1;
                }
            }
            if counts.is_empty() {
                println!("Belum ada tag. Tambah dengan --tag pada add, atau perintah tag.");
                return;
            }
            let mut v: Vec<_> = counts.iter().collect();
            v.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
            for (t, n) in v {
                println!("  #{t:<20} x{n}");
            }
        }
        "tag" => {
            let Some(idx) = a.get(1).and_then(|s| s.parse::<usize>().ok()).filter(|n| *n >= 1 && *n <= notes.len()) else {
                println!("Sebutkan nomor catatan valid: notes-cli tag 1 ide kerja");
                return;
            };
            for w in &a[2.min(a.len())..] {
                let t = w.trim_start_matches('#').to_string();
                if !t.is_empty() && !notes[idx - 1].tags.contains(&t) {
                    notes[idx - 1].tags.push(t);
                }
            }
            save(&notes);
            println!("Tag catatan {idx}: {}", notes[idx - 1].tags.join(", "));
        }
        "edit" => {
            let Some(idx) = a.get(1).and_then(|s| s.parse::<usize>().ok()).filter(|n| *n >= 1 && *n <= notes.len()) else {
                println!("Sebutkan nomor catatan valid: notes-cli edit 1 <isi baru>");
                return;
            };
            let body = if a.len() > 2 {
                a[2..].join(" ")
            } else {
                prompt("Isi baru: ")
            };
            notes[idx - 1].body = body;
            save(&notes);
            println!("Catatan {idx} diperbarui.");
        }
        other => println!("Perintah tak dikenal: {other} (coba --help)"),
    }
}
