//! Text to Speech GUI (Windows) — ucapkan teks / simpan WAV memakai
//! System.Speech.Synthesis (SAPI) via PowerShell. Pilih suara, laju, volume.
//! Contoh: text-to-speech-gui [--smoke]

use std::process::Command;
use tools_shared::{args, flag_value, has_flag};

fn ps_quote_single(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

fn list_voices() -> Result<Vec<String>, String> {
    if !cfg!(windows) {
        return Err("TTS memakai System.Speech Windows".into());
    }
    let script = "Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; $s.GetInstalledVoices() | ForEach-Object { $_.VoiceInfo.Name }";
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", script])
        .output()
        .map_err(|e| format!("gagal menjalankan PowerShell: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let voices: Vec<String> = text.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    if voices.is_empty() {
        return Err(format!(
            "tidak ada suara TTS terpasang: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(voices)
}

fn run_speech(text: &str, voice: &str, rate: i32, volume: i32, out_wav: Option<&str>) -> Result<String, String> {
    if !cfg!(windows) {
        return Err("TTS memakai System.Speech Windows".into());
    }
    let mut script = String::from("Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; ");
    script.push_str(&format!("$s.Rate = {}; $s.Volume = {}; ", rate.clamp(-10, 10), volume.clamp(0, 100)));
    if !voice.trim().is_empty() {
        script.push_str(&format!("$s.SelectVoice({}); ", ps_quote_single(voice.trim())));
    }
    if let Some(path) = out_wav {
        script.push_str(&format!("$s.SetOutputToWaveFile({}); ", ps_quote_single(path)));
    }
    script.push_str(&format!("$s.Speak({});", ps_quote_single(text)));
    if out_wav.is_some() {
        script.push_str(" $s.SetOutputToNull();");
    }
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
        .map_err(|e| format!("gagal menjalankan PowerShell: {e}"))?;
    if out.status.success() {
        Ok("OK".into())
    } else {
        Err(format!(
            "PowerShell TTS gagal (exit {:?}): {}",
            out.status.code(),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

struct TtsApp {
    text: String,
    voices: Vec<String>,
    voice_idx: usize,
    rate: i32,
    volume: i32,
    output: String,
    status: String,
}

impl TtsApp {
    fn load_voices(&mut self) {
        match list_voices() {
            Ok(v) => {
                self.status = format!("{} suara TTS terpasang.", v.len());
                self.voices = v;
                self.voice_idx = 0;
            }
            Err(e) => self.status = format!("Gagal membaca suara: {e}"),
        }
    }
    fn speak(&mut self) {
        let voice = self.voices.get(self.voice_idx).cloned().unwrap_or_default();
        self.status = match run_speech(&self.text, &voice, self.rate, self.volume, None) {
            Ok(_) => "Selesai diucapkan.".into(),
            Err(e) => format!("Gagal mengucapkan: {e}"),
        };
    }
    fn save_wav(&mut self) {
        let voice = self.voices.get(self.voice_idx).cloned().unwrap_or_default();
        match run_speech(&self.text, &voice, self.rate, self.volume, Some(self.output.trim())) {
            Ok(_) => {
                let size = std::fs::metadata(self.output.trim()).map(|m| m.len()).unwrap_or(0);
                self.status = format!("WAV tersimpan: {} ({} byte)", self.output.trim(), size);
            }
            Err(e) => self.status = format!("Gagal menyimpan WAV: {e}"),
        }
    }
}

impl eframe::App for TtsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🗣️ Text to Speech");
            ui.add(
                egui::TextEdit::multiline(&mut self.text)
                    .desired_width(ui.available_width())
                    .desired_rows(5)
                    .hint_text("Ketik teks yang akan diucapkan…"),
            );
            ui.horizontal(|ui| {
                ui.label("Suara:");
                egui::ComboBox::from_label("").selected_text(self.voices.get(self.voice_idx).cloned().unwrap_or_default()).show_ui(ui, |ui| {
                    for (i, v) in self.voices.iter().enumerate() {
                        ui.selectable_value(&mut self.voice_idx, i, v.clone());
                    }
                });
                if ui.button("↻ Muat suara").clicked() {
                    self.load_voices();
                }
            });
            ui.add(egui::Slider::new(&mut self.rate, -10..=10).text("Laju (-10 lambat .. 10 cepat)"));
            ui.add(egui::Slider::new(&mut self.volume, 0..=100).text("Volume"));
            ui.horizontal(|ui| {
                if ui.button("🔊 Ucapkan").clicked() {
                    self.speak();
                }
                ui.add(egui::TextEdit::singleline(&mut self.output).desired_width(220.0).hint_text("ucapan.wav"));
                if ui.button("💾 Simpan WAV").clicked() {
                    self.save_wav();
                }
            });
            ui.label(&self.status);
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("text-to-speech-gui — ucapkan teks / simpan WAV via Windows SAPI. --smoke: daftar suara + simpan WAV contoh.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match list_voices() {
            Ok(voices) => {
                println!("smoke: {} suara terpasang: {:?}", voices.len(), voices.iter().take(3).collect::<Vec<_>>());
                let tmp = std::env::temp_dir().join("batch11-tts-smoke.wav");
                let path_s = tmp.display().to_string();
                match run_speech("Halo dari batch sebelas", voices.first().map(|s| s.as_str()).unwrap_or(""), 0, 80, Some(&path_s)) {
                    Ok(_) => {
                        let size = std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
                        let header = std::fs::read(&tmp).map(|b| String::from_utf8_lossy(&b[..4.min(b.len())]).into_owned()).unwrap_or_default();
                        println!("smoke: WAV contoh {header:?} {size} byte");
                        let _ = std::fs::remove_file(&tmp);
                    }
                    Err(e) => println!("smoke: simpan WAV gagal: {e}"),
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let initial_text = flag_value(&a, "--text").unwrap_or_default();
    let mut app = TtsApp {
        text: initial_text,
        voices: Vec::new(),
        voice_idx: 0,
        rate: 0,
        volume: 90,
        output: "ucapan.wav".into(),
        status: String::new(),
    };
    app.load_voices();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([900.0, 560.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Text to Speech", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoting() {
        assert_eq!(ps_quote_single("it's"), "'it''s'");
    }
}
