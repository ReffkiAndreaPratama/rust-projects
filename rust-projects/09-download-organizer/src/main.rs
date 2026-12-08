//! Download Organizer v2 — rapikan file level atas folder per kategori.
//! Watcher memakai filesystem events asli (crate `notify`), bukan polling.
//! Contoh: download-organizer ~/Downloads              (pratinjau)
//!         download-organizer ~/Downloads --apply
//!         download-organizer ~/Downloads --copy       (salin, bukan pindah)
//!         download-organizer ~/Downloads --watch      (pantau event filesystem)
//!         download-organizer ~/Downloads --poll 5     (fallback polling 5 detik)

use notify::{RecursiveMode, Watcher};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread::sleep;
use std::time::Duration;
use tools_shared::{args, category_for, has_flag, unique_path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn top_files(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(rd) => rd
            .flatten()
            .filter(|e| e.file_type().map(|f| f.is_file()).unwrap_or(false))
            .map(|e| e.path())
            .collect(),
        Err(_) => Vec::new(),
    };
    v.sort();
    v
}

fn organize_once(dir: &Path, apply: bool, copy: bool) -> usize {
    let files = top_files(dir);
    let label = if !apply {
        "dry-run"
    } else if copy {
        "SALIN"
    } else {
        "PINDAH"
    };
    for src in &files {
        let Some(name) = src.file_name() else { continue };
        let cat = category_for(src);
        let dest = unique_path(&dir.join(cat).join(name));
        println!("[{label}] {} -> {}", src.display(), dest.display());
        if apply {
            if let Some(parent) = dest.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let result = if copy {
                fs::copy(src, &dest).map(|_| ())
            } else {
                fs::rename(src, &dest)
            };
            if let Err(e) = result {
                eprintln!("peringatan: gagal memproses {} ({e})", src.display());
            }
        }
    }
    files.len()
}

fn watch_notify(dir: &Path, copy: bool) -> Result<()> {
    let (tx, rx) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(move |res| {
        let _ = tx.send(res);
    })?;
    watcher.watch(dir, RecursiveMode::NonRecursive)?;
    println!("Memantau {} (filesystem events, Ctrl+C berhenti)...", dir.display());
    // rapikan yang sudah ada saat mulai
    organize_once(dir, true, copy);
    loop {
        match rx.recv() {
            Ok(Ok(_event)) => {
                // debounce: tunggu sebentar & kosongkan antrean event
                sleep(Duration::from_millis(400));
                while rx.try_recv().is_ok() {}
                organize_once(dir, true, copy);
            }
            Ok(Err(e)) => eprintln!("peringatan event: {e}"),
            Err(_) => break,
        }
    }
    Ok(())
}

fn watch_poll(dir: &Path, secs: u64, copy: bool) {
    println!("Memantau {} tiap {secs} detik (polling, Ctrl+C berhenti)...", dir.display());
    loop {
        organize_once(dir, true, copy);
        sleep(Duration::from_secs(secs.max(1)));
    }
}

fn parse_dir(a: &[String]) -> PathBuf {
    let mut i = 0;
    while i < a.len() {
        let w = &a[i];
        match w.as_str() {
            "--poll" | "--watch-with-value" => i += 2,
            "--watch" => {
                // kompat lama: --watch <angka> berarti polling sekian detik
                if a.get(i + 1).map(|v| v.parse::<u64>().is_ok()).unwrap_or(false) {
                    i += 2;
                } else {
                    i += 1;
                }
            }
            _ if w.starts_with('-') => i += 1,
            _ => return PathBuf::from(w),
        }
    }
    PathBuf::from(".")
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("download-organizer — rapikan folder per kategori");
        println!("  download-organizer [folder] [--apply] [--copy]  sekali jalan (default pratinjau)");
        println!("  download-organizer [folder] --watch             pantau filesystem events (notify)");
        println!("  download-organizer [folder] --poll <detik>      fallback polling");
        return;
    }
    let dir = parse_dir(&a);
    if !dir.is_dir() {
        println!("Folder tidak ditemukan: {}", dir.display());
        return;
    }
    let copy = has_flag(&a, "--copy");
    let poll_secs: Option<u64> = a
        .iter()
        .position(|w| w == "--poll")
        .and_then(|i| a.get(i + 1))
        .and_then(|v| v.parse().ok())
        .or_else(|| {
            // kompat lama --watch <angka>
            a.iter()
                .position(|w| w == "--watch")
                .and_then(|i| a.get(i + 1))
                .and_then(|v| v.parse::<u64>().ok())
        });

    if let Some(secs) = poll_secs {
        watch_poll(&dir, secs, copy);
        return;
    }
    if has_flag(&a, "--watch") {
        if let Err(e) = watch_notify(&dir, copy) {
            eprintln!("watcher gagal: {e}");
            println!("Fallback ke polling 5 detik...");
            watch_poll(&dir, 5, copy);
        }
        return;
    }
    let apply = has_flag(&a, "--apply");
    let n = organize_once(&dir, apply, copy);
    if !apply && n > 0 {
        println!("\nPratinjau saja. Tambahkan --apply untuk benar-benar memindah.");
    }
}
