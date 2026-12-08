//! Audio Visualizer GUI — waveform + spektrum frekuensi file WAV (PCM16)
//! dan putar audio (rodio: wav/mp3). Spektrum dihitung DFT sederhana.
//! Contoh: audio-visualizer-gui [lagu.wav] [--smoke]

use std::io::Cursor;
use std::path::Path;
use tools_shared::{args, flag_value};

#[derive(Clone)]
struct AudioInfo {
    sample_rate: u32,
    channels: u16,
    duration_sec: f64,
    peaks: Vec<(f32, f32)>, // bucket min/max -1..1
    bars: Vec<f32>,         // 32 bar spektrum 0..1
    samples: usize,
}

fn read_wav_mono(path: &str) -> Result<(Vec<f32>, u32, u16), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("gagal membaca {path}: {e}"))?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("bukan file WAV yang valid".into());
    }
    let mut channels: u16 = 1;
    let mut sample_rate: u32 = 44100;
    let mut bits: u16 = 16;
    let mut data: Option<&[u8]> = None;
    let mut pos = 12usize;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().unwrap()) as usize;
        let body_start = pos + 8;
        let body_end = (body_start + size).min(bytes.len());
        match id {
            b"fmt " => {
                if body_end >= body_start + 16 {
                    let b = &bytes[body_start..body_end];
                    let format = u16::from_le_bytes(b[0..2].try_into().unwrap());
                    if format != 1 {
                        return Err(format!("format WAV {format} tidak didukung (hanya PCM)"));
                    }
                    channels = u16::from_le_bytes(b[2..4].try_into().unwrap()).max(1);
                    sample_rate = u32::from_le_bytes(b[4..8].try_into().unwrap());
                    bits = u16::from_le_bytes(b[14..16].try_into().unwrap());
                }
            }
            b"data" => data = Some(&bytes[body_start..body_end]),
            _ => {}
        }
        pos = body_start + size + (size % 2);
    }
    let data = data.ok_or("chunk data WAV tidak ditemukan")?;
    if bits != 16 {
        return Err(format!("hanya WAV PCM 16-bit yang didukung (ditemukan {bits}-bit)"));
    }
    let ch = channels as usize;
    let mut mono: Vec<f32> = Vec::with_capacity(data.len() / 2 / ch.max(1));
    let mut i = 0usize;
    while i + 2 <= data.len() {
        let mut sum = 0.0f32;
        for _ in 0..ch {
            if i + 2 > data.len() {
                break;
            }
            let v = i16::from_le_bytes(data[i..i + 2].try_into().unwrap());
            sum += v as f32 / 32768.0;
            i += 2;
        }
        mono.push(sum / ch as f32);
    }
    Ok((mono, sample_rate, channels))
}

fn compute_peaks(samples: &[f32], buckets: usize) -> Vec<(f32, f32)> {
    if samples.is_empty() {
        return Vec::new();
    }
    let per = (samples.len() / buckets.max(1)).max(1);
    let mut out = Vec::new();
    for b in 0..buckets {
        let start = b * per;
        if start >= samples.len() {
            break;
        }
        let end = (start + per).min(samples.len());
        let mut mn = 1.0f32;
        let mut mx = -1.0f32;
        for &s in &samples[start..end] {
            mn = mn.min(s);
            mx = mx.max(s);
        }
        out.push((mn, mx));
    }
    out
}

fn compute_spectrum(samples: &[f32], bars: usize) -> Vec<f32> {
    if samples.is_empty() {
        return vec![0.0; bars];
    }
    // ambil segmen tengah sampai 2048 sample, jendela Hann, DFT naif
    let n = samples.len().min(2048);
    let start = (samples.len() - n) / 2;
    let seg = &samples[start..start + n];
    let mut mags: Vec<f64> = Vec::with_capacity(n / 2);
    for k in 0..(n / 2) {
        let mut re = 0.0f64;
        let mut im = 0.0f64;
        for (i, &s) in seg.iter().enumerate() {
            let hann = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / n.max(1) as f64).cos();
            let x = s as f64 * hann;
            let ang = -2.0 * std::f64::consts::PI * k as f64 * i as f64 / n as f64;
            re += x * ang.cos();
            im += x * ang.sin();
        }
        mags.push((re * re + im * im).sqrt());
    }
    let max_mag = mags.iter().cloned().fold(0.0f64, f64::max).max(1e-9);
    // kelompokkan log-ish ke `bars`
    let mut out = vec![0.0f32; bars];
    for (bin, &m) in mags.iter().enumerate() {
        if bin == 0 {
            continue;
        }
        let frac = (bin as f64).ln() / (mags.len() as f64).ln().max(1.0);
        let idx = ((frac * bars as f64) as usize).min(bars - 1);
        let v = (m / max_mag) as f32;
        if v > out[idx] {
            out[idx] = v;
        }
    }
    out
}

fn analyze(path: &str) -> Result<AudioInfo, String> {
    let (samples, sample_rate, channels) = read_wav_mono(path)?;
    if samples.is_empty() {
        return Err("WAV kosong".into());
    }
    Ok(AudioInfo {
        duration_sec: samples.len() as f64 / sample_rate.max(1) as f64,
        peaks: compute_peaks(&samples, 512),
        bars: compute_spectrum(&samples, 32),
        sample_rate,
        channels,
        samples: samples.len(),
    })
}

struct VizApp {
    path: String,
    info: Option<AudioInfo>,
    stream: Option<(rodio::OutputStream, rodio::OutputStreamHandle)>,
    sink: Option<rodio::Sink>,
    status: String,
}

impl VizApp {
    fn load(&mut self) {
        match analyze(self.path.trim()) {
            Ok(info) => {
                self.status = format!(
                    "{} Hz · {} ch · {:.1} dtk · {} sample",
                    info.sample_rate, info.channels, info.duration_sec, info.samples
                );
                self.info = Some(info);
            }
            Err(e) => self.status = format!("Gagal analisis: {e}"),
        }
    }
    fn play(&mut self) {
        if self.stream.is_none() {
            self.stream = rodio::OutputStream::try_default().ok();
        }
        let Some((_, handle)) = &self.stream else {
            self.status = "Tidak ada perangkat audio.".into();
            return;
        };
        if self.sink.is_none() {
            match rodio::Sink::try_new(handle) {
                Ok(s) => self.sink = Some(s),
                Err(e) => {
                    self.status = format!("Audio tidak tersedia: {e}");
                    return;
                }
            }
        }
        let bytes = match std::fs::read(self.path.trim()) {
            Ok(b) => b,
            Err(e) => {
                self.status = format!("Gagal membaca file audio: {e}");
                return;
            }
        };
        match rodio::Decoder::new(Cursor::new(bytes)) {
            Ok(dec) => {
                if let Some(sink) = &self.sink {
                    sink.append(dec);
                    self.status = "Memutar…".into();
                }
            }
            Err(e) => self.status = format!("Format audio tidak bisa diputar rodio: {e}"),
        }
    }
    fn stop(&mut self) {
        if let Some(sink) = &self.sink {
            sink.stop();
        }
        self.sink = None;
        self.status = "Berhenti.".into();
    }
}

impl eframe::App for VizApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(430.0).hint_text("lagu.wav"));
                if ui.button("Analisis").clicked() {
                    self.load();
                }
                if ui.button("▶ Putar").clicked() {
                    self.play();
                }
                if ui.button("⏹ Stop").clicked() {
                    self.stop();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            match &self.info {
                None => {
                    ui.label("Buka file WAV (PCM16) untuk melihat waveform + spektrumnya. Putar mendukung wav/mp3 via rodio.");
                }
                Some(info) => {
                    ui.label(format!(
                        "Waveform — {} Hz, {:.1} detik",
                        info.sample_rate, info.duration_sec
                    ));
                    let avail = ui.available_size();
                    let wave_h = (avail.y * 0.55).max(160.0);
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(avail.x, wave_h), egui::Sense::hover());
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(22, 24, 30));
                    let mid = rect.center().y;
                    painter.line_segment(
                        [egui::pos2(rect.left() + 8.0, mid), egui::pos2(rect.right() - 8.0, mid)],
                        egui::Stroke::new(1.0, egui::Color32::from_rgb(80, 90, 110)),
                    );
                    let n = info.peaks.len().max(1);
                    let bw = rect.width() / n as f32;
                    for (i, (mn, mx)) in info.peaks.iter().enumerate() {
                        let x = rect.left() + i as f32 * bw;
                        let half_h = rect.height() * 0.46;
                        let y1 = mid - mx * half_h;
                        let y2 = mid - mn * half_h;
                        let frac = i as f32 / n as f32;
                        let col = egui::Color32::from_rgb(
                            (70.0 + 120.0 * frac) as u8,
                            190,
                            (220.0 - 90.0 * frac) as u8,
                        );
                        painter.line_segment(
                            [egui::pos2(x, y1.min(y2)), egui::pos2(x, y1.max(y2))],
                            egui::Stroke::new(1.5, col),
                        );
                    }
                    ui.label("Spektrum frekuensi (32 bar, segmen tengah lagu):");
                    let spec_h = (ui.available_height() * 0.8).max(90.0);
                    let (srect, _) = ui.allocate_exact_size(egui::vec2(avail.x, spec_h), egui::Sense::hover());
                    let painter2 = ui.painter_at(srect);
                    painter2.rect_filled(srect, 8.0, egui::Color32::from_rgb(22, 24, 30));
                    let nb = info.bars.len().max(1);
                    let bw2 = srect.width() / nb as f32;
                    for (i, &v) in info.bars.iter().enumerate() {
                        let h = v * (srect.height() - 16.0);
                        let x = srect.left() + i as f32 * bw2;
                        let r = egui::Rect::from_min_max(
                            egui::pos2(x + 2.0, srect.bottom() - 8.0 - h),
                            egui::pos2(x + bw2 - 2.0, srect.bottom() - 8.0),
                        );
                        let col = egui::Color32::from_rgb((90.0 + 140.0 * v) as u8, 200, 110);
                        painter2.rect_filled(r, 3.0, col);
                    }
                }
            }
        });
    }
}

fn write_test_wav(path: &Path) {
    let sr = 44100u32;
    let secs = 0.5f64;
    let n = (sr as f64 * secs) as usize;
    let mut bytes: Vec<u8> = Vec::new();
    let data_len = (n * 2) as u32;
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&sr.to_le_bytes());
    bytes.extend_from_slice(&(sr * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for i in 0..n {
        let t = i as f64 / sr as f64;
        let v = (2.0 * std::f64::consts::PI * 440.0 * t).sin() * 0.6
            + (2.0 * std::f64::consts::PI * 880.0 * t).sin() * 0.2;
        bytes.extend_from_slice(&((v.clamp(-1.0, 1.0) * 24000.0) as i16).to_le_bytes());
    }
    let _ = std::fs::write(path, bytes);
}

fn main() {
    let a = args();
    let path = flag_value(&a, "--file")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "lagu.wav".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("audio-visualizer-gui [lagu.wav] — waveform + spektrum WAV & putar audio. --smoke untuk tes analisis.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        if Path::new(&path).exists() {
            match analyze(&path) {
                Ok(info) => println!(
                    "smoke: {} Hz {}ch {:.1}dtk {} sample, {} peak bucket, bar maks {:.2}",
                    info.sample_rate,
                    info.channels,
                    info.duration_sec,
                    info.samples,
                    info.peaks.len(),
                    info.bars.iter().cloned().fold(0.0f32, f32::max)
                ),
                Err(e) => println!("smoke: gagal analisis {path}: {e}"),
            }
        } else {
            let tmp = std::env::temp_dir().join("batch8-viz-smoke.wav");
            write_test_wav(&tmp);
            match analyze(&tmp.display().to_string()) {
                Ok(info) => println!(
                    "smoke: WAV uji {} Hz {:.1}dtk {} sample, {} bucket, spektrum {} bar",
                    info.sample_rate,
                    info.duration_sec,
                    info.samples,
                    info.peaks.len(),
                    info.bars.len()
                ),
                Err(e) => println!("smoke: gagal analisis WAV uji: {e}"),
            }
            let _ = std::fs::remove_file(&tmp);
        }
        return;
    }
    let mut app = VizApp {
        path: path.clone(),
        info: None,
        stream: None,
        sink: None,
        status: String::new(),
    };
    if Path::new(&path).exists() {
        app.load();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1020.0, 700.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Audio Visualizer", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peaks_and_spectrum_on_tone() {
        let tmp = std::env::temp_dir().join("batch8-viz-test.wav");
        write_test_wav(&tmp);
        let info = analyze(&tmp.display().to_string()).expect("wav uji terbaca");
        assert!(info.sample_rate == 44100 && info.samples > 1000);
        assert!(!info.peaks.is_empty());
        assert!(info.bars.iter().cloned().fold(0.0f32, f32::max) > 0.2);
        let _ = std::fs::remove_file(&tmp);
    }
}
