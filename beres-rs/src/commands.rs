//! Implementasi semua perintah Beres.

use crate::util::{category_for, extension_of, format_size, hash_file, unique_path};
use crate::walk::{collect_files, count_dirs};
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

const HISTORY_FILE: &str = ".beres-history.txt";

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn ensure_dir(dir: &Path) -> Result<()> {
    if !dir.exists() {
        return Err(format!("folder tidak ditemukan: {}", dir.display()).into());
    }
    if !dir.is_dir() {
        return Err(format!("bukan folder: {}", dir.display()).into());
    }
    Ok(())
}

fn file_size(path: &Path) -> u64 {
    fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

// ---------------------------------------------------------------------------
// stats: ringkasan isi folder
// ---------------------------------------------------------------------------

pub fn stats(dir: &Path, json: bool) -> Result<()> {
    ensure_dir(dir)?;
    let files = collect_files(dir);
    let total_size: u64 = files.iter().map(|p| file_size(p)).sum();

    let mut by_category: HashMap<&str, (usize, u64)> = HashMap::new();
    let mut by_ext: HashMap<String, (usize, u64)> = HashMap::new();
    let mut largest: Vec<(u64, PathBuf)> = Vec::new();

    for path in &files {
        let size = file_size(path);
        let cat = category_for(path);
        let entry = by_category.entry(cat).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += size;

        let ext = extension_of(path);
        let key = if ext.is_empty() {
            "(tanpa ekstensi)".to_string()
        } else {
            ext
        };
        let entry = by_ext.entry(key).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += size;

        largest.push((size, path.clone()));
    }

    if json {
        let mut cats: Vec<(&str, &(usize, u64))> = by_category
            .iter()
            .map(|(name, value)| (*name, value))
            .collect();
        cats.sort_by(|a, b| b.1.1.cmp(&a.1.1));
        let cat_str: Vec<String> = cats
            .iter()
            .map(|(name, (count, size))| {
                format!("\"{}\":{{\"count\":{},\"size\":{}}}", json_escape(name), count, size)
            })
            .collect();
        let mut exts: Vec<(&String, &(usize, u64))> = by_ext.iter().collect();
        exts.sort_by(|a, b| b.1.1.cmp(&a.1.1));
        let ext_str: Vec<String> = exts
            .iter()
            .map(|(ext, (count, size))| {
                format!("\"{}\":{{\"count\":{},\"size\":{}}}", json_escape(ext), count, size)
            })
            .collect();
        largest.sort_by(|a, b| b.0.cmp(&a.0));
        let largest_str: Vec<String> = largest
            .iter()
            .take(10)
            .map(|(size, path)| {
                format!(
                    "{{\"path\":\"{}\",\"size\":{}}}",
                    json_escape(&path.display().to_string()),
                    size
                )
            })
            .collect();
        println!(
            "{{\"folder\":\"{}\",\"files\":{},\"dirs\":{},\"total_size\":{},\"categories\":{{{}}},\"extensions\":{{{}}},\"largest_files\":[{}]}}",
            json_escape(&dir.display().to_string()),
            files.len(),
            count_dirs(dir),
            total_size,
            cat_str.join(","),
            ext_str.join(","),
            largest_str.join(",")
        );
        return Ok(());
    }

    println!("Statistik: {}", dir.display());
    println!("  File            : {}", files.len());
    println!("  Folder          : {}", count_dirs(dir));
    println!("  Total ukuran    : {}", format_size(total_size));
    println!();

    println!("Per kategori:");
    let mut cats: Vec<(&str, &(usize, u64))> = by_category
        .iter()
        .map(|(name, value)| (*name, value))
        .collect();
    cats.sort_by(|a, b| b.1.1.cmp(&a.1.1));
    for (name, (count, size)) in cats {
        println!("  {name:<14} {:>5} file  {}", count, format_size(*size));
    }
    println!();

    println!("Ekstensi terbesar:");
    let mut exts: Vec<(&String, &(usize, u64))> = by_ext.iter().collect();
    exts.sort_by(|a, b| b.1.1.cmp(&a.1.1));
    for (ext, (count, size)) in exts.iter().take(10) {
        println!("  .{:<12} {:>5} file  {}", ext, count, format_size(*size));
    }
    println!();

    println!("File terbesar:");
    largest.sort_by(|a, b| b.0.cmp(&a.0));
    for (size, path) in largest.iter().take(10) {
        println!("  {:>10}  {}", format_size(*size), path.display());
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// tree: pohon folder
// ---------------------------------------------------------------------------

pub fn tree(dir: &Path, max_depth: Option<usize>) -> Result<()> {
    ensure_dir(dir)?;
    println!("{}", dir.display());
    print_tree(dir, String::new(), 0, max_depth);
    Ok(())
}

fn print_tree(dir: &Path, prefix: String, depth: usize, max_depth: Option<usize>) {
    if let Some(max) = max_depth {
        if depth >= max {
            return;
        }
    }
    let mut entries: Vec<(PathBuf, bool)> = Vec::new();
    if let Ok(read_dir) = fs::read_dir(dir) {
        for entry in read_dir.flatten() {
            let is_dir = entry.file_type().map(|ft| ft.is_dir()).unwrap_or(false);
            entries.push((entry.path(), is_dir));
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let len = entries.len();
    for (i, (path, is_dir)) in entries.into_iter().enumerate() {
        let last = i + 1 == len;
        let connector = if last { "└── " } else { "├── " };
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        if is_dir {
            println!("{prefix}{connector}{name}/");
        } else {
            println!("{prefix}{connector}{name}  ({})", format_size(file_size(&path)));
        }
        if is_dir {
            let child_prefix = format!("{}{}", prefix, if last { "    " } else { "│   " });
            print_tree(&path, child_prefix, depth + 1, max_depth);
        }
    }
}

// ---------------------------------------------------------------------------
// dupe: cari file yang isinya sama persis
// ---------------------------------------------------------------------------

pub fn dupe(dir: &Path, json: bool) -> Result<()> {
    ensure_dir(dir)?;
    let files = collect_files(dir);

    // Langkah 1: kelompokkan berdasarkan ukuran. Ukuran beda pasti isi beda,
    // jadi ini memangkas banyak pekerjaan.
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    for path in files {
        let size = file_size(&path);
        if size > 0 {
            by_size.entry(size).or_default().push(path);
        }
    }

    // Langkah 2: di dalam kelompok seukuran, kelompokkan lagi berdasarkan hash isi.
    let mut groups: Vec<(u64, Vec<PathBuf>)> = Vec::new();
    for (size, paths) in by_size {
        if paths.len() < 2 {
            continue;
        }
        let mut by_hash: HashMap<u64, Vec<PathBuf>> = HashMap::new();
        for path in paths {
            if let Ok(hash) = hash_file(&path) {
                by_hash.entry(hash).or_default().push(path);
            }
        }
        for (_, same) in by_hash {
            if same.len() > 1 {
                groups.push((size, same));
            }
        }
    }

    // Urutkan dari potensi hemat terbesar.
    groups.sort_by(|a, b| {
        let wasted_b = b.0 * (b.1.len() as u64 - 1);
        let wasted_a = a.0 * (a.1.len() as u64 - 1);
        wasted_b.cmp(&wasted_a)
    });

    if json {
        let total_wasted: u64 = groups
            .iter()
            .map(|(size, paths)| size * (paths.len() as u64 - 1))
            .sum();
        let groups_str: Vec<String> = groups
            .iter()
            .map(|(size, paths)| {
                let files_str: Vec<String> = paths
                    .iter()
                    .map(|p| format!("\"{}\"", json_escape(&p.display().to_string())))
                    .collect();
                format!(
                    "{{\"size\":{},\"wasted\":{},\"files\":[{}]}}",
                    size,
                    size * (paths.len() as u64 - 1),
                    files_str.join(",")
                )
            })
            .collect();
        println!(
            "{{\"folder\":\"{}\",\"groups\":{},\"wasted\":{},\"duplicates\":[{}]}}",
            json_escape(&dir.display().to_string()),
            groups.len(),
            total_wasted,
            groups_str.join(",")
        );
        return Ok(());
    }

    if groups.is_empty() {
        println!("Tidak ditemukan file duplikat di {}", dir.display());
        return Ok(());
    }

    let mut total_wasted: u64 = 0;
    for (size, paths) in &groups {
        let wasted = size * (paths.len() as u64 - 1);
        total_wasted += wasted;
        println!(
            "[{} x {}] bisa dihemat: {}",
            format_size(*size),
            paths.len(),
            format_size(wasted)
        );
        for path in paths {
            println!("    {}", path.display());
        }
        println!();
    }
    println!(
        "Total: {} kelompok duplikat, bisa dihemat {}",
        groups.len(),
        format_size(total_wasted)
    );
    println!("(Beres tidak menghapus apa pun. Hapus manual file yang tidak diperlukan.)");
    Ok(())
}

// ---------------------------------------------------------------------------
// organize: pindahkan file di level atas folder ke subfolder kategori
// ---------------------------------------------------------------------------

pub fn organize(dir: &Path, apply: bool) -> Result<()> {
    organize_inner(dir, apply, false)
}

fn organize_inner(dir: &Path, apply: bool, quiet: bool) -> Result<()> {
    ensure_dir(dir)?;

    // Hanya file di level ATAS yang dipindah. Isi subfolder (mis. proyek
    // dan struktur folder lain) tidak disentuh.
    let mut top_files: Vec<PathBuf> = Vec::new();
    if let Ok(read_dir) = fs::read_dir(dir) {
        for entry in read_dir.flatten() {
            let is_file = entry.file_type().map(|ft| ft.is_file()).unwrap_or(false);
            let is_history = entry.file_name() == HISTORY_FILE;
            if is_file && !is_history {
                top_files.push(entry.path());
            }
        }
    }
    top_files.sort();

    if top_files.is_empty() {
        if !quiet {
            println!("Tidak ada file di level atas {}", dir.display());
        }
        return Ok(());
    }

    let label = if apply { "PINDAH" } else { "dry-run" };
    let mut count = 0usize;
    let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new();
    for src in &top_files {
        let Some(file_name) = src.file_name() else {
            continue;
        };
        let category = category_for(src);
        let dest_dir = dir.join(category);
        let dest = unique_path(&dest_dir.join(file_name));
        println!("[{label}] {} -> {}", src.display(), dest.display());

        if apply {
            fs::create_dir_all(&dest_dir)?;
            fs::rename(src, &dest)?;
            moved.push((src.clone(), dest.clone()));
        }
        count += 1;
    }

    if apply && !moved.is_empty() {
        if let Ok(mut f) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join(HISTORY_FILE))
        {
            for (src, dest) in &moved {
                let _ = writeln!(f, "{}\t{}", src.display(), dest.display());
            }
        }
    }
    if !(quiet && count == 0) {
        println!();
        if apply {
            println!("Selesai: {count} file dipindahkan. (undo: beres undo {})", dir.display());
        } else {
            println!("Pratinjau: {count} file akan dipindah. Jalankan dengan --apply untuk benar-benar memindah.");
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// undo: batalkan organize terakhir dari .beres-history.txt
// ---------------------------------------------------------------------------

pub fn undo(dir: &Path) -> Result<()> {
    ensure_dir(dir)?;
    let history_path = dir.join(HISTORY_FILE);
    let text = fs::read_to_string(&history_path).unwrap_or_default();
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.is_empty() {
        println!("Belum ada riwayat organize di {} ({} kosong/tidak ada).", dir.display(), HISTORY_FILE);
        return Ok(());
    }
    let mut remaining: Vec<String> = Vec::new();
    let mut undone = 0usize;
    for line in lines.iter().rev() {
        let Some((src_s, dest_s)) = line.split_once('\t') else {
            continue;
        };
        let src = PathBuf::from(src_s);
        let dest = PathBuf::from(dest_s);
        if dest.is_file() {
            if let Some(parent) = src.parent() {
                let _ = fs::create_dir_all(parent);
            }
            match fs::rename(&dest, &src) {
                Ok(()) => {
                    println!("undo: {} -> {}", dest.display(), src.display());
                    undone += 1;
                }
                Err(e) => {
                    eprintln!("peringatan: gagal undo {} ({e})", dest.display());
                    remaining.push(line.to_string());
                }
            }
        } else {
            eprintln!("peringatan: file tujuan tidak ditemukan: {}", dest.display());
            remaining.push(line.to_string());
        }
    }
    remaining.reverse();
    let new_text = if remaining.is_empty() {
        String::new()
    } else {
        let mut t = remaining.join("\n");
        t.push('\n');
        t
    };
    let _ = fs::write(&history_path, new_text);
    println!("Undo selesai: {undone} file dikembalikan.");
    Ok(())
}

// ---------------------------------------------------------------------------
// watch: pantau folder (polling) dan rapikan file baru otomatis
// ---------------------------------------------------------------------------

pub fn watch(dir: &Path, secs: u64) -> Result<()> {
    ensure_dir(dir)?;
    println!("Memantau {} tiap {} detik (Ctrl+C berhenti)...", dir.display(), secs.max(1));
    loop {
        if let Err(e) = organize_inner(dir, true, true) {
            eprintln!("peringatan watch: {e}");
        }
        sleep(Duration::from_secs(secs.max(1)));
    }
}

// ---------------------------------------------------------------------------
// clean: hapus folder kosong (rekursif, dari yang paling dalam)
// ---------------------------------------------------------------------------

pub fn clean(dir: &Path, apply: bool) -> Result<()> {
    ensure_dir(dir)?;
    let root = dir.to_path_buf();
    let mut empty_dirs: Vec<PathBuf> = Vec::new();
    find_empty_dirs(dir, &root, &mut empty_dirs);

    if empty_dirs.is_empty() {
        println!("Tidak ada folder kosong di {}", dir.display());
        return Ok(());
    }

    let label = if apply { "HAPUS" } else { "dry-run" };
    for path in &empty_dirs {
        println!("[{label}] {}", path.display());
        if apply {
            if let Err(err) = fs::remove_dir(path) {
                eprintln!("peringatan: gagal menghapus {} ({err})", path.display());
            }
        }
    }

    println!();
    if apply {
        println!("Selesai: {} folder kosong dihapus.", empty_dirs.len());
    } else {
        println!("Pratinjau: {} folder kosong akan dihapus. Jalankan dengan --apply untuk benar-benar menghapus.", empty_dirs.len());
    }
    Ok(())
}

/// Kumpulkan folder kosong secara post-order (anak sebelum induk),
/// supaya folder yang hanya berisi folder kosong ikut terdeteksi.
fn find_empty_dirs(dir: &Path, root: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(read_dir) = fs::read_dir(dir) {
        for entry in read_dir.flatten() {
            let is_dir = entry.file_type().map(|ft| ft.is_dir()).unwrap_or(false);
            if is_dir {
                find_empty_dirs(&entry.path(), root, out);
            }
        }
    }
    if dir != root && is_effectively_empty(dir, out) {
        out.push(dir.to_path_buf());
    }
}

fn is_effectively_empty(dir: &Path, planned: &[PathBuf]) -> bool {
    let planned_set: HashSet<&Path> = planned.iter().map(|p| p.as_path()).collect();
    let Ok(read_dir) = fs::read_dir(dir) else {
        return false;
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        let is_dir = entry.file_type().map(|ft| ft.is_dir()).unwrap_or(false);
        if is_dir && planned_set.contains(path.as_path()) {
            continue; // subfolder ini juga akan dihapus
        }
        return false; // ada file atau subfolder yang tidak ikut dihapus
    }
    true
}
