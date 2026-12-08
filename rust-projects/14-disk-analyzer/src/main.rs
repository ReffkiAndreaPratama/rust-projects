//! Disk Analyzer — tampilkan isi folder paling rakus ruang, pakai bar chart.
//! Contoh: disk-analyzer ~/Downloads

use std::fs;
use std::path::{Path, PathBuf};
use tools_shared::{bar, extension_of, file_size, format_size, has_flag, json_escape, walk_files};
use std::collections::HashMap;

fn dir_size(p: &Path) -> u64 {
    if p.is_file() {
        return file_size(p);
    }
    walk_files(p).iter().map(|f| file_size(f)).sum()
}

fn main() {
    let a = tools_shared::args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("disk-analyzer [folder] — folder/file terbesar di level atas + file terbesar");
        println!("Contoh: disk-analyzer C:\\Users\\kamu\\Downloads");
        return;
    }
    let dir = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    if !dir.is_dir() {
        println!("Folder tidak ditemukan: {}", dir.display());
        return;
    }
    let top_n: usize = tools_shared::flag_value(&a, "--top")
        .and_then(|v| v.parse().ok())
        .unwrap_or(20);

    if has_flag(&a, "--ext") {
        let mut by_ext: HashMap<String, (usize, u64)> = HashMap::new();
        for f in walk_files(&dir) {
            let e = extension_of(&f);
            let key = if e.is_empty() { "(tanpa ekstensi)".to_string() } else { e };
            let entry = by_ext.entry(key).or_insert((0, 0));
            entry.0 += 1;
            entry.1 += file_size(&f);
        }
        let mut v: Vec<_> = by_ext.iter().collect();
        v.sort_by_key(|(_, (_, size))| std::cmp::Reverse(*size));
        let max = v.first().map(|(_, (_, s))| *s).unwrap_or(1) as f64;
        println!("Ukuran per ekstensi di {}:", dir.display());
        for (ext, (count, size)) in v {
            println!(
                "  {:<18} {:>5} file  {:>10}  {}",
                format!(".{ext}"),
                count,
                format_size(*size),
                bar(*size as f64, max, 28)
            );
        }
        return;
    }

    if has_flag(&a, "--json") {
        let mut entries: Vec<(u64, PathBuf)> = Vec::new();
        if let Ok(rd) = fs::read_dir(&dir) {
            for e in rd.flatten() {
                entries.push((dir_size(&e.path()), e.path()));
            }
        }
        entries.sort_by(|x, y| y.0.cmp(&x.0));
        let mut files: Vec<(u64, PathBuf)> = walk_files(&dir)
            .iter()
            .map(|f| (file_size(f), f.clone()))
            .collect();
        files.sort_by(|x, y| y.0.cmp(&x.0));
        let ent: Vec<String> = entries
            .iter()
            .take(top_n)
            .map(|(s, p)| format!("{{\"path\":\"{}\",\"size\":{},\"dir\":{}}}", json_escape(&p.display().to_string()), s, p.is_dir()))
            .collect();
        let fil: Vec<String> = files
            .iter()
            .take(10)
            .map(|(s, p)| format!("{{\"path\":\"{}\",\"size\":{}}}", json_escape(&p.display().to_string()), s))
            .collect();
        println!(
            "{{\"folder\":\"{}\",\"entries\":[{}],\"largest_files\":[{}]}}",
            json_escape(&dir.display().to_string()),
            ent.join(","),
            fil.join(",")
        );
        return;
    }
    let mut entries: Vec<(u64, PathBuf)> = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            let p = e.path();
            entries.push((dir_size(&p), p));
        }
    }
    entries.sort_by(|x, y| y.0.cmp(&x.0));
    let total: u64 = entries.iter().map(|(s, _)| s).sum();
    let max = entries.first().map(|(s, _)| *s).unwrap_or(1) as f64;

    println!("Analisis: {} (total {})\n", dir.display(), format_size(total));
    for (size, path) in entries.iter().take(top_n) {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        let slash = if path.is_dir() { "/" } else { "" };
        println!(
            "{:<32} {:>10}  {}",
            format!("{name}{slash}"),
            format_size(*size),
            bar(*size as f64, max, 28)
        );
    }

    let mut files: Vec<(u64, PathBuf)> = walk_files(&dir)
        .iter()
        .map(|f| (file_size(f), f.clone()))
        .collect();
    files.sort_by(|x, y| y.0.cmp(&x.0));
    println!("\nFile terbesar:");
    for (size, path) in files.iter().take(10) {
        println!("  {:>10}  {}", format_size(*size), path.display());
    }
}
