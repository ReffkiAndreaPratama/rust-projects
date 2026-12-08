//! Rename Massal — ganti potongan nama file, atau nomor urut dengan prefix.
//! Contoh: rename-massal . --find "IMG_" --replace "foto-"
//!         rename-massal . --prefix liburan --apply

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use tools_shared::{append_line, args, extension_of, flag_value, has_flag, read_lines, write_lines};

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("rename-massal — rename banyak file sekaligus (default pratinjau)");
        println!("  rename-massal <folder> --find X --replace Y [--apply]");
        println!("  rename-massal <folder> --regex <pola> --replace <Y> [--apply]   (Y boleh $1 $2)");
        println!("  rename-massal <folder> --prefix P [--start N] [--width N] [--apply]");
        println!("  --ext txt,jpg     hanya file dengan ekstensi ini");
        println!("  rename-massal undo [folder]   batalkan rename terakhir (--apply)");
        return;
    }
    // mode undo: kembalikan nama dari .rename-history.txt
    if a.first().map(|s| s.as_str()) == Some("undo") {
        let dir_s = a
            .get(1)
            .filter(|w| !w.starts_with('-'))
            .cloned()
            .unwrap_or_else(|| ".".into());
        let dir = Path::new(&dir_s);
        let history = dir.join(".rename-history.txt");
        let lines = read_lines(&history);
        if lines.is_empty() {
            println!("Tidak ada riwayat rename untuk di-undo di {}.", dir.display());
            return;
        }
        let mut remaining: Vec<String> = Vec::new();
        let mut undone = 0usize;
        for line in lines.iter().rev() {
            let Some((old, new)) = line.split_once('\t') else {
                continue;
            };
            let src = dir.join(new);
            let dst = dir.join(old);
            if src.is_file() {
                match fs::rename(&src, &dst) {
                    Ok(()) => {
                        println!("undo: {new} -> {old}");
                        undone += 1;
                    }
                    Err(e) => {
                        eprintln!("peringatan: gagal undo {new} ({e})");
                        remaining.push(line.clone());
                    }
                }
            } else {
                eprintln!("peringatan: file tidak ditemukan untuk undo: {new}");
                remaining.push(line.clone());
            }
        }
        remaining.reverse();
        let _ = write_lines(&history, &remaining);
        println!("Undo selesai: {undone} file dikembalikan.");
        return;
    }
    let dir = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| ".".into());
    let dir = Path::new(&dir);
    let apply = has_flag(&a, "--apply");
    let find = flag_value(&a, "--find");
    let replace = flag_value(&a, "--replace").unwrap_or_default();
    let prefix = flag_value(&a, "--prefix");
    let start: u64 = flag_value(&a, "--start").and_then(|v| v.parse().ok()).unwrap_or(1);
    let width: usize = flag_value(&a, "--width")
        .and_then(|v| v.parse().ok())
        .unwrap_or(3);
    let regex_compiled = match flag_value(&a, "--regex") {
        Some(pat) => match regex::Regex::new(&pat) {
            Ok(r) => Some(r),
            Err(e) => {
                println!("Pola regex tidak valid: {e}");
                return;
            }
        },
        None => None,
    };
    let ext_filter: Option<Vec<String>> = flag_value(&a, "--ext").map(|v| {
        v.split(',')
            .map(|s| s.trim().trim_start_matches('.').to_ascii_lowercase())
            .collect()
    });

    let mut files: Vec<_> = match fs::read_dir(dir) {
        Ok(rd) => rd
            .flatten()
            .filter(|e| e.file_type().map(|f| f.is_file()).unwrap_or(false))
            .map(|e| e.path())
            .filter(|p| {
                if p.file_name().map(|n| n == ".rename-history.txt").unwrap_or(false) {
                    return false;
                }
                match &ext_filter {
                    Some(exts) => exts.contains(&extension_of(p)),
                    None => true,
                }
            })
            .collect(),
        Err(e) => {
            println!("Tidak bisa membaca folder: {e}");
            return;
        }
    };
    files.sort();

    let mut planned: HashSet<_> = HashSet::new();
    let mut history_lines: Vec<String> = Vec::new();
    let label = if apply { "RENAME" } else { "dry-run" };
    let mut count = 0usize;
    for (i, src) in files.iter().enumerate() {
        let Some(name) = src.file_name().map(|n| n.to_string_lossy().into_owned()) else {
            continue;
        };
        let new_name = if let Some(p) = &prefix {
            let ext = src
                .extension()
                .map(|e| format!(".{}", e.to_string_lossy()))
                .unwrap_or_default();
            format!("{}_{:0width$}{}", p, start + i as u64, ext, width = width)
        } else if let Some(re) = &regex_compiled {
            re.replace_all(&name, replace.as_str()).into_owned()
        } else if let Some(f) = &find {
            name.replace(f, &replace)
        } else {
            println!("Sebutkan mode: --find/--replace atau --prefix. Lihat --help.");
            return;
        };
        if new_name == name {
            continue;
        }
        let dest = dir.join(&new_name);
        if planned.contains(&dest) || (dest.exists() && dest != *src) {
            println!("[lewati] {name} -> {new_name} (nama tujuan sudah dipakai)");
            continue;
        }
        planned.insert(dest.clone());
        println!("[{label}] {name} -> {new_name}");
        if apply {
            if let Err(e) = fs::rename(src, &dest) {
                eprintln!("peringatan: gagal rename {name} ({e})");
                continue;
            }
            history_lines.push(format!("{name}\t{new_name}"));
        }
        count += 1;
    }
    if apply && !history_lines.is_empty() {
        let hist = dir.join(".rename-history.txt");
        for line in &history_lines {
            let _ = append_line(&hist, line);
        }
        println!("Riwayat undo disimpan di {} — undo: rename-massal undo {}", hist.display(), dir.display());
    }
    println!(
        "\n{} file {}di-rename.",
        count,
        if apply { "" } else { "akan (pratinjau — tambah --apply untuk eksekusi) " }
    );
}
