//! Audio Cutter GUI — potong segmen audio via ffmpeg
//! (MP3/WAV/M4A), didahului info durasi via ffprobe.
//! Contoh: audio-cutter-gui [lagu.mp3] [--smoke]

use std::process::Command;
use tools_shared::json::parse;
use tools_shared::{args, flag_value, has_flag};

const FORMATS: [(&str, &str, &[&str]); 3] = [
    ("MP3", ".mp3", &["-c:a", "libmp3lame", "-b:a", "192k"]),
    ("WAV", ".wav", &["-c:a", "pcm_s16le"]),
    ("M4A (AAC)", ".m4a", &["-c:a", "aac", "-b:a", "160k"]),
];

fn probe_duration(path: &str) -> Result<f64, String> {
    let out = Command::new("ffprobe")
        .args(["-v", "error", "-show_format", "-of", "json", path])
        .output()
        .map_err(|e| format!("ffprobe gagal jalan: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "ffprobe gagal: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let v = parse(&text).map_err(|e| e.to_string())?;
    v.get("format")
        .and_then(|f| f.get("duration"))
        .and_then(|d| d.as_str())
        .and_then(|s| s.parse::<f64>().ok())
        .ok_or_else(|| "durasi tidak ditemukan di output ffprobe".to_string())
}

fn cut_args(input: &str, start: f64, end: f64, fmt_idx: usize, output: &str) -> Vec<String> {
    let mut v: Vec<String> = vec![
        "-y".into(),
        "-ss".into(),
        format!("{start:.3}"),
        "-to".into(),
        format!("{end:.3}"),
        "-i".into(),
        input.to_string(),
        "-vn".into(),
    ];
    v.extend(FORMATS[fmt_idx.min(FORMATS.len() - 1)].2.iter().map(|s| s.to_string()));
    v.push(output.to_string());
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

struct CutterApp {
    path: String,
    output: String,
    start: String,
    end: String,
    fmt_idx: usize,
    duration: Option<f64>,
    status: String,
}

impl CutterApp {
    fn probe(&mut self) {
        match probe_duration(self.path.trim()) {
            Ok(d) => {
                self.duration = Some(d);
                self.status = format!("Durasi file: {d:.1} detik.");
            }
            Err(e) => self.status = format!("Gagal probe: {e}"),
        }
    }
    fn cut(&mut self) {
        let start: f64 = self.start.trim().parse().unwrap_or(0.0);
        let end: f64 = self.end.trim().parse().unwrap_or(0.0);
        if end <= start {
            self.status = "Waktu selesai harus lebih besar dari mulai.".into();
            return;
        }
        let argv = cut_args(self.path.trim(), start, end, self.fmt_idx, self.output.trim());
        match run_ffmpeg(&argv) {
            Ok(_) => {
                let size = std::fs::metadata(self.output.trim()).map(|m| m.len()).unwrap_or(0);
                self.status = format!("Potongan tersimpan: {} ({} byte)", self.output.trim(), size);
            }
            Err(e) => self.status = format!("Pemotongan gagal: {e}"),
        }
    }
}

impl eframe::App for CutterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("✂️ Audio Cutter");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(440.0).hint_text("lagu.mp3"));
                if ui.button("🔍 Cek durasi").clicked() {
                    self.probe();
                }
            });
            if let Some(d) = self.duration {
                ui.label(format!("Durasi: {d:.1} detik"));
            }
            ui.horizontal(|ui| {
                ui.label("Mulai (dtk):");
                ui.add(egui::TextEdit::singleline(&mut self.start).desired_width(80.0));
                ui.label("Selesai (dtk):");
                ui.add(egui::TextEdit::singleline(&mut self.end).desired_width(80.0));
                ui.label("Format:");
                egui::ComboBox::from_label("").selected_text(FORMATS[self.fmt_idx].0).show_ui(ui, |ui| {
                    for (i, (name, _, _)) in FORMATS.iter().enumerate() {
                        ui.selectable_value(&mut self.fmt_idx, i, *name);
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.output).desired_width(260.0).hint_text("potongan.mp3"));
                if ui.button("✂️ Potong audio").clicked() {
                    self.cut();
                }
            });
            ui.label(&self.status);
            ui.label("Memakai ffmpeg/ffprobe di PATH. -ss sebelum -i membuat pemotongan cepat dan cukup akurat.");
        });
    }
}

fn smoke() {
    let tmp = std::env::temp_dir();
    let src = tmp.join("batch10-cutter-src.mp3");
    let out = tmp.join("batch10-cutter-out.mp3");
    let src_s = src.display().to_string();
    let gen = run_ffmpeg(&[
        "-y".into(), "-f".into(), "lavfi".into(), "-i".into(),
        "sine=frequency=440:duration=3".into(),
        "-c:a".into(), "libmp3lame".into(), "-b:a".into(), "128k".into(), src_s.clone(),
    ]);
    if let Err(e) = gen {
        println!("smoke: gagal generate mp3 uji: {e}");
        return;
    }
    match probe_duration(&src_s) {
        Ok(d) => println!("smoke: sumber {d:.2} detik"),
        Err(e) => println!("smoke: probe gagal: {e}"),
    }
    let argv = cut_args(&src_s, 0.5, 1.5, 0, &out.display().to_string());
    match run_ffmpeg(&argv) {
        Ok(_) => {
            let size = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
            let dur = probe_duration(&out.display().to_string()).unwrap_or(-1.0);
            println!("smoke: potongan 0.5-1.5s -> {size} byte, durasi hasil {dur:.2} detik");
        }
        Err(e) => println!("smoke: potong gagal: {e}"),
    }
    let _ = std::fs::remove_file(&src);
    let _ = std::fs::remove_file(&out);
}

fn main() {
    let a = args();
    let path = flag_value(&a, "--file")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "lagu.mp3".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("audio-cutter-gui [lagu.mp3] — potong segmen audio via ffmpeg. --smoke tes generate+cut.");
        return;
    }
    if has_flag(&a, "--smoke") {
        smoke();
        return;
    }
    let app = CutterApp {
        path,
        output: "potongan.mp3".into(),
        start: "0".into(),
        end: "10".into(),
        fmt_idx: 0,
        duration: None,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([880.0, 480.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Audio Cutter", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_shape() {
        let v = cut_args("in.mp3", 1.0, 4.5, 1, "out.wav");
        assert!(v.iter().any(|x| x == "pcm_s16le"));
        assert_eq!(v.last().unwrap(), "out.wav");
    }
}
