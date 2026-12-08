//! EXIF Organizer — salin foto ke folder Tahun/Bulan berdasarkan
//! tanggal pengambilan dari metadata EXIF kamera.
//! Contoh: exif-organizer ./foto-asli            (salin ke ./organized)
//!         exif-organizer ./foto-asli --move     (pindah, bukan salin)
//! Foto tanpa EXIF masuk folder `TanpaTanggal`.

use exif::{In, Reader, Tag};
use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use tools_shared::{args, flag_value, has_flag, unique_path, walk_files};

fn photo_date(path: &Path) -> Option<(String, String, String)> {
    let file = fs::File::open(path).ok()?;
    let mut br = BufReader::new(&file);
    let exif = Reader::new().read_from_container(&mut br).ok()?;
    let field = exif.get_field(Tag::DateTimeOriginal, In::PRIMARY)?;
    let raw = format!("{}", field.display_value());
    let cleaned: String = raw.trim_matches(|c| c == '"' || c == '\'').trim().to_string();
    // format umum EXIF: "YYYY:MM:DD HH:MM:SS" atau "YYYY-MM-DD ..."
    let bytes: Vec<char> = cleaned.chars().collect();
    if bytes.len() < 7 {
        return None;
    }
    let year: String = bytes[0..4].iter().collect();
    let month: String = bytes[5..7].iter().collect();
    let day: String = if bytes.len() >= 10 {
        bytes[8..10].iter().collect()
    } else {
        "00".to_string()
    };
    if year.chars().all(|c| c.is_ascii_digit())
        && month.chars().all(|c| c.is_ascii_digit())
        && day.chars().all(|c| c.is_ascii_digit())
        && year != "0000"
    {
        Some((year, month, day))
    } else {
        None
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("exif-organizer <folder-foto> [folder-tujuan] [--move]");
        println!("Foto disalin ke <tujuan>/YYYY/MM/ menurut EXIF DateTimeOriginal.");
        println!("  --daily     folder YYYY/MM/DD  |  --dry-run pratinjau  |  --move pindah (bukan salin)");
        return;
    }
    let src = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| ".".into());
    let src = PathBuf::from(src);
    let dest_root = flag_value(&a, "--dest")
        .map(PathBuf::from)
        .or_else(|| {
            a.iter()
                .filter(|w| !w.starts_with('-'))
                .nth(1)
                .map(PathBuf::from)
        })
        .unwrap_or_else(|| PathBuf::from("organized"));
    let do_move = has_flag(&a, "--move");
    let daily = has_flag(&a, "--daily");
    let dry_run = has_flag(&a, "--dry-run");

    let photos: Vec<PathBuf> = walk_files(&src)
        .into_iter()
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .map(|e| matches!(e.to_ascii_lowercase().as_str(), "jpg" | "jpeg" | "tif" | "tiff" | "png" | "webp" | "heic"))
                .unwrap_or(false)
        })
        .collect();
    if photos.is_empty() {
        println!("Tidak ditemukan foto JPG di {}.", src.display());
        return;
    }
    let verb = if do_move { "PINDAH" } else { "SALIN" };
    let mut done = 0usize;
    let mut dated = 0usize;
    for photo in &photos {
        let (subdir, label) = match photo_date(photo) {
            Some((y, m, d)) => {
                dated += 1;
                if daily {
                    (dest_root.join(y).join(m).join(d), "bertanggal (harian)")
                } else {
                    (dest_root.join(y).join(m), "bertanggal")
                }
            }
            None => (dest_root.join("TanpaTanggal"), "tanpa EXIF"),
        };
        let Some(name) = photo.file_name() else { continue };
        if let Err(e) = fs::create_dir_all(&subdir) {
            eprintln!("peringatan: gagal membuat {} ({e})", subdir.display());
            continue;
        }
        let dest = unique_path(&subdir.join(name));
        if dry_run {
            println!("[dry-run] {} -> {} ({label})", photo.display(), dest.display());
            done += 1;
            continue;
        }
        let result = if do_move {
            fs::rename(photo, &dest)
        } else {
            fs::copy(photo, &dest).map(|_| ())
        };
        match result {
            Ok(()) => {
                println!("[{verb}] {} -> {} ({label})", photo.display(), dest.display());
                done += 1;
            }
            Err(e) => eprintln!("peringatan: gagal memproses {} ({e})", photo.display()),
        }
    }
    println!(
        "\nSelesai: {done}/{} foto diproses ({} dengan tanggal EXIF).",
        photos.len(),
        dated
    );
}
