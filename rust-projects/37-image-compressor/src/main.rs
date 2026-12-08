//! Image Compressor v2 — perkecil & kompres ulang gambar (JPEG/PNG/PPM/GIF/BMP/WebP).
//! Mode terminal: image-compressor foto.jpg foto-kecil.jpg --max-width 1200 --quality 75
//! Mode GUI:      image-compressor --gui   (drag-&-drop file ke jendela)

use std::error::Error;
use std::fs;
use std::io::Cursor;
use std::path::Path;
use tools_shared::{args, flag_value, format_size};

fn do_compress(
    input: &str,
    output: &str,
    max_w: u32,
    quality: u8,
    max_h: Option<u32>,
) -> Result<String, Box<dyn Error>> {
    let img = image::open(input)?;
    let (w, h) = (img.width(), img.height());
    let mut scale = (max_w as f64 / w as f64).min(1.0);
    if let Some(mh) = max_h {
        if mh > 0 {
            scale = scale.min(mh as f64 / h as f64);
        }
    }
    let (nw, nh) = (
        ((w as f64 * scale).round() as u32).max(1),
        ((h as f64 * scale).round() as u32).max(1),
    );
    let resized = if (nw, nh) != (w, h) {
        img.resize_exact(nw, nh, image::imageops::FilterType::Triangle)
    } else {
        img
    };

    let ext = Path::new(output)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if ext == "jpg" || ext == "jpeg" {
        let mut bytes: Vec<u8> = Vec::new();
        {
            let mut cursor = Cursor::new(&mut bytes);
            let mut enc =
                image::codecs::jpeg::JpegEncoder::new_with_quality(&mut cursor, quality);
            enc.encode_image(&resized)?;
        }
        fs::write(output, &bytes)?;
    } else if let Some(fmt) = image::ImageFormat::from_extension(&ext) {
        resized.save_with_format(output, fmt)?;
    } else {
        resized.save_with_format(output, image::ImageFormat::Jpeg)?;
    }

    let before = fs::metadata(input).map(|m| m.len()).unwrap_or(0);
    let after = fs::metadata(output).map(|m| m.len()).unwrap_or(0);
    let pct = if before > 0 {
        after as f64 / before as f64 * 100.0
    } else {
        100.0
    };
    Ok(format!(
        "{input} ({w}x{h}, {}) -> {output} ({nw}x{nh}, {})\nUkuran menjadi {pct:.1}% dari aslinya (hemat {}).",
        format_size(before),
        format_size(after),
        format_size(before.saturating_sub(after))
    ))
}

fn default_output(input: &str) -> String {
    let p = Path::new(input);
    let stem = p.file_stem().unwrap_or_default().to_string_lossy();
    let ext = p
        .extension()
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_else(|| "jpg".into());
    match p.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            parent.join(format!("{stem}-kecil.{ext}")).display().to_string()
        }
        _ => format!("{stem}-kecil.{ext}"),
    }
}

fn run_cli() -> Result<(), Box<dyn Error>> {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("image-compressor <input> <output> [--max-width N] [--max-height N] [--quality 1-100]");
        println!("image-compressor --gui   buka GUI (drag-&-drop file ke jendela)");
        println!("Format output mengikuti ekstensi: .jpg/.jpeg (kualitas bisa diatur), .png, .ppm, dst.");
        return Ok(());
    }
    let Some(input) = a.iter().find(|w| !w.starts_with('-')).cloned() else {
        println!("Contoh: image-compressor foto.jpg foto-kecil.jpg --max-width 1200 --quality 75");
        return Ok(());
    };
    let output = a
        .iter()
        .skip(1)
        .find(|w| !w.starts_with('-') && Path::new(w.as_str()).extension().is_some())
        .cloned()
        .unwrap_or_else(|| default_output(&input));
    let max_w: u32 = flag_value(&a, "--max-width")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1200);
    let max_h: Option<u32> = flag_value(&a, "--max-height").and_then(|v| v.parse().ok());
    let quality: u8 = flag_value(&a, "--quality")
        .and_then(|v| v.parse().ok())
        .unwrap_or(80)
        .clamp(1, 100);
    println!("{}", do_compress(&input, &output, max_w, quality, max_h)?);
    Ok(())
}

// ---------------------------------------------------------------- GUI (egui)

struct GuiApp {
    input: String,
    output: String,
    max_width: f64,
    quality: f64,
    status: String,
}

impl Default for GuiApp {
    fn default() -> Self {
        GuiApp {
            input: String::new(),
            output: String::new(),
            max_width: 1200.0,
            quality: 80.0,
            status: "Tarik & lepas file gambar ke jendela ini, atau ketik path-nya.".into(),
        }
    }
}

impl eframe::App for GuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if let Some(f) = dropped.first() {
            if let Some(p) = &f.path {
                self.input = p.display().to_string();
                if self.output.is_empty() {
                    self.output = default_output(&self.input);
                }
                self.status = format!("File dipilih: {}", self.input);
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Kompresor Gambar");
            ui.label("Input:");
            ui.add(
                egui::TextEdit::singleline(&mut self.input)
                    .desired_width(420.0)
                    .hint_text("path/file.png atau seret file ke sini"),
            );
            ui.label("Output:");
            ui.add(
                egui::TextEdit::singleline(&mut self.output)
                    .desired_width(420.0)
                    .hint_text("kosong = otomatis <nama>-kecil.ext"),
            );
            ui.add(egui::Slider::new(&mut self.max_width, 100.0..=4000.0).text("Lebar maks (px)"));
            ui.add(egui::Slider::new(&mut self.quality, 1.0..=100.0).text("Kualitas JPEG"));
            if ui.button("Kompres").clicked() {
                if self.input.trim().is_empty() {
                    self.status = "Pilih file input dulu (drag-&-drop atau ketik path).".into();
                } else {
                    let out = if self.output.trim().is_empty() {
                        default_output(&self.input)
                    } else {
                        self.output.clone()
                    };
                    self.output = out.clone();
                    self.status = match do_compress(
                        self.input.trim(),
                        &out,
                        self.max_width.round() as u32,
                        self.quality.round() as u8,
                        None,
                    ) {
                        Ok(msg) => msg,
                        Err(e) => format!("Gagal: {e}"),
                    };
                }
            }
            ui.separator();
            ui.label(&self.status);
        });
    }
}

fn run_gui() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([520.0, 360.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Kompresor Gambar",
        options,
        Box::new(|_cc| Ok(Box::new(GuiApp::default()))),
    );
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--gui") {
        run_gui();
        return;
    }
    if let Err(e) = run_cli() {
        eprintln!("error: {e}");
    }
}
