//! Video Compressor GUI — kompres video dengan preset ffmpeg
//! (CRF + skala + bitrate audio), tampilkan info sumber via ffprobe.
//! Contoh: video-compressor-gui [video.mp4] [--smoke]

use std::process::Command;
use tools_shared::json::parse;
use tools_shared::{args, flag_value, format_size, has_flag};

#[derive(Clone)]
struct Preset {
    name: &'static str,
    crf: u32,
    scale: Option<u32>,
    audio_kbps: u32,
}

const PRESETS: [Preset; 5] = [
    Preset { name: "Ringan (CRF 18, asli)", crf: 18, scale: None, audio_kbps: 192 },
    Preset { name: "Seimbang (CRF 23, asli)", crf: 23, scale: None, audio_kbps: 160 },
    Preset { name: "Hemat (CRF 28, asli)", crf: 28, scale: None, audio_kbps: 128 },
    Preset { name: "Hemat 720p (CRF 28)", crf: 28, scale: Some(720), audio_kbps: 128 },
    Preset { name: "Kecil 480p (CRF 32)", crf: 32, scale: Some(480), audio_kbps: 96 },
];

fn compress_args(input: &str, output: &str, preset: &Preset) -> Vec<String> {
    let mut v: Vec<String> = vec![
        "-y".into(),
        "-i".into(),
        input.to_string(),
        "-c:v".into(), "libx264".into(),
        "-preset".into(), "medium".into(),
        "-crf".into(), preset.crf.to_string(),
    ];
    if let Some(w) = preset.scale {
        v.push("-vf".into());
        v.push(format!("scale={w}:-2"));
    }
    v.push("-c:a".into());
    v.push("aac".into());
    v.push("-b:a".into());
    v.push(format!("{}k", preset.audio_kbps));
    v.push("-movflags".into());
    v.push("+faststart".into());
    v.push(output.to_string());
    v
}

fn probe_info(path: &str) -> Result<String, String> {
    let out = Command::new("ffprobe")
        .args(["-v", "error", "-show_format", "-show_streams", "-of", "json", path])
        .output()
        .map_err(|e| format!("ffprobe gagal jalan: {e}"))?;
    if !out.status.success() {
        return Err(format!("ffprobe gagal: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let v = parse(&text).map_err(|e| e.to_string())?;
    let fmt = v.get("format").cloned().unwrap_or(tools_shared::json::JsonValue::Null);
    let dur: f64 = fmt.get("duration").and_then(|x| x.as_str()).and_then(|s| s.parse().ok()).unwrap_or(0.0);
    let size: u64 = fmt.get("size").and_then(|x| x.as_str()).and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut res = String::new();
    if let Some(tools_shared::json::JsonValue::Arr(streams)) = v.get("streams") {
        for st in streams {
            if st.get("codec_type").and_then(|x| x.as_str()) == Some("video") {
                let w = st.get("width").and_then(|x| x.as_f64()).unwrap_or(0.0) as i64;
                let h = st.get("height").and_then(|x| x.as_f64()).unwrap_or(0.0) as i64;
                res = format!("{w}x{h}");
                break;
            }
        }
    }
    Ok(format!("{} · durasi {:.1}s · {}", format_size(size), dur, if res.is_empty() { "tanpa video".into() } else { res }))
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

struct CompressorApp {
    path: String,
    output: String,
    preset_idx: usize,
    info: String,
    status: String,
}

impl CompressorApp {
    fn do_probe(&mut self) {
        self.info = match probe_info(self.path.trim()) {
            Ok(i) => i,
            Err(e) => format!("probe gagal: {e}"),
        };
    }
    fn compress(&mut self) {
        let preset = &PRESETS[self.preset_idx];
        let argv = compress_args(self.path.trim(), self.output.trim(), preset);
        match run_ffmpeg(&argv) {
            Ok(_) => {
                let out_size = std::fs::metadata(self.output.trim()).map(|m| m.len()).unwrap_or(0);
                let in_size = std::fs::metadata(self.path.trim()).map(|m| m.len()).unwrap_or(0);
                let pct = if in_size > 0 { out_size as f64 / in_size as f64 * 100.0 } else { 0.0 };
                self.status = format!(
                    "Selesai ({}): {} -> {} ({:.1}% dari asli)",
                    preset.name,
                    format_size(in_size),
                    format_size(out_size),
                    pct
                );
            }
            Err(e) => self.status = format!("Kompresi gagal: {e}"),
        }
    }
}

impl eframe::App for CompressorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🗜️ Video Compressor");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(440.0).hint_text("video.mp4"));
                if ui.button("🔍 Info sumber").clicked() {
                    self.do_probe();
                }
            });
            if !self.info.is_empty() {
                ui.label(&self.info);
            }
            ui.horizontal(|ui| {
                ui.label("Preset:");
                egui::ComboBox::from_label("").selected_text(PRESETS[self.preset_idx].name).show_ui(ui, |ui| {
                    for (i, p) in PRESETS.iter().enumerate() {
                        ui.selectable_value(&mut self.preset_idx, i, p.name);
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.output).desired_width(260.0).hint_text("hasil.mp4"));
                if ui.button("🗜️ Kompres sekarang").clicked() {
                    self.compress();
                }
            });
            ui.label(&self.status);
            ui.label("CRF lebih tinggi = file lebih kecil tapi kualitas turun. Memakai ffmpeg (libx264) di PATH.");
        });
    }
}

fn smoke() {
    let tmp = std::env::temp_dir();
    let src = tmp.join("batch12-compress-src.mp4");
    let out = tmp.join("batch12-compress-out.mp4");
    let src_s = src.display().to_string();
    let gen = run_ffmpeg(&[
        "-y".into(), "-f".into(), "lavfi".into(), "-i".into(),
        "testsrc2=duration=4:size=854x480:rate=24".into(),
        "-c:v".into(), "libx264".into(), "-preset".into(), "veryfast".into(), "-crf".into(), "12".into(),
        "-pix_fmt".into(), "yuv420p".into(), src_s.clone(),
    ]);
    if let Err(e) = gen {
        println!("smoke: gagal generate video uji: {e}");
        return;
    }
    let src_size = std::fs::metadata(&src).map(|m| m.len()).unwrap_or(0);
    let argv = compress_args(&src_s, &out.display().to_string(), &PRESETS[2]);
    match run_ffmpeg(&argv) {
        Ok(_) => {
            let out_size = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
            println!(
                "smoke: {} -> {} byte ({:.1}%) preset hemat CRF28",
                src_size,
                out_size,
                if src_size > 0 { out_size as f64 / src_size as f64 * 100.0 } else { 0.0 }
            );
        }
        Err(e) => println!("smoke: kompresi gagal: {e}"),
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
        println!("video-compressor-gui [video.mp4] — kompres via preset ffmpeg CRF. --smoke tes kompres video uji.");
        return;
    }
    if has_flag(&a, "--smoke") {
        smoke();
        return;
    }
    let mut app = CompressorApp {
        path: path.clone(),
        output: "hasil-kompres.mp4".into(),
        preset_idx: 1,
        info: String::new(),
        status: String::new(),
    };
    if std::path::Path::new(&path).exists() {
        app.do_probe();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([920.0, 520.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Video Compressor", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_include_crf() {
        let v = compress_args("in.mp4", "out.mp4", &PRESETS[3]);
        assert!(v.contains(&"28".to_string()));
        assert!(v.iter().any(|x| x == "scale=720:-2"));
    }
}
