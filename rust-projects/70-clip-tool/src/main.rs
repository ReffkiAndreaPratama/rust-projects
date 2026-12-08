//! Clip Tool (Windows) — salin/tempel clipboard teks via PowerShell.
//! Contoh: clip-tool copy "halo clipboard"
//!         clip-tool paste
//!         clip-tool copy-file catatan.txt
//!         clip-tool save salinan.txt

use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};
use tools_shared::args;

#[cfg(windows)]
fn set_clipboard(text: &str) -> bool {
    let child = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Set-Clipboard -Value ([Console]::In.ReadToEnd())",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else { return false };
    if let Some(stdin) = child.stdin.as_mut() {
        let _ = stdin.write_all(text.as_bytes());
    }
    child.wait().map(|s| s.success()).unwrap_or(false)
}

#[cfg(not(windows))]
fn set_clipboard(_text: &str) -> bool {
    false
}

#[cfg(windows)]
fn get_clipboard() -> Option<String> {
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", "Get-Clipboard -Raw"])
        .output()
        .ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        None
    }
}

#[cfg(not(windows))]
fn get_clipboard() -> Option<String> {
    None
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("clip-tool — clipboard Windows (teks)");
        println!("  clip-tool copy <teks...>       salin teks ke clipboard");
        println!("  clip-tool paste                tampilkan isi clipboard");
        println!("  clip-tool copy-file <path>     salin isi file teks ke clipboard");
        println!("  clip-tool save <path>          simpan isi clipboard ke file");
        return;
    }
    #[cfg(not(windows))]
    {
        println!("clip-tool versi ini hanya untuk Windows (PowerShell clipboard).");
        return;
    }
    #[cfg(windows)]
    {
        let cmd = a.first().map(|s| s.as_str()).unwrap_or("");
        match cmd {
            "copy" => {
                let text = a[1..].join(" ");
                if text.is_empty() {
                    println!("Contoh: clip-tool copy \"halo clipboard\"");
                    return;
                }
                println!(
                    "{} {} karakter ke clipboard.",
                    if set_clipboard(&text) { "Disalin" } else { "Gagal menyalin" },
                    text.chars().count()
                );
            }
            "paste" => match get_clipboard() {
                Some(t) => print!("{t}"),
                None => println!("Gagal membaca clipboard."),
            },
            "copy-file" => {
                let Some(path) = a.get(1) else {
                    println!("Contoh: clip-tool copy-file catatan.txt");
                    return;
                };
                match fs::read_to_string(path) {
                    Ok(text) => {
                        println!(
                            "{} ({} karakter dari {}).",
                            if set_clipboard(&text) { "Disalin" } else { "Gagal menyalin" },
                            text.chars().count(),
                            path
                        )
                    }
                    Err(e) => println!("Gagal membaca {path}: {e}"),
                }
            }
            "save" => {
                let Some(path) = a.get(1) else {
                    println!("Contoh: clip-tool save salinan.txt");
                    return;
                };
                match get_clipboard() {
                    Some(t) => match fs::write(path, &t) {
                        Ok(()) => println!("Isi clipboard disimpan ke {path}."),
                        Err(e) => println!("Gagal menulis {path}: {e}"),
                    },
                    None => println!("Gagal membaca clipboard."),
                }
            }
            _ => println!("Perintah tak dikenal: '{cmd}' (pakai copy/paste/copy-file/save)"),
        }
    }
}
