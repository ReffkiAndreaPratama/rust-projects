//! ASCII Art — ubah gambar (JPG/PNG/GIF/BMP/WebP/PPM) jadi seni teks.
//! Contoh: ascii-art foto.jpg
//!         ascii-art foto.jpg --width 100 --invert
//!         ascii-art foto.png --chars " .:-=+*#%@"

use tools_shared::{args, flag_value, has_flag};

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("ascii-art <gambar> [--width N] [--chars <ramp>] [--invert]");
        return;
    }
    let Some(input) = a.iter().find(|w| !w.starts_with('-')).cloned() else {
        println!("Contoh: ascii-art foto.jpg --width 80");
        return;
    };
    let width: u32 = flag_value(&a, "--width")
        .and_then(|v| v.parse().ok())
        .unwrap_or(80)
        .clamp(8, 400);
    let ramp_str = flag_value(&a, "--chars").unwrap_or_else(|| " .:-=+*#%@".to_string());
    let ramp: Vec<char> = ramp_str.chars().collect();
    if ramp.len() < 2 {
        println!("--chars butuh minimal 2 karakter ramp.");
        return;
    }
    let invert = has_flag(&a, "--invert");

    let img = match image::open(&input) {
        Ok(i) => i,
        Err(e) => {
            println!("Gagal membuka gambar {input}: {e}");
            return;
        }
    };
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        println!("Gambar kosong.");
        return;
    }
    // karakter terminal kira-kira 2x lebih tinggi dari lebarnya
    let new_h = (((h as f64 / w as f64) * width as f64 * 0.5).round() as u32).max(1);
    let small = img.resize_exact(width, new_h, image::imageops::FilterType::Triangle);
    let luma = small.to_luma8();
    let max_idx = (ramp.len() - 1) as f64;
    for (_y, row) in luma.enumerate_rows() {
        let mut line = String::new();
        for (_x, _y, pixel) in row {
            let v = pixel[0] as f64 / 255.0;
            let mut idx = (v * max_idx).round() as usize;
            if invert {
                idx = ramp.len() - 1 - idx;
            }
            line.push(ramp[idx.min(ramp.len() - 1)]);
        }
        println!("{}", line.trim_end());
    }
}
