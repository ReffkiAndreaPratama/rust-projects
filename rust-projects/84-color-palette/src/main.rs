//! Color Palette — ekstrak warna dominan dari gambar dengan kuantisasi 4-bit.
//! Contoh: color-palette foto.jpg
//!         color-palette foto.jpg --colors 10

use std::collections::HashMap;
use tools_shared::{args, flag_value, has_flag};

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("color-palette <gambar> [--colors N] [--size N]");
        return;
    }
    let Some(input) = a.iter().find(|w| !w.starts_with('-')).cloned() else {
        println!("Contoh: color-palette foto.jpg --colors 8");
        return;
    };
    let top_n: usize = flag_value(&a, "--colors")
        .and_then(|v| v.parse().ok())
        .unwrap_or(8)
        .clamp(1, 64);
    let size: u32 = flag_value(&a, "--size")
        .and_then(|v| v.parse().ok())
        .unwrap_or(120)
        .clamp(8, 2000);

    let img = match image::open(&input) {
        Ok(i) => i,
        Err(e) => {
            println!("Gagal membuka gambar {input}: {e}");
            return;
        }
    };
    let small = img.thumbnail(size, size).to_rgb8();
    // bucket -> (count, sum_r, sum_g, sum_b)
    let mut buckets: HashMap<(u8, u8, u8), (usize, u64, u64, u64)> = HashMap::new();
    let mut total = 0usize;
    for p in small.pixels() {
        let key = (p[0] >> 4, p[1] >> 4, p[2] >> 4);
        let e = buckets.entry(key).or_insert((0, 0, 0, 0));
        e.0 += 1;
        e.1 += p[0] as u64;
        e.2 += p[1] as u64;
        e.3 += p[2] as u64;
        total += 1;
    }
    let mut v: Vec<(usize, u64, u64, u64)> = buckets.into_values().collect();
    v.sort_by_key(|(count, _, _, _)| std::cmp::Reverse(*count));
    println!("Palet warna dominan dari {input} (dianalisis {} piksel):", total);
    for (count, sr, sg, sb) in v.iter().take(top_n) {
        let (r, g, b) = (
            (sr / *count as u64) as u8,
            (sg / *count as u64) as u8,
            (sb / *count as u64) as u8,
        );
        let pct = *count as f64 / total.max(1) as f64 * 100.0;
        print!(
            "\x1b[48;2;{r};{g};{b}m      \x1b[0m #{r:02X}{g:02X}{b:02X}  {pct:5.1}%  ({count} piksel)\n",
        );
    }
}
