//! Subtitle Converter GUI — konversi SRT <-> WebVTT dengan geseran waktu (ms).
//! Contoh: subtitle-converter-gui [film.srt] [--smoke]

use std::path::Path;
use tools_shared::{args, flag_value, has_flag};

#[derive(Clone)]
struct Cue {
    start_ms: i64,
    end_ms: i64,
    text: String,
}

fn parse_time(s: &str) -> Option<i64> {
    let s = s.trim();
    let normalized = s.replace(',', ".");
    let parts: Vec<&str> = normalized.split(':').collect();
    if parts.len() != 3 {
        return None;
    }
    let h: i64 = parts[0].parse().ok()?;
    let m: i64 = parts[1].parse().ok()?;
    let sec_str = parts[2];
    let (sec_s, ms_s) = sec_str.split_once('.')?;
    let sec: i64 = sec_s.parse().ok()?;
    let mut ms_str = ms_s.to_string();
    while ms_str.len() < 3 {
        ms_str.push('0');
    }
    let ms: i64 = ms_str[..3].parse().ok()?;
    Some(((h * 60 + m) * 60 + sec) * 1000 + ms)
}

fn fmt_time(ms: i64, comma: bool) -> String {
    let ms = ms.max(0);
    let h = ms / 3_600_000;
    let m = (ms % 3_600_000) / 60_000;
    let s = (ms % 60_000) / 1000;
    let rem = ms % 1000;
    let sep = if comma { ',' } else { '.' };
    format!("{h:02}:{m:02}:{s:02}{sep}{rem:03}")
}

fn parse_cues(text: &str) -> Vec<Cue> {
    let mut cues: Vec<Cue> = Vec::new();
    let mut current: Option<Cue> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line == "WEBVTT" {
            continue;
        }
        if line.contains("-->") {
            if let Some(done) = current.take() {
                let done = Cue { text: done.text.trim().to_string(), ..done };
                if !done.text.is_empty() {
                    cues.push(done);
                }
            }
            let mut it = line.split("-->");
            let start_s = it.next().unwrap_or("").trim();
            let end_s = it.next().unwrap_or("").trim().split_whitespace().next().unwrap_or("");
            current = Some(Cue {
                start_ms: parse_time(start_s).unwrap_or(0),
                end_ms: parse_time(end_s).unwrap_or(0),
                text: String::new(),
            });
            continue;
        }
        if line.is_empty() {
            continue;
        }
        // baris indeks SRT murni angka: lewati
        if current.is_none() && line.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if let Some(c) = current.as_mut() {
            if !c.text.is_empty() {
                c.text.push('\n');
            }
            c.text.push_str(line);
        }
    }
    if let Some(done) = current.take() {
        let done = Cue { text: done.text.trim().to_string(), ..done };
        if !done.text.is_empty() {
            cues.push(done);
        }
    }
    cues
}

fn render_srt(cues: &[Cue], shift_ms: i64) -> String {
    let mut out = String::new();
    for (i, c) in cues.iter().enumerate() {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            i + 1,
            fmt_time(c.start_ms + shift_ms, true),
            fmt_time(c.end_ms + shift_ms, true),
            c.text
        ));
    }
    out
}

fn render_vtt(cues: &[Cue], shift_ms: i64) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for c in cues {
        out.push_str(&format!(
            "{} --> {}\n{}\n\n",
            fmt_time(c.start_ms + shift_ms, false),
            fmt_time(c.end_ms + shift_ms, false),
            c.text
        ));
    }
    out
}

struct SubtitleApp {
    path: String,
    input: String,
    output: String,
    target_vtt: bool,
    shift_text: String,
    save_path: String,
    status: String,
}

impl SubtitleApp {
    fn convert(&mut self) {
        let cues = parse_cues(&self.input);
        if cues.is_empty() {
            self.status = "Tidak ada cue subtitle terbaca dari input.".into();
            self.output.clear();
            return;
        }
        let shift: i64 = self.shift_text.trim().parse().unwrap_or(0);
        self.output = if self.target_vtt {
            render_vtt(&cues, shift)
        } else {
            render_srt(&cues, shift)
        };
        self.status = format!(
            "{} cue dikonversi ke {} (geser {shift} ms).",
            cues.len(),
            if self.target_vtt { "WebVTT" } else { "SRT" }
        );
    }
    fn save(&mut self) {
        match std::fs::write(self.save_path.trim(), &self.output) {
            Ok(()) => self.status = format!("Hasil disimpan ke {}", self.save_path.trim()),
            Err(e) => self.status = format!("Gagal menyimpan: {e}"),
        }
    }
}

impl eframe::App for SubtitleApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("💬 Subtitle Converter");
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(300.0).hint_text("film.srt"));
                if ui.button("Muat file subtitle").clicked() {
                    match std::fs::read_to_string(self.path.trim()) {
                        Ok(t) => {
                            self.input = t;
                            self.status = "File dimuat. Klik Konversi.".into();
                        }
                        Err(e) => self.status = format!("Gagal membaca file: {e}"),
                    }
                }
                if ui.button("Contoh").clicked() {
                    self.input = "1\n00:00:01,000 --> 00:00:03,500\nHalo dunia\n\n2\n00:00:04,000 --> 00:00:06,000\nBaris kedua".into();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Target:");
                if ui.selectable_label(!self.target_vtt, "SRT").clicked() {
                    self.target_vtt = false;
                }
                if ui.selectable_label(self.target_vtt, "WebVTT").clicked() {
                    self.target_vtt = true;
                }
                ui.label("Geser (ms):");
                ui.add(egui::TextEdit::singleline(&mut self.shift_text).desired_width(90.0).hint_text("0 / -500"));
                if ui.button("🔄 Konversi").clicked() {
                    self.convert();
                }
                ui.add(egui::TextEdit::singleline(&mut self.save_path).desired_width(200.0).hint_text("hasil.vtt"));
                if ui.button("💾 Simpan").clicked() {
                    self.save();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Input (SRT/VTT)").strong());
                    ui.add(egui::TextEdit::multiline(&mut self.input).desired_width(ui.available_width() / 2.0 - 8.0).desired_rows(24).font(egui::FontId::monospace(13.0)));
                });
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Output").strong());
                    ui.add(egui::TextEdit::multiline(&mut self.output).desired_width(ui.available_width() - 8.0).desired_rows(24).font(egui::FontId::monospace(13.0)));
                });
            });
        });
    }
}

fn main() {
    let a = args();
    let path = flag_value(&a, "--file")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "film.srt".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("subtitle-converter-gui [film.srt] — konversi SRT<->VTT + geser waktu. --smoke tes konversi.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let sample = "1\n00:00:01,000 --> 00:00:03,500\nHalo dunia\n\n2\n00:00:04,000 --> 00:00:06,250\nBaris kedua\nmasih baris";
        let cues = parse_cues(sample);
        let vtt = render_vtt(&cues, 500);
        println!("smoke: {} cue terbaca", cues.len());
        for line in vtt.lines().take(6) {
            println!("  {line}");
        }
        return;
    }
    let mut app = SubtitleApp {
        path: path.clone(),
        input: String::new(),
        output: String::new(),
        target_vtt: true,
        shift_text: "0".into(),
        save_path: "hasil.vtt".into(),
        status: String::new(),
    };
    if Path::new(&path).exists() {
        if let Ok(t) = std::fs::read_to_string(&path) {
            app.input = t;
            app.convert();
        }
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1140.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Subtitle Converter", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_shift() {
        let cues = parse_cues("1\n00:00:01,000 --> 00:00:02,000\nHalo");
        assert_eq!(cues.len(), 1);
        let vtt = render_vtt(&cues, 250);
        assert!(vtt.contains("00:00:01.250 --> 00:00:02.250"));
        let back = parse_cues(&vtt);
        assert_eq!(back[0].text, "Halo");
    }
}
