//! Photo Duplicate v2 — cari foto yang isinya mirip walau resolusi/
//! kompresinya beda, memakai average hash (aHash) 8x8.
//! Mendukung JPG, PNG, GIF, BMP, WebP, PPM, PGM (via crate `image`).
//! Contoh: photo-duplicate ~/Pictures
//!         photo-duplicate ~/Pictures --threshold 6   (lebih ketat)

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tools_shared::{args, flag_value, walk_files};

const EXTS: [&str; 9] = ["jpg", "jpeg", "png", "gif", "bmp", "webp", "ppm", "pgm", "pnm"];

fn hash_from_pixels(pixels: &[u8]) -> u64 {
    debug_assert_eq!(pixels.len(), 64);
    let mean = pixels.iter().map(|&p| p as f64).sum::<f64>() / pixels.len() as f64;
    let mut hash: u64 = 0;
    for (i, &p) in pixels.iter().enumerate() {
        if p as f64 >= mean {
            hash |= 1u64 << i;
        }
    }
    hash
}

/// average hash: decode (format apa pun) -> resize 8x8 -> grayscale -> bit >= rata-rata.
fn average_hash(path: &Path) -> Option<u64> {
    let img = image::open(path).ok()?;
    let small = img.resize_exact(8, 8, image::imageops::FilterType::Triangle);
    let luma = small.to_luma8();
    let pixels: Vec<u8> = luma.pixels().map(|p| p[0]).collect();
    if pixels.len() != 64 {
        return None;
    }
    Some(hash_from_pixels(&pixels))
}

fn hamming(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("photo-duplicate [folder] [--threshold N]");
        println!("Hash identik dicetak sebagai kelompok; pasangan mirip (jarak hamming <= N, default 10) juga ditampilkan.");
        return;
    }
    let dir = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let threshold: u32 = flag_value(&a, "--threshold")
        .and_then(|v| v.parse().ok())
        .unwrap_or(10);

    let files: Vec<PathBuf> = walk_files(&dir)
        .into_iter()
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .map(|e| EXTS.contains(&e.to_ascii_lowercase().as_str()))
                .unwrap_or(false)
        })
        .collect();
    if files.is_empty() {
        println!("Tidak ada gambar ({}) di {}.", EXTS.join("/"), dir.display());
        return;
    }
    let mut hashed: Vec<(PathBuf, u64)> = Vec::new();
    for f in &files {
        match average_hash(f) {
            Some(hash) => hashed.push((f.clone(), hash)),
            None => eprintln!("peringatan: gagal membaca {}", f.display()),
        }
    }

    let mut groups: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    for (p, h) in &hashed {
        groups.entry(*h).or_default().push(p.clone());
    }
    let mut printed = false;
    for (hash, paths) in groups.iter().filter(|(_, v)| v.len() > 1) {
        printed = true;
        println!("[hash {:016x}] {} file terlihat sama:", hash, paths.len());
        for p in paths {
            println!("    {}", p.display());
        }
    }
    let mut near = 0;
    for i in 0..hashed.len() {
        for j in i + 1..hashed.len() {
            let (pa, ha) = &hashed[i];
            let (pb, hb) = &hashed[j];
            if ha != hb && hamming(*ha, *hb) <= threshold {
                println!("[mirip, jarak {}] {}  <->  {}", hamming(*ha, *hb), pa.display(), pb.display());
                near += 1;
            }
        }
    }
    if !printed && near == 0 {
        println!("Dari {} gambar, tidak ditemukan duplikat/mirip di {}.", hashed.len(), dir.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hamming_works() {
        assert_eq!(hamming(0, 0), 0);
        assert_eq!(hamming(0b1010, 0b0101), 4);
    }

    #[test]
    fn hash_checker_pattern() {
        let mut px = vec![0u8; 64];
        for i in 0..64 {
            px[i] = if i % 2 == 0 { 255 } else { 0 };
        }
        let h1 = hash_from_pixels(&px);
        let h2 = hash_from_pixels(&px);
        assert_eq!(h1, h2);
        let inv: Vec<u8> = px.iter().map(|p| 255 - p).collect();
        assert_eq!(hamming(h1, hash_from_pixels(&inv)), 64);
    }
}
