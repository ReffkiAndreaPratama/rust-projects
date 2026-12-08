//! Beres — CLI untuk membereskan folder.
//!
//! Perintah:
//!   beres stats    [folder]              ringkasan isi folder
//!   beres tree     [folder] [--depth N]  pohon folder sampai kedalaman N
//!   beres dupe     [folder]              cari file yang isinya sama persis
//!   beres organize [folder] [--apply]    pindah file level atas ke folder kategori
//!   beres clean    [folder] [--apply]    hapus folder kosong
//!
//! `organize` dan `clean` bersifat dry-run secara default:
//! tanpa `--apply`, tidak ada file yang diubah.

mod commands;
mod util;
mod walk;

use std::env;
use std::error::Error;
use std::path::PathBuf;
use std::process::exit;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    println!(
        "Beres {VERSION} — CLI untuk membereskan folder\n\
         \n\
         PENGGUNAAN:\n\
         \x20 beres <perintah> [folder] [opsi]\n\
         \n\
         PERINTAH:\n\
         \x20 stats     [folder]              Ringkasan: jumlah file, ukuran, kategori, file terbesar\n\
         \x20 tree      [folder] [--depth N]  Tampilkan pohon folder (default: semua kedalaman)\n\
         \x20 dupe      [folder]              Cari file duplikat berdasarkan isi (hash)\n\
         \x20 organize  [folder] [--apply]    Pindah file level atas ke Images/Docs/Audio/Video/Archives/Code/Others\n\
         \x20 clean     [folder] [--apply]    Hapus folder kosong\n\
         \x20 watch     [folder] [--interval N]  Pantau & rapikan otomatis (polling)\n\
         \x20 undo      [folder]             Batalkan organize terakhir\n\
         \n\
         OPSI:\n\
         \x20 --apply       Benar-benar mengeksekusi organize/clean (default: pratinjau/dry-run)\n\
         \x20 --depth N     Batasi kedalaman tree (juga bisa --depth=N)\n\
         \x20 --help, -h    Tampilkan bantuan ini\n\
         \x20 --version     Tampilkan versi\n\
         \n\
         CONTOH:\n\
         \x20 beres stats C:\\Users\\kamu\\Downloads\n\
         \x20 beres dupe .\n\
         \x20 beres organize Downloads            (pratinjau)\n\
         \x20 beres organize Downloads --apply    (benar-benar dipindah)\n\
         \x20 beres tree . --depth 2"
    );
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

/// Parse argumen setelah nama perintah.
/// Mengembalikan (folder, depth). Folder default "." dan argumen
/// pertama yang bukan flag yang dipakai sebagai folder.
fn parse_args(args: &[String]) -> (PathBuf, Option<usize>, Option<u64>) {
    let mut dir: Option<PathBuf> = None;
    let mut depth: Option<usize> = None;
    let mut interval: Option<u64> = None;
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if arg == "--depth" {
            if i + 1 < args.len() {
                depth = args[i + 1].parse().ok();
                i += 1;
            }
        } else if arg == "--interval" {
            if i + 1 < args.len() {
                interval = args[i + 1].parse().ok();
                i += 1;
            }
        } else if let Some(value) = arg.strip_prefix("--interval=") {
            interval = value.parse().ok();
        } else if let Some(value) = arg.strip_prefix("--depth=") {
            depth = value.parse().ok();
        } else if arg.starts_with('-') {
            // flag lain (--apply, --dry-run, dst.) diabaikan di sini
        } else if dir.is_none() {
            dir = Some(PathBuf::from(arg));
        }
        i += 1;
    }
    (dir.unwrap_or_else(|| PathBuf::from(".")), depth, interval)
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_help();
        return Ok(());
    }
    let rest = &args[2..];
    let (dir, depth, interval) = parse_args(rest);
    let apply = has_flag(rest, "--apply") || has_flag(rest, "--yes");
    let json = has_flag(rest, "--json");

    match args[1].as_str() {
        "help" | "--help" | "-h" => {
            print_help();
            Ok(())
        }
        "version" | "--version" | "-V" => {
            println!("beres {VERSION}");
            Ok(())
        }
        "stats" => commands::stats(&dir, json),
        "tree" => commands::tree(&dir, depth),
        "dupe" => commands::dupe(&dir, json),
        "organize" => commands::organize(&dir, apply),
        "clean" => commands::clean(&dir, apply),
        "watch" => commands::watch(&dir, interval.unwrap_or(5)),
        "undo" => commands::undo(&dir),
        other => {
            eprintln!("perintah tidak dikenal: {other}\n");
            print_help();
            Err(format!("perintah tidak dikenal: {other}").into())
        }
    }
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        exit(1);
    }
}
