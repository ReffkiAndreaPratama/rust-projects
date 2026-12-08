//! Fungsi bantu: format ukuran, kategori file, hash isi file.

use std::collections::hash_map::DefaultHasher;
use std::fs::File;
use std::hash::{Hash, Hasher};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

/// Ubah jumlah byte menjadi string yang mudah dibaca, misal `1536 -> "1.5 KB"`.
pub fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut unit = "B";
    for u in ["KB", "MB", "GB", "TB"] {
        value /= 1024.0;
        unit = u;
        if value < 1024.0 {
            break;
        }
    }
    format!("{value:.1} {unit}")
}

/// Ekstensi file dalam huruf kecil tanpa titik, misal `Path::new("a.JPG") -> "jpg"`.
pub fn extension_of(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

/// Kelompokkan file berdasarkan ekstensinya.
pub fn category_for(path: &Path) -> &'static str {
    match extension_of(path).as_str() {
        // Gambar
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "svg" | "ico" | "heic" => "Images",
        // Dokumen & kantor
        "pdf" | "doc" | "docx" | "txt" | "md" | "xls" | "xlsx" | "ppt" | "pptx" | "csv"
        | "rtf" | "odt" | "epub" => "Docs",
        // Audio
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "opus" => "Audio",
        // Video
        "mp4" | "mkv" | "avi" | "mov" | "webm" | "wmv" | "flv" | "m4v" => "Video",
        // Arsip
        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "iso" => "Archives",
        // Kode & konfigurasi
        "rs" | "py" | "js" | "ts" | "tsx" | "jsx" | "java" | "c" | "cpp" | "h" | "cs" | "go"
        | "json" | "toml" | "html" | "css" => "Code",
        _ => "Others",
    }
}

/// Hash isi file (dibaca per chunk supaya hemat memori untuk file besar).
/// Dipakai untuk mengelompokkan file yang isinya benar-benar sama.
pub fn hash_file(path: &Path) -> io::Result<u64> {
    let mut file = File::open(path)?;
    let mut hasher = DefaultHasher::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        buf[..n].hash(&mut hasher);
    }
    Ok(hasher.finish())
}

/// Kalau `dest` sudah ada, cari nama lain: `nama_1.ext`, `nama_2.ext`, dst.
pub fn unique_path(dest: &Path) -> PathBuf {
    if !dest.exists() {
        return dest.to_path_buf();
    }
    let parent = dest.parent().unwrap_or_else(|| Path::new(""));
    let stem = dest
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());
    let ext = dest
        .extension()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();

    for i in 1.. {
        let candidate = if ext.is_empty() {
            parent.join(format!("{stem}_{i}"))
        } else {
            parent.join(format!("{stem}_{i}.{ext}"))
        };
        if !candidate.exists() {
            return candidate;
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_size_works() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(1024), "1.0 KB");
        assert_eq!(format_size(1536), "1.5 KB");
        assert_eq!(format_size(1024 * 1024), "1.0 MB");
    }

    #[test]
    fn category_works() {
        assert_eq!(category_for(Path::new("foto.JPG")), "Images");
        assert_eq!(category_for(Path::new("lagu.mp3")), "Audio");
        assert_eq!(category_for(Path::new("arsip.zip")), "Archives");
        assert_eq!(category_for(Path::new("main.rs")), "Code");
        assert_eq!(category_for(Path::new("tanpa_ekstensi")), "Others");
    }

    #[test]
    fn extension_is_lowercase_without_dot() {
        assert_eq!(extension_of(Path::new("a/b.PDF")), "pdf");
        assert_eq!(extension_of(Path::new("tanpa")), "");
    }
}
