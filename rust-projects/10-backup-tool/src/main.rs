//! Backup Tool — snapshot folder bertimestamp + manifest checksum, bisa restore.
//! Contoh: backup-tool backup <folder-src> [folder-tujuan-backup]
//!         backup-tool restore <folder-backup> <folder-tujuan>

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use tools_shared::{
    args, file_size, has_flag, hash_file, read_lines, seconds_today, today_string, walk_files,
    write_lines,
};

fn list_snapshots(root: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = match fs::read_dir(root) {
        Ok(rd) => rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_dir()
                    && p.file_name()
                        .map(|n| n.to_string_lossy().starts_with("backup-"))
                        .unwrap_or(false)
            })
            .collect(),
        Err(_) => Vec::new(),
    };
    v.sort();
    v
}

fn load_manifest(dir: &Path) -> HashMap<String, String> {
    read_lines(&dir.join("MANIFEST.txt"))
        .iter()
        .filter_map(|l| {
            let p: Vec<&str> = l.splitn(3, '|').collect();
            if p.len() < 3 {
                return None;
            }
            Some((p[0].to_string(), p[2].to_string()))
        })
        .collect()
}

fn stamp() -> String {
    let s = seconds_today();
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() % 1000)
        .unwrap_or(0);
    format!(
        "{}-{:02}{:02}{:02}-{:03}",
        today_string(),
        s / 3600,
        (s % 3600) / 60,
        s % 60,
        millis
    )
}

fn main() {
    let a = args();
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "--help" | "-h" | "help" => {
            println!("backup-tool — snapshot folder + manifest checksum");
            println!("  backup-tool backup <src> [folder-backup] [--incremental]  buat snapshot");
            println!("  backup-tool list [folder-backup]            daftar snapshot");
            println!("  backup-tool verify <backup>                 cek checksum vs manifest");
            println!("  backup-tool restore <backup> <tujuan>       kembalikan dari snapshot");
        }
        "backup" => {
            let positional: Vec<&String> =
                a[1..].iter().filter(|w| !w.starts_with('-')).collect();
            let Some(src) = positional.first() else {
                println!("Contoh: backup-tool backup ./project ./backups --incremental");
                return;
            };
            let src = PathBuf::from(*src);
            if !src.is_dir() {
                println!("Folder sumber tidak ditemukan: {}", src.display());
                return;
            }
            let root = positional
                .get(1)
                .map(|s| PathBuf::from(*s))
                .unwrap_or_else(|| PathBuf::from("backups"));
            let incremental = has_flag(&a, "--incremental");
            let prev = if incremental {
                list_snapshots(&root).last().cloned()
            } else {
                None
            };
            let prev_hashes: HashMap<String, String> = prev
                .as_ref()
                .map(|p| load_manifest(p))
                .unwrap_or_default();
            let dest = root.join(format!("backup-{}", stamp()));
            if let Err(e) = fs::create_dir_all(&dest) {
                println!("Gagal membuat folder backup: {e}");
                return;
            }
            let mut copied = 0usize;
            let mut reused = 0usize;
            let mut lines: Vec<String> = Vec::new();
            for f in walk_files(&src) {
                let rel_path = f.strip_prefix(&src).unwrap_or(&f).to_path_buf();
                let rel = rel_path.display().to_string();
                let dest_file = dest.join(&rel_path);
                if let Some(parent) = dest_file.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let hash = hash_file(&f).unwrap_or(0);
                let mut did_reuse = false;
                if let Some(prev_dir) = &prev {
                    if prev_hashes.get(&rel).map(|h| h.as_str()) == Some(format!("{hash:x}").as_str()) {
                        let prev_file = prev_dir.join(&rel_path);
                        if prev_file.is_file() && fs::hard_link(&prev_file, &dest_file).is_ok() {
                            reused += 1;
                            did_reuse = true;
                        }
                    }
                }
                if !did_reuse {
                    match fs::copy(&f, &dest_file) {
                        Ok(_) => copied += 1,
                        Err(e) => {
                            eprintln!("peringatan: gagal menyalin {} ({e})", f.display());
                            continue;
                        }
                    }
                }
                lines.push(format!("{rel}|{}|{hash:x}", file_size(&f)));
            }
            let _ = write_lines(&dest.join("MANIFEST.txt"), &lines);
            println!(
                "Backup selesai: {copied} file disalin{} -> {}",
                if reused > 0 {
                    format!(", {reused} file tidak berubah di-hardlink dari snapshot sebelumnya")
                } else {
                    String::new()
                },
                dest.display()
            );
            println!("Manifest checksum: {}", dest.join("MANIFEST.txt").display());
        }
        "list" => {
            let root = a
                .get(1)
                .filter(|w| !w.starts_with('-'))
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("backups"));
            let snaps = list_snapshots(&root);
            if snaps.is_empty() {
                println!("Belum ada snapshot di {}.", root.display());
                return;
            }
            for snap in &snaps {
                let files: Vec<_> = walk_files(snap)
                    .into_iter()
                    .filter(|f| f.file_name().map(|n| n != "MANIFEST.txt").unwrap_or(true))
                    .collect();
                let size: u64 = files.iter().map(|f| file_size(f)).sum();
                println!(
                    "  {}  ({} file, {})",
                    snap.file_name().unwrap_or_default().to_string_lossy(),
                    files.len(),
                    tools_shared::format_size(size)
                );
            }
        }
        "verify" => {
            let Some(bak) = a.get(1).map(PathBuf::from) else {
                println!("Contoh: backup-tool verify ./backups/backup-2026-01-01-120000");
                return;
            };
            let lines = read_lines(&bak.join("MANIFEST.txt"));
            if lines.is_empty() {
                println!("MANIFEST.txt tidak ditemukan/kosong di {}", bak.display());
                return;
            }
            let mut ok = 0usize;
            let mut bad = 0usize;
            for line in &lines {
                let p: Vec<&str> = line.splitn(3, '|').collect();
                if p.len() < 3 {
                    continue;
                }
                let file = bak.join(p[0]);
                let valid = file.is_file()
                    && file_size(&file) == p[1].parse().unwrap_or(u64::MAX)
                    && hash_file(&file).map(|h| format!("{h:x}") == p[2]).unwrap_or(false);
                if valid {
                    ok += 1;
                } else {
                    bad += 1;
                    println!("  RUSAK/HILANG: {}", p[0]);
                }
            }
            if bad == 0 {
                println!("Verifikasi OK: {ok} file cocok dengan manifest.");
            } else {
                println!("Verifikasi selesai: {ok} OK, {bad} bermasalah.");
            }
        }
        "restore" => {
            let (Some(bak), Some(dst)) = (a.get(1), a.get(2)) else {
                println!("Contoh: backup-tool restore ./backups/backup-2026-01-01-120000 ./hasil-restore");
                return;
            };
            let bak = PathBuf::from(bak);
            let dst = PathBuf::from(dst);
            let mut count = 0;
            for f in walk_files(&bak) {
                if f.file_name().map(|n| n == "MANIFEST.txt").unwrap_or(false)
                    && f.parent() == Some(bak.as_path())
                {
                    continue;
                }
                let rel = f.strip_prefix(&bak).unwrap_or(&f);
                let target = dst.join(rel);
                if let Some(parent) = target.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                if fs::copy(&f, &target).is_ok() {
                    count += 1;
                }
            }
            println!("Restore selesai: {count} file -> {}", dst.display());
        }
        other => println!("Perintah tak dikenal: '{other}' (coba --help)"),
    }
}
