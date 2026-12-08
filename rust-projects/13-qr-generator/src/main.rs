//! QR Generator — ubah teks/link jadi QR code di terminal, opsional SVG.
//! Contoh: qr-generator "https://contoh.com"
//!         qr-generator --svg qr.svg "Halo, dunia!"

use qrcode::render::svg::Color;
use qrcode::QrCode;
use std::fs;
use tools_shared::{args, flag_value, has_flag};

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("qr-generator — buat QR code dari teks");
        println!("  qr-generator <teks...>              tampilkan QR di terminal");
        println!("  qr-generator --svg <path.svg> <teks> simpan juga versi SVG");
        println!("  qr-generator --png <path.png> <teks> simpan juga versi PNG (512px)");
        println!("  qr-generator --file mekanisme.txt   baca teks dari file");
        return;
    }
    let text: String = match flag_value(&a, "--file") {
        Some(f) => fs::read_to_string(&f).unwrap_or_else(|e| {
            eprintln!("gagal membaca file: {e}");
            String::new()
        }),
        None => a
            .iter()
            .filter(|w| !w.starts_with('-'))
            .cloned()
            .collect::<Vec<_>>()
            .join(" "),
    };
    let text = text.trim();
    if text.is_empty() {
        println!("Teks kosong. Contoh: qr-generator \"https://example.com\"");
        return;
    }
    let Ok(code) = QrCode::new(text.as_bytes()) else {
        println!("Teks terlalu panjang untuk QR code.");
        return;
    };
    if let Some(path) = flag_value(&a, "--png") {
        let image = code.render::<image::Luma<u8>>().min_dimensions(512, 512).build();
        match image.save(&path) {
            Ok(()) => eprintln!("PNG disimpan ke {path}"),
            Err(e) => eprintln!("gagal menyimpan PNG: {e}"),
        }
    }
    if let Some(path) = flag_value(&a, "--svg") {
        let image = code.render::<Color>().min_dimensions(20, 20).build();
        match fs::write(&path, image) {
            Ok(()) => eprintln!("SVG disimpan ke {path}"),
            Err(e) => eprintln!("gagal menyimpan SVG: {e}"),
        }
    }
    let rendered = code
        .render::<qrcode::render::unicode::Dense1x2>()
        .dark_color(qrcode::render::unicode::Dense1x2::Dark)
        .light_color(qrcode::render::unicode::Dense1x2::Light)
        .build();
    println!("{rendered}");
}
