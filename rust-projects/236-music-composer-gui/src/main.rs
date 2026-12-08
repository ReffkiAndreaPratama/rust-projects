//! Music Composer GUI — piano-roll sederhana: klik sel untuk menaruh nada
//! pada tangga C mayor (8 nada), putar loop melodinya (rodio), ekspor WAV.
//! Contoh: music-composer-gui [--smoke] [--out melodi.wav]

use rodio::Source;
use std::io::Cursor;
use tools_shared::{args, flag_value, has_flag};

const STEPS: usize = 16;
const ROWS: usize = 8;
const SR: u32 = 44100;
// tangga dari atas (nada tinggi) ke bawah: semitone di atas C4 (60)
const ROW_SEMITONES: [i32; ROWS] = [12, 10, 8, 7, 5, 4, 2, 0];
const ROW_NAMES: [&str; ROWS] = ["C5", "A4", "G4", "F4", "E4", "D4", "B3", "C4"];

fn midi_of(row: usize) -> u8 {
    (60 + ROW_SEMITONES[row.min(ROWS - 1)]) as u8
}

fn freq_of(midi: u8) -> f64 {
    440.0 * 2.0f64.powf((midi as f64 - 69.0) / 12.0)
}

fn mix_loop_wav(grid: &[[bool; ROWS]; STEPS], bpm: f64) -> Vec<u8> {
    let bpm = bpm.clamp(40.0, 240.0);
    let step_dur = 60.0 / bpm / 2.0; // langkah kedelapan (senada per 1/8)
    let total = (STEPS as f64 * step_dur * SR as f64) as usize;
    let mut samples = vec![0.0f32; total];
    let note_len = (SR as f64 * step_dur * 1.8) as usize;
    for step in 0..STEPS {
        for row in 0..ROWS {
            if !grid[step][row] {
                continue;
            }
            let freq = freq_of(midi_of(row));
            let start = (step as f64 * step_dur * SR as f64) as usize;
            for i in 0..note_len {
                let idx = start + i;
                if idx >= total {
                    break;
                }
                let t = i as f64 / SR as f64;
                let frac = i as f64 / note_len.max(1) as f64;
                let env = (1.0 - frac).powf(1.3);
                let v = ((2.0 * std::f64::consts::PI * freq * t).sin()
                    + 0.3 * (2.0 * std::f64::consts::PI * freq * 2.0 * t).sin())
                    * env
                    * 0.36;
                samples[idx] += v as f32;
            }
        }
    }
    let mut bytes: Vec<u8> = Vec::new();
    let data_len = (samples.len() * 2) as u32;
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&SR.to_le_bytes());
    bytes.extend_from_slice(&(SR * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for s in &samples {
        bytes.extend_from_slice(&(s.clamp(-1.0, 1.0) * 24000.0).to_le_bytes());
    }
    bytes
}

struct ComposerApp {
    grid: [[bool; ROWS]; STEPS],
    bpm: f64,
    volume: f64,
    stream: Option<(rodio::OutputStream, rodio::OutputStreamHandle)>,
    sink: Option<rodio::Sink>,
    playing: bool,
    output: String,
    status: String,
}

impl ComposerApp {
    fn play_loop(&mut self) {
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
        if let Some(sink) = &self.sink {
            sink.stop();
            sink.set_volume((self.volume as f32).clamp(0.0, 1.0));
            let bytes = mix_loop_wav(&self.grid, self.bpm);
            match rodio::Decoder::new(Cursor::new(bytes)) {
                Ok(dec) => {
                    sink.append(dec.repeat_infinite());
                    self.playing = true;
                    self.status = format!("Memutar loop @{:.0} BPM (klik sel untuk mengubah, lalu Putar lagi).", self.bpm);
                }
                Err(e) => self.status = format!("Gagal memutar: {e}"),
            }
        }
    }
    fn stop(&mut self) {
        if let Some(sink) = &self.sink {
            sink.stop();
        }
        self.playing = false;
        self.status = "Berhenti.".into();
    }
    fn load_preset(&mut self) {
        self.grid = [[false; ROWS]; STEPS];
        // melodi ceria: C E G E | A G E D | C E G E | D C... (baris: 0=C5 7=C4)
        let melody: [(usize, usize); 14] = [
            (0, 7), (2, 4), (4, 3), (6, 4),
            (8, 1), (10, 3), (12, 4), (13, 5),
            (0, 7), (2, 4), (4, 3), (6, 4),
            (14, 5), (15, 7),
        ];
        for (step, row) in melody {
            if step < STEPS && row < ROWS {
                self.grid[step][row] = true;
            }
        }
        // tulis ulang pola penuh 16 langkah agar masuk akal
        self.grid = [[false; ROWS]; STEPS];
        let seq: [usize; 16] = [7, 4, 3, 4, 1, 3, 4, 5, 7, 4, 3, 4, 5, 4, 5, 7];
        for step in 0..STEPS {
            self.grid[step][seq[step]] = true;
        }
        self.status = "Preset melodi dimuat.".into();
    }
}

impl eframe::App for ComposerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🎼 Music Composer");
                if ui.button(if self.playing { "⏹ Berhenti" } else { "▶ Putar loop" }).clicked() {
                    if self.playing {
                        self.stop();
                    } else {
                        self.play_loop();
                    }
                }
                if ui.button("🎲 Preset melodi").clicked() {
                    self.load_preset();
                }
                if ui.button("🧹 Bersihkan").clicked() {
                    self.grid = [[false; ROWS]; STEPS];
                }
            });
            ui.horizontal(|ui| {
                ui.add(egui::Slider::new(&mut self.bpm, 50.0..=200.0).text("BPM"));
                ui.add(egui::Slider::new(&mut self.volume, 0.0..=1.0).text("Volume"));
                ui.add(egui::TextEdit::singleline(&mut self.output).desired_width(180.0).hint_text("melodi.wav"));
                if ui.button("💾 Ekspor WAV").clicked() {
                    let bytes = mix_loop_wav(&self.grid, self.bpm);
                    match std::fs::write(self.output.trim(), &bytes) {
                        Ok(()) => self.status = format!("Loop WAV tersimpan: {} ({} byte)", self.output.trim(), bytes.len()),
                        Err(e) => self.status = format!("Gagal menyimpan: {e}"),
                    }
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical(|ui| {
                for row in 0..ROWS {
                    ui.horizontal(|ui| {
                        ui.label(format!("{:<4}", ROW_NAMES[row]));
                        for step in 0..STEPS {
                            let on = self.grid[step][row];
                            let mut btn = egui::Button::new("").min_size(egui::vec2(34.0, 34.0));
                            if on {
                                btn = btn.fill(egui::Color32::from_rgb(80, 200, 120));
                            } else if step % 4 == 0 {
                                btn = btn.fill(egui::Color32::from_rgb(55, 58, 68));
                            } else {
                                btn = btn.fill(egui::Color32::from_rgb(38, 40, 48));
                            }
                            if ui.add(btn).clicked() {
                                self.grid[step][row] = !self.grid[step][row];
                            }
                        }
                    });
                }
                ui.separator();
                ui.label("Klik sel untuk menaruh/menghapus nada. Setiap kolom = 1/8 nada dalam tangga C mayor. Putar untuk mendengar loop-nya.");
            });
        });
    }
}

fn main() {
    let a = args();
    let out = flag_value(&a, "--out").unwrap_or_else(|| "melodi.wav".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("music-composer-gui [--out melodi.wav] — piano-roll 16 langkah + loop rodio + ekspor WAV. --smoke tes mix.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let mut grid = [[false; ROWS]; STEPS];
        grid[0][7] = true;
        grid[2][4] = true;
        grid[4][3] = true;
        let bytes = mix_loop_wav(&grid, 120.0);
        let secs = STEPS as f64 * (60.0 / 120.0 / 2.0);
        println!(
            "smoke: loop {:.1} detik -> WAV {} byte, nada C4={:.1}Hz C5={:.1}Hz",
            secs,
            bytes.len(),
            freq_of(60),
            freq_of(72)
        );
        return;
    }
    let mut app = ComposerApp {
        grid: [[false; ROWS]; STEPS],
        bpm: 112.0,
        volume: 0.8,
        stream: None,
        sink: None,
        playing: false,
        output: out,
        status: String::new(),
    };
    app.load_preset();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([920.0, 560.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Music Composer", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mix_length_and_freq() {
        let mut grid = [[false; ROWS]; STEPS];
        grid[0][7] = true;
        let bytes = mix_loop_wav(&grid, 120.0);
        assert!(bytes.len() > 1000);
        assert!((freq_of(69) - 440.0).abs() < 0.01);
        assert!((freq_of(60) - 261.63).abs() < 0.1);
    }
}
