//! Penelusuran folder secara rekursif.

use std::fs;
use std::path::{Path, PathBuf};

/// Kumpulkan semua file di bawah `root` (rekursif), terurut berdasarkan path.
/// Folder yang tidak bisa dibaca dilewati dengan peringatan, bukan crash.
pub fn collect_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    collect_into(root, &mut out);
    out.sort();
    out
}

fn collect_into(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(err) => {
            eprintln!("peringatan: tidak bisa membaca {} ({err})", dir.display());
            return;
        }
    };
    for entry in entries.flatten() {
        let path = entry.path();
        match entry.file_type() {
            // Folder sungguhan ditelusuri lebih dalam.
            // Symlink ke folder TIDAK diikuti supaya tidak loop.
            Ok(ft) if ft.is_dir() => collect_into(&path, out),
            Ok(_) => out.push(path),
            Err(err) => {
                eprintln!("peringatan: tidak bisa membaca {} ({err})", path.display());
            }
        }
    }
}

/// Hitung jumlah subfolder di bawah `root` (root itu sendiri tidak dihitung).
pub fn count_dirs(root: &Path) -> usize {
    let mut count = 0;
    count_dirs_into(root, &mut count);
    count
}

fn count_dirs_into(dir: &Path, count: &mut usize) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        if entry.file_type().map(|ft| ft.is_dir()).unwrap_or(false) {
            *count += 1;
            count_dirs_into(&entry.path(), count);
        }
    }
}
