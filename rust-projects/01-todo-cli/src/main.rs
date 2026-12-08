//! Todo CLI v2 — tugas dengan prioritas, tenggat (due date), dan tag.
//! Data: `todos.txt` (format baru: selesai|prio|due|tag|teks;
//! format lama 3-field tetap bisa dibaca).
//! Contoh: todo-cli add "Laporan" --prio 1 --due 2026-12-31 --tag kerja

use std::path::Path;
use tools_shared::{args, days_since_epoch, parse_date, read_lines, write_lines};

const FILE: &str = "todos.txt";

#[derive(Clone)]
struct Todo {
    done: bool,
    prio: u8,
    due: String,
    tag: String,
    text: String,
}

fn parse_line(line: &str) -> Option<Todo> {
    let p: Vec<&str> = line.splitn(5, '|').collect();
    match p.len() {
        3 => Some(Todo {
            done: p[0] == "1",
            prio: p[1].parse().ok()?,
            due: String::new(),
            tag: String::new(),
            text: p[2].into(),
        }),
        5 => Some(Todo {
            done: p[0] == "1",
            prio: p[1].parse().ok()?,
            due: p[2].into(),
            tag: p[3].into(),
            text: p[4].into(),
        }),
        _ => None,
    }
}

fn load() -> Vec<Todo> {
    read_lines(Path::new(FILE))
        .iter()
        .filter_map(|l| parse_line(l))
        .collect()
}

fn save(todos: &[Todo]) {
    let lines: Vec<String> = todos
        .iter()
        .map(|t| {
            format!(
                "{}|{}|{}|{}|{}",
                if t.done { 1 } else { 0 },
                t.prio,
                t.due,
                t.tag,
                t.text
            )
        })
        .collect();
    write_lines(Path::new(FILE), &lines).expect("gagal menyimpan todos.txt");
}

fn is_overdue(t: &Todo) -> bool {
    if t.done || t.due.is_empty() {
        return false;
    }
    parse_date(&t.due).map(|d| d < days_since_epoch()).unwrap_or(false)
}

/// Pisahkan flag --prio/--due/--tag (bentuk spasi atau =) dari kata teks.
fn extract_flags(words: &[String]) -> (u8, String, String, Vec<String>) {
    let mut prio: u8 = 2;
    let mut due = String::new();
    let mut tag = String::new();
    let mut text: Vec<String> = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let w = &words[i];
        let (name, inline) = match w.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n.to_string(), Some(v.to_string())),
            _ => (w.clone(), None),
        };
        let take_value = |i: &mut usize| -> String {
            if let Some(v) = inline.clone() {
                v
            } else {
                *i += 1;
                words.get(*i).cloned().unwrap_or_default()
            }
        };
        match name.as_str() {
            "--prio" | "-p" => prio = take_value(&mut i).parse().unwrap_or(2).clamp(1, 3),
            "--due" | "-d" => due = take_value(&mut i),
            "--tag" | "-t" => tag = take_value(&mut i),
            _ => {
                if !w.starts_with('-') {
                    text.push(w.clone());
                }
            }
        }
        i += 1;
    }
    (prio, due, tag, text)
}

fn print_help() {
    println!("todo-cli — pengelola tugas dengan prioritas, tenggat, dan tag");
    println!("  todo-cli add <teks> [--prio 1|2|3] [--due YYYY-MM-DD] [--tag x]");
    println!("  todo-cli list [--tag x] [--overdue]       daftar tugas (⚠ = lewat tenggat)");
    println!("  todo-cli done <nomor> | undone <nomor>    tandai selesai / belum");
    println!("  todo-cli edit <nomor> <teks baru...>      ubah isi tugas");
    println!("  todo-cli remove <nomor>                   hapus tugas");
    println!("  todo-cli clear-done                       hapus yang selesai");
}

fn main() {
    let a = args();
    let mut todos = load();
    match a.first().map(|s| s.as_str()) {
        None | Some("list") => {
            let tag_filter = a.iter().position(|w| w == "--tag").and_then(|i| a.get(i + 1)).cloned();
            let overdue_only = a.iter().any(|w| w == "--overdue");
            let mut any = false;
            for (i, t) in todos.iter().enumerate() {
                if let Some(tf) = &tag_filter {
                    if !t.tag.eq_ignore_ascii_case(tf) {
                        continue;
                    }
                }
                if overdue_only && !is_overdue(t) {
                    continue;
                }
                any = true;
                let mark = if t.done { "[x]" } else { "[ ]" };
                let warn = if is_overdue(t) { " ⚠ LEWAT TENGGAT" } else { "" };
                let due = if t.due.is_empty() { String::new() } else { format!(" due:{}", t.due) };
                let tag = if t.tag.is_empty() { String::new() } else { format!(" #{}", t.tag) };
                println!("{}. {mark} (prio {}) {} [{}{}]{warn}", i + 1, t.prio, t.text, due, tag);
            }
            if !any {
                println!("Tidak ada tugas yang cocok.");
            }
        }
        Some("--help") | Some("-h") | Some("help") => print_help(),
        Some("add") => {
            let (prio, due, tag, words) = extract_flags(&a[1..]);
            let text = words.join(" ");
            if text.trim().is_empty() {
                println!("Teks tugas kosong. Contoh: todo-cli add \"Belajar Rust\" --prio 1 --due 2026-12-31");
                return;
            }
            if !due.is_empty() && parse_date(&due).is_none() {
                println!("Format tenggat harus YYYY-MM-DD, dapat: {due}");
                return;
            }
            todos.push(Todo { done: false, prio, due, tag, text });
            save(&todos);
            println!("Ditambahkan sebagai tugas nomor {}.", todos.len());
        }
        Some("edit") => {
            let Some(n) = a.get(1).and_then(|s| s.parse::<usize>().ok()) else {
                println!("Contoh: todo-cli edit 1 <teks baru>");
                return;
            };
            if n == 0 || n > todos.len() {
                println!("Tidak ada tugas nomor {n}.");
                return;
            }
            let (_, _, _, words) = extract_flags(&a[2..]);
            let text = words.join(" ");
            if text.is_empty() {
                println!("Teks baru kosong.");
                return;
            }
            todos[n - 1].text = text;
            save(&todos);
            println!("Tugas nomor {n} diperbarui.");
        }
        Some("done") | Some("undone") | Some("remove") | Some("rm") | Some("delete") => {
            let cmd = a[0].clone();
            let Some(n) = a.get(1).and_then(|s| s.parse::<usize>().ok()) else {
                println!("Sebutkan nomor tugasnya, contoh: todo-cli done 1");
                return;
            };
            if n == 0 || n > todos.len() {
                println!("Tidak ada tugas nomor {n}.");
                return;
            }
            match cmd.as_str() {
                "done" => {
                    todos[n - 1].done = true;
                    println!("Tugas nomor {n} selesai. Kerja bagus!");
                }
                "undone" => {
                    todos[n - 1].done = false;
                    println!("Tugas nomor {n} dibuka lagi.");
                }
                _ => {
                    let removed = todos.remove(n - 1);
                    println!("Dihapus: {}", removed.text);
                }
            }
            save(&todos);
        }
        Some("clear-done") => {
            let before = todos.len();
            todos.retain(|t| !t.done);
            let removed = before - todos.len();
            save(&todos);
            println!("{removed} tugas selesai dibersihkan.");
        }
        Some(other) => {
            println!("Perintah tak dikenal: {other}\n");
            print_help();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_old_and_new_format() {
        let old = parse_line("0|2|Belajar").unwrap();
        assert_eq!(old.text, "Belajar");
        assert!(old.due.is_empty());
        let new = parse_line("1|1|2026-12-31|kerja|Laporan").unwrap();
        assert!(new.done);
        assert_eq!(new.tag, "kerja");
    }

    #[test]
    fn overdue_logic() {
        let t = Todo { done: false, prio: 1, due: "2000-01-01".into(), tag: String::new(), text: "x".into() };
        assert!(is_overdue(&t));
        let done = Todo { done: true, ..t.clone() };
        assert!(!is_overdue(&done));
    }
}
