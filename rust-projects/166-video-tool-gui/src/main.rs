//! Video Tool GUI — info media via ffprobe + konversi via ffmpeg (subprocess).
//! Preset: MP4 H.264, WebM VP9, MP3 (audio saja), GIF. Ambil thumbnail di detik tertentu.
//! Butuh ffmpeg/ffprobe terinstall di PATH. Contoh: video-tool-gui [video.mp4] [--smoke]

use std::path::Path;
use std::process::Command;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value, format_size};

const PRESETS: [(&str, &[&str]); 4] = [
    ("MP4 H.264 (umum)", &["-c:v", "libx264", "-crf", "23", "-preset", "medium", "-c:a", "aac", "-b:a", "160k"]),
    ("WebM VP9", &["-c:v", "libvpx-vp9", "-b:v", "0", "-crf", "32", "-c:a", "libopus"]),
    ("MP3 audio saja", &["-vn", "-c:a", "libmp3lame", "-b:a", "192k"]),
    ("GIF 15fps kecil", &["-vf", "fps=15,scale=480:-1:flags=lanczos", "-loop", "0"]),
];

#[derive(Clone, Default)]
struct VideoInfo {
    duration: f64,
    size_bytes: u64,
    bit_rate: u64,
    lines: Vec<String>,
}

fn duration_label(sec: f64) -> String {
    let s = sec.round() as i64;
    format!("{}: {:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
}

fn probe(path: &str) -> Result<VideoInfo, String> {
    let out = Command::new("ffprobe")
        .args([
            "-v", "error", "-show_format", "-show_streams", "-of", "json", path,
        ])
        .output()
        .map_err(|e| format!("ffprobe tidak bisa dijalankan (ffmpeg terinstall?): {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "ffprobe gagal: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let v = parse(&text).map_err(|e| format!("parse JSON ffprobe gagal: {e}"))?;
    let mut info = VideoInfo::default();
    if let Some(fmt) = v.get("format") {
        info.duration = fmt.get("duration").and_then(|x| x.as_str()).and_then(|s| s.parse().ok()).unwrap_or(0.0);
        info.size_bytes = fmt.get("size").and_then(|x| x.as_str()).and_then(|s| s.parse().ok()).unwrap_or(0);
        info.bit_rate = fmt.get("bit_rate").and_then(|x| x.as_str()).and_then(|s| s.parse().ok()).unwrap_or(0);
        if let Some(name) = fmt.get("format_name").and_then(|x| x.as_str()) {
            info.lines.push(format!("Format: {name}"));
        }
    }
    if let Some(JsonValue::Arr(streams)) = v.get("streams") {
        for st in streams {
            let ctype = st.get("codec_type").and_then(|x| x.as_str()).unwrap_or("?");
            let codec = st.get("codec_name").and_then(|x| x.as_str()).unwrap_or("?");
            if ctype == "video" {
                let w = st.get("width").and_then(|x| x.as_f64()).unwrap_or(0.0) as i64;
                let h = st.get("height").and_then(|x| x.as_f64()).unwrap_or(0.0) as i64;
                let fps = st.get("avg_frame_rate").and_then(|x| x.as_str()).unwrap_or("");
                info.lines.push(format!("Video: {codec} {w}x{h} @ {fps} fps"));
            } else if ctype == "audio" {
                let ch = st.get("channels").and_then(|x| x.as_f64()).unwrap_or(0.0) as i64;
                let sr = st.get("sample_rate").and_then(|x| x.as_str()).unwrap_or("");
                info.lines.push(format!("Audio: {codec} {ch} channel @ {sr} Hz"));
            } else {
                info.lines.push(format!("{ctype}: {codec}"));
            }
        }
    }
    if info.lines.is_empty() && info.duration <= 0.0 {
        return Err("ffprobe tidak menemukan stream media (file mungkin bukan media valid)".into());
    }
    Ok(info)
}

fn run_ffmpeg(argsv: &[&str]) -> Result<String, String> {
    let out = Command::new("ffmpeg")
        .args(argsv)
        .output()
        .map_err(|e| format!("ffmpeg tidak bisa dijalankan: {e}"))?;
    let tail = |b: &[u8]| -> String {
        let s = String::from_utf8_lossy(b).into_owned();
        s[s.len().saturating_sub(1200)..].to_string()
    };
    if out.status.success() {
        Ok(tail(&out.stderr))
    } else {
        Err(format!("ffmpeg gagal (exit {:?}):\n{}", out.status.code(), tail(&out.stderr)))
    }
}

fn extract_thumbnail(video: &str, out_jpg: &str, at_sec: f64) -> Result<(), String> {
    run_ffmpeg(&[
        "-y", "-ss", &at_sec.to_string(), "-i", video, "-frames:v", "1", "-q:v", "3",
        out_jpg,
    ])?;
    if Path::new(out_jpg).exists() {
        Ok(())
    } else {
        Err("ffmpeg selesai tapi thumbnail tidak terbentuk".into())
    }
}

fn convert(video: &str, out_path: &str, preset_idx: usize) -> Result<u64, String> {
    let mut argv: Vec<&str> = vec!["-y", "-i", video];
    argv.extend_from_slice(PRESETS[preset_idx.min(PRESETS.len() - 1)].1);
    argv.push(out_path);
    run_ffmpeg(&argv)?;
    std::fs::metadata(out_path).map(|m| m.len()).map_err(|e| e.to_string())
}

struct VideoApp {
    path: String,
    output: String,
    preset: usize,
    at_sec: String,
    info: Option<VideoInfo>,
    texture: Option<egui::TextureHandle>,
    status: String,
}

impl VideoApp {
    fn do_probe(&mut self) {
        match probe(self.path.trim()) {
            Ok(info) => {
                self.status = format!(
                    "Durasi {} · {} · bitrate {} kbps",
                    duration_label(info.duration),
                    format_size(info.size_bytes),
                    info.bit_rate / 1000
                );
                self.info = Some(info);
            }
            Err(e) => self.status = format!("Gagal probe: {e}"),
        }
    }
    fn do_thumbnail(&mut self, ctx: &egui::Context) {
        let out = "video-thumbnail.jpg";
        let at: f64 = self.at_sec.trim().parse().unwrap_or(1.0);
        match extract_thumbnail(self.path.trim(), out, at) {
            Ok(()) => match image::open(out) {
                Ok(img) => {
                    let rgb = img.thumbnail(900, 620).to_rgb8();
                    let color = egui::ColorImage::from_rgb([rgb.width() as usize, rgb.height() as usize], &rgb.into_raw());
                    self.texture = Some(ctx.load_texture("video-thumb", color, egui::TextureOptions::default()));
                    self.status = format!("Thumbnail @ {at:.1} dtk tersimpan ke {out}");
                }
                Err(e) => self.status = format!("Thumbnail jadi tapi gagal dibuka: {e}"),
            },
            Err(e) => self.status = format!("Gagal ambil thumbnail: {e}"),
        }
    }
    fn do_convert(&mut self) {
        match convert(self.path.trim(), self.output.trim(), self.preset) {
            Ok(size) => self.status = format!(
                "Konversi selesai ({}): {} -> {}",
                PRESETS[self.preset].0,
                self.path.trim(),
                format_size(size)
            ),
            Err(e) => self.status = format!("Konversi gagal: {e}"),
        }
    }
}

impl eframe::App for VideoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(430.0).hint_text("video.mp4"));
                if ui.button("🔍 Info media").clicked() {
                    self.do_probe();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Thumbnail @ detik:");
                ui.add(egui::TextEdit::singleline(&mut self.at_sec).desired_width(70.0));
                if ui.button("🖼 Ambil thumbnail").clicked() {
                    self.do_thumbnail(ctx);
                }
            });
            ui.horizontal(|ui| {
                ui.label("Preset:");
                egui::ComboBox::from_id_source("preset")
                    .selected_text(PRESETS[self.preset].0)
                    .show_ui(ui, |ui| {
                        for (i, (name, _)) in PRESETS.iter().enumerate() {
                            ui.selectable_value(&mut self.preset, i, *name);
                        }
                    });
                ui.add(egui::TextEdit::singleline(&mut self.output).desired_width(200.0).hint_text("hasil.mp4"));
                if ui.button("🎬 Konversi").clicked() {
                    self.do_convert();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if let Some(info) = &self.info {
                    ui.heading("Info media (ffprobe)");
                    for line in &info.lines {
                        ui.label(line);
                    }
                    ui.label(format!("Durasi: {} ({:.1} detik)", duration_label(info.duration), info.duration));
                    ui.separator();
                }
                match &self.texture {
                    Some(tex) => {
                        let size = tex.size_vec2();
                        let avail = ui.available_size();
                        let scale = (avail.x / size.x).min(avail.y / size.y).min(1.0);
                        ui.add(egui::Image::new((tex.id(), size * scale)))
                    }
                    None => ui.label("Masukkan path video lalu klik Info media / Ambil thumbnail. Preset konversi berjalan lewat ffmpeg."),
                }
            });
        });
    }
}

fn smoke() {
    let tmp = std::env::temp_dir();
    let src = tmp.join("batch8-video-smoke-src.mp4");
    let dst_mp4 = tmp.join("batch8-video-smoke-out.mp4");
    let thumb = tmp.join("batch8-video-smoke-thumb.jpg");
    let src_s = src.display().to_string();
    match run_ffmpeg(&[
        "-y", "-f", "lavfi", "-i", "color=c=blue:s=320x240:d=2", "-c:v", "libx264",
        "-pix_fmt", "yuv420p", &src_s,
    ]) {
        Ok(_) => {}
        Err(e) => {
            println!("smoke: gagal membuat video uji via ffmpeg: {e}");
            return;
        }
    }
    match probe(&src_s) {
        Ok(info) => println!(
            "smoke: probe {} durasi {:.1} dtk, {} ({})",
            src_s,
            info.duration,
            info.lines.join("; "),
            format_size(info.size_bytes)
        ),
        Err(e) => println!("smoke: probe gagal: {e}"),
    }
    match extract_thumbnail(&src_s, &thumb.display().to_string(), 0.5) {
        Ok(()) => println!("smoke: thumbnail {} byte", std::fs::metadata(&thumb).map(|m| m.len()).unwrap_or(0)),
        Err(e) => println!("smoke: thumbnail gagal: {e}"),
    }
    match convert(&src_s, &dst_mp4.display().to_string(), 0) {
        Ok(sz) => println!("smoke: konversi MP4 -> {} byte", sz),
        Err(e) => println!("smoke: konversi gagal: {e}"),
    }
    let _ = std::fs::remove_file(&src);
    let _ = std::fs::remove_file(&dst_mp4);
    let _ = std::fs::remove_file(&thumb);
}

fn main() {
    let a = args();
    let path = flag_value(&a, "--file")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "video.mp4".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("video-tool-gui [video] — info media ffprobe + konversi ffmpeg. --smoke: tes generate/probe/convert.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        smoke();
        return;
    }
    let mut app = VideoApp {
        path: path.clone(),
        output: "hasil.mp4".into(),
        preset: 0,
        at_sec: "1".into(),
        info: None,
        texture: None,
        status: String::new(),
    };
    if Path::new(&path).exists() {
        app.do_probe();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 700.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Video Tool", options, Box::new(move |_cc| Ok(Box::new(app))));
}
