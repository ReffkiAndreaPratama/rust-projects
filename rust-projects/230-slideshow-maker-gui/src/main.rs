//! Slideshow Maker GUI — ubah folder gambar menjadi video slideshow MP4
//! via ffmpeg (segmen per gambar + concat). Atur detik per slide & lebar video.
//! Contoh: slideshow-maker-gui [folder] [--smoke]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tools_shared::{args, format_size};

const EXTS: [&str; 7] = ["jpg", "jpeg", "png", "gif", "bmp", "webp", "ppm"];

fn scan_images(folder: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = match fs::read_dir(folder) {
        Ok(rd) => rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| EXTS.contains(&e.to_ascii_lowercase().as_str()))
                    .unwrap_or(false)
            })
            .collect(),
        Err(_) => Vec::new(),
    };
    v.sort();
    v
}

fn run_ffmpeg(argsv: &[String]) -> Result<String, String> {
    let out = Command::new("ffmpeg")
        .args(argsv)
        .output()
        .map_err(|e| format!("ffmpeg tidak bisa dijalankan: {e}"))?;
    let tail = |b: &[u8]| -> String {
        let s = String::from_utf8_lossy(b).into_owned();
        s[s.len().saturating_sub(800)..].to_string()
    };
    if out.status.success() {
        Ok(tail(&out.stderr))
    } else {
        Err(format!("ffmpeg gagal (exit {:?}):\n{}", out.status.code(), tail(&out.stderr)))
    }
}

fn make_slideshow(images: &[PathBuf], secs_per_slide: f64, width: u32, output: &str) -> Result<(usize, u64), String> {
    if images.is_empty() {
        return Err("tidak ada gambar".into());
    }
    let width = width.clamp(160, 3840);
    let secs = secs_per_slide.max(0.2);
    let work = std::env::temp_dir().join("batch11-slideshow-segments");
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let mut segments: Vec<PathBuf> = Vec::new();
    for (i, img) in images.iter().enumerate() {
        let seg = work.join(format!("seg{:03}.mp4", i + 1));
        let argv = vec![
            "-y".into(),
            "-loop".into(), "1".into(),
            "-t".into(), format!("{secs:.3}"),
            "-i".into(), img.display().to_string(),
            "-vf".into(), format!("scale={width}:-2,fps=30,format=yuv420p"),
            "-c:v".into(), "libx264".into(),
            seg.display().to_string(),
        ];
        run_ffmpeg(&argv).map_err(|e| format!("segmen {} gagal: {e}", img.display()))?;
        segments.push(seg);
    }
    let list_path = work.join("concat.txt");
    let mut list_text = String::new();
    for seg in &segments {
        let escaped = seg.display().to_string().replace('\'', "'\\''");
        list_text.push_str(&format!("file '{escaped}'\n"));
    }
    fs::write(&list_path, &list_text).map_err(|e| e.to_string())?;
    let argv = vec![
        "-y".into(),
        "-f".into(), "concat".into(),
        "-safe".into(), "0".into(),
        "-i".into(), list_path.display().to_string(),
        "-c".into(), "copy".into(),
        output.to_string(),
    ];
    let result = run_ffmpeg(&argv);
    let _ = fs::remove_dir_all(&work);
    result?;
    let size = fs::metadata(output).map(|m| m.len()).map_err(|e| e.to_string())?;
    Ok((segments.len(), size))
}

struct SlideshowApp {
    folder: String,
    images: Vec<PathBuf>,
    secs: String,
    width: String,
    output: String,
    texture: Option<egui::TextureHandle>,
    status: String,
}

impl SlideshowApp {
    fn refresh(&mut self, ctx: &egui::Context) {
        let _ = ctx;
        self.images = scan_images(Path::new(self.folder.trim()));
        self.texture = None;
        self.status = format!("{} gambar ditemukan di {}", self.images.len(), self.folder.trim());
    }
    fn create(&mut self) {
        let secs: f64 = self.secs.trim().parse().unwrap_or(2.0);
        let width: u32 = self.width.trim().parse().unwrap_or(1280);
        match make_slideshow(&self.images, secs, width, self.output.trim()) {
            Ok((n, size)) => {
                self.status = format!(
                    "Slideshow jadi: {n} slide × {secs:.1}s -> {} ({})",
                    self.output.trim(),
                    format_size(size)
                )
            }
            Err(e) => self.status = format!("Gagal membuat slideshow: {e}"),
        }
    }
}

impl eframe::App for SlideshowApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🎞️ Slideshow Maker");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.folder).desired_width(430.0).hint_text("folder-gambar"));
                if ui.button("Muat folder").clicked() {
                    self.refresh(ctx);
                }
            });
            ui.horizontal(|ui| {
                ui.label("Detik per slide:");
                ui.add(egui::TextEdit::singleline(&mut self.secs).desired_width(70.0));
                ui.label("Lebar video px:");
                ui.add(egui::TextEdit::singleline(&mut self.width).desired_width(80.0));
                ui.add(egui::TextEdit::singleline(&mut self.output).desired_width(220.0).hint_text("slideshow.mp4"));
                if ui.button("🎬 Buat slideshow").clicked() {
                    self.create();
                }
            });
            ui.label(&self.status);
            ui.label(format!("{} gambar terpilih (urut nama file).", self.images.len()));
            for p in self.images.iter().take(12) {
                ui.label(format!("• {}", p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
            }
            if self.images.len() > 12 {
                ui.label(format!("… dan {} lainnya", self.images.len() - 12));
            }
        });
    }
}

fn main() {
    let a = args();
    let folder = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| ".".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("slideshow-maker-gui [folder] — video slideshow MP4 dari gambar via ffmpeg. --smoke tes buat video temp.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let images = scan_images(Path::new(&folder));
        let tmp = std::env::temp_dir().join("batch11-slideshow-smoke.mp4");
        match make_slideshow(&images, 0.5, 640, &tmp.display().to_string()) {
            Ok((n, size)) => println!("smoke: {n} slide -> {} byte di {}", size, tmp.display()),
            Err(e) => println!("smoke: {e} (folder: {folder})"),
        }
        let _ = std::fs::remove_file(&tmp);
        return;
    }
    let app = SlideshowApp {
        folder,
        images: Vec::new(),
        secs: "2".into(),
        width: "1280".into(),
        output: "slideshow.mp4".into(),
        texture: None,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Slideshow Maker", options, Box::new(move |_cc| Ok(Box::new(app))));
}
