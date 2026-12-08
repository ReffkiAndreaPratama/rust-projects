//! Hash Tool — checksum SHA-256/SHA-512 file, folder (rekursif), atau teks.
//! Contoh: hash-tool file.zip
//!         hash-tool --algo sha512 folder-proyek
//!         hash-tool --string "halo dunia"
//!         hash-tool --verify file.zip <hash-hex>

use sha2::{Digest, Sha256, Sha512};
use std::fs;
use std::io::Read;
use std::path::Path;
use tools_shared::{args, flag_value, has_flag, walk_files};

fn hash_bytes(algo256: bool, data: &[u8]) -> String {
    if algo256 {
        format!("{:x}", Sha256::digest(data))
    } else {
        format!("{:x}", Sha512::digest(data))
    }
}

fn hash_file(algo256: bool, path: &Path) -> std::io::Result<String> {
    let mut f = fs::File::open(path)?;
    let mut buf = [0u8; 8192];
    // dua hasher dibaca bersamaan per chunk agar hemat waktu baca
    let mut h256 = Sha256::new();
    let mut h512 = Sha512::new();
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h256.update(&buf[..n]);
        h512.update(&buf[..n]);
    }
    Ok(if algo256 {
        format!("{:x}", h256.finalize())
    } else {
        format!("{:x}", h512.finalize())
    })
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("hash-tool — checksum file/folder/teks");
        println!("  hash-tool <file|folder> [...] [--algo sha256|sha512]");
        println!("  hash-tool --string \"<teks>\" [--algo ...]");
        println!("  hash-tool --verify <file> <hash-hex> [--algo ...]");
        return;
    }
    let algo = flag_value(&a, "--algo").unwrap_or_else(|| "sha256".into());
    let algo256 = match algo.to_ascii_lowercase().as_str() {
        "sha256" => true,
        "sha512" => false,
        other => {
            println!("Algoritma tidak dikenal: {other} (pilihan: sha256, sha512)");
            return;
        }
    };

    if let Some(text) = flag_value(&a, "--string") {
        println!("{}  (teks: {:?})", hash_bytes(algo256, text.as_bytes()), text);
        return;
    }

    // positional: lewati nilai dari flag --algo/--verify
    let mut positional: Vec<String> = Vec::new();
    let mut skip = false;
    for w in &a {
        if skip {
            skip = false;
            continue;
        }
        if w == "--algo" || w == "--string" {
            skip = true;
            continue;
        }
        if !w.starts_with('-') {
            positional.push(w.clone());
        }
    }

    if has_flag(&a, "--verify") {
        let (Some(file), Some(expected)) = (positional.first(), positional.get(1)) else {
            println!("Contoh: hash-tool --verify file.zip <hash-hex>");
            return;
        };
        match hash_file(algo256, Path::new(file)) {
            Ok(got) => {
                if got.eq_ignore_ascii_case(expected.trim()) {
                    println!("OK: {file} cocok ({got})");
                } else {
                    println!("MISMATCH: {file}\n  dihitung : {got}\n  diharapkan: {expected}");
                    std::process::exit(1);
                }
            }
            Err(e) => println!("Gagal membaca {file}: {e}"),
        }
        return;
    }

    if positional.is_empty() {
        println!("Sebutkan file/folder. Contoh: hash-tool file.zip");
        return;
    }
    for target in &positional {
        let p = Path::new(target);
        if p.is_dir() {
            for f in walk_files(p) {
                match hash_file(algo256, &f) {
                    Ok(h) => println!("{h}  {}", f.display()),
                    Err(e) => eprintln!("peringatan: {} ({e})", f.display()),
                }
            }
        } else {
            match hash_file(algo256, p) {
                Ok(h) => println!("{h}  {}", p.display()),
                Err(e) => println!("Gagal membaca {target}: {e}"),
            }
        }
    }
}
