//! Video to GIF GUI — potong segmen video menjadi GIF via ffmpeg
//! (start, durasi, fps, lebar). Contoh: video-to-gif-gui [video.mp4] [--smoke]

use std::process::Command;
use tools_shared::{args, flag_value, has_flag};

fn gif_args(input: &str, start: f64, dur: f64, fps: u32, width: u32, output: &str) -> Vec<String> {
    let width = width.max(16);
    let fps = fps.clamp(1, 60);
    vec![
        "-y".into(),
        "-ss".into(),
        format!("{start:.3}"),
        "-i".into(),
        input.to_string(),
        "-t".into(),
        format!("{dur:.3}"),
        "-vf".into(),
        format!("fps={fps},scale={width}:-1:flags=lanczos"),
        output.to_string(),
    ]
}

fn run_ffmpeg(argsv: &[String]) -> Result<String, String> {
    let out = Command::new("ffmpeg")
        .args(argsv)
        .output()
        .map_err(|e| format!("ffmpeg tidak bisa dijalankan: {e}"))?;
    let tail = |b: &[u8]| -> String {
        let s = String::from_utf8_lossy(b).into_owned();
        s[s.len().saturating_sub(900)..].to_string()
    };
    if out.status.success() {
        Ok(tail(&out.stderr))
    } else {
        Err(format!(
            "ffmpeg gagal (exit {:?}):\n{}",
            out.status.code(),
            tail(&out.stderr)
        ))
    }
}

struct VideoGifApp {
    path: String,
    output: String,
    start: String,
    duration: String,
    fps: String,
    width: String,
    status: String,
}

impl VideoGifApp {
    fn convert(&mut self) {
        let parse_f = |s: &str, def: f64| s.trim().parse::<f64>().unwrap_or(def);
        let start = parse_f(&self.start, 0.0).max(0.0);
        let dur = parse_f(&self.duration, 3.0).max(0.1);
        let fps: u32 = self.fps.trim().parse().unwrap_or(12);
        let width: u32 = self.width.trim().parse().unwrap_or(480);
        let argv = gif_args(self.path.trim(), start, dur, fps, width, self.output.trim());
        match run_ffmpeg(&argv) {
            Ok(_) => {
                let size = std::fs::metadata(self.output.trim()).map(|m| m.len()).unwrap_or(0);
                self.status = format!(
                    "GIF jadi: {} ({} byte) — segmen {start:.1}s +{dur:.1}s @ {fps}fps",
                    self.output.trim(),
                    size
                );
            }
            Err(e) => self.status = format!("Konversi gagal: {e}"),
        }
    }
}

impl eframe::App for VideoGifApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🎞️ Video -> GIF");
            ui.horizontal(|ui| {
                ui.label("Video masuk:");
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(460.0).hint_text("video.mp4"));
            });
            ui.horizontal(|ui| {
                ui.label("Mulai (detik):");
                ui.add(egui::TextEdit::singleline(&mut self.start).desired_width(80.0));
                ui.label("Durasi (detik):");
                ui.add(egui::TextEdit::singleline(&mut self.duration).desired_width(80.0));
                ui.label("FPS:");
                ui.add(egui::TextEdit::singleline(&mut self.fps).desired_width(60.0));
                ui.label("Lebar px:");
                ui.add(egui::TextEdit::singleline(&mut self.width).desired_width(70.0));
            });
            ui.horizontal(|ui| {
                ui.label("Output GIF:");
                ui.add(egui::TextEdit::singleline(&mut self.output).desired_width(260.0));
                if ui.button("🎬 Buat GIF").clicked() {
                    self.convert();
                }
            });
            ui.label(&self.status);
            ui.label("Memakai ffmpeg di PATH. GIF terbaik untuk klip pendek beberapa detik.");
        });
    }
}

fn smoke() {
    let tmp = std::env::temp_dir();
    let src = tmp.join("batch10-v2gif-src.mp4");
    let out = tmp.join("batch10-v2gif-out.gif");
    let src_s = src.display().to_string();
    let gen = run_ffmpeg(&[
        "-y".into(), "-f".into(), "lavfi".into(), "-i".into(),
        "testsrc2=duration=4:size=320x240:rate=20".into(),
        "-c:v".into(), "libx264".into(), "-pix_fmt".into(), "yuv420p".into(), src_s.clone(),
    ]);
    if let Err(e) = gen {
        println!("smoke: gagal generate video uji: {e}");
        return;
    }
    let argv = gif_args(&src_s, 0.5, 1.5, 10, 240, &out.display().to_string());
    match run_ffmpeg(&argv) {
        Ok(_) => {
            let size = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
            let header = std::fs::read(&out).map(|b| String::from_utf8_lossy(&b[..6.min(b.len())]).into_owned()).unwrap_or_default();
            println!("smoke: GIF {header:?} {size} byte dari segmen 0.5s+1.5s");
        }
        Err(e) => println!("smoke: konversi gagal: {e}"),
    }
    let _ = std::fs::remove_file(&src);
    let _ = std::fs::remove_file(&out);
}

fn main() {
    let a = args();
    let path = flag_value(&a, "--file")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "video.mp4".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("video-to-gif-gui [video] — potong segmen video jadi GIF (ffmpeg). --smoke tes generate+convert.");
        return;
    }
    if has_flag(&a, "--smoke") {
        smoke();
        return;
    }
    let app = VideoGifApp {
        path,
        output: "potongan.gif".into(),
        start: "0".into(),
        duration: "3".into(),
        fps: "12".into(),
        width: "480".into(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([880.0, 480.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Video to GIF", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_shape() {
        let v = gif_args("in.mp4", 1.0, 2.0, 12, 480, "out.gif");
        assert!(v.contains(&"fps=12,scale=480:-1:flags=lanczos".to_string()));
        assert_eq!(v.last().unwrap(), "out.gif");
    }
}
