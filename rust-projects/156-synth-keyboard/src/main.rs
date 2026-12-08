//! Synth Keyboard GUI — piano dua oktaf dengan gelombang sine/square/sawtooth.
//! Contoh: synth-keyboard [--smoke]

use std::io::Cursor;
use std::time::Duration;
use tools_shared::{args, has_flag};

const SR: u32 = 44_100;

fn note_freq(midi: u8) -> f64 {
    440.0 * (2.0f64).powf((midi as f64 - 69.0) / 12.0)
}

fn tone_wav(freq: f64, wave: &str, secs: f64, volume: f64) -> Vec<u8> {
    let n = (SR as f64 * secs) as usize;
    let mut samples: Vec<i16> = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f64 / SR as f64;
        let frac = i as f64 / n.max(1) as f64;
        let envelope = (1.0 - frac * 0.6) * (1.0 - frac).min(1.0);
        let phase = (freq * t).fract();
        let v = match wave {
            "square" => {
                if phase < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            "sawtooth" => 2.0 * phase - 1.0,
            _ => (2.0 * std::f64::consts::PI * freq * t).sin(),
        };
        samples.push((v * envelope * volume * 24000.0) as i16);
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
    for s in samples {
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    bytes
}

const NOTE_NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

struct SynthApp {
    octave_base: u8, // MIDI note untuk C oktaf bawah (60=C4)
    wave: usize,
    volume: f64,
    stream: Option<(rodio::OutputStream, rodio::OutputStreamHandle)>,
    sink: Option<rodio::Sink>,
    status: String,
    last_note: String,
}

impl SynthApp {
    fn new() -> Self {
        let stream = rodio::OutputStream::try_default().ok();
        SynthApp {
            octave_base: 60,
            wave: 0,
            volume: 0.7,
            stream,
            sink: None,
            status: String::new(),
            last_note: String::new(),
        }
    }
    fn play_midi(&mut self, midi: u8) {
        let freq = note_freq(midi);
        let wave = ["sine", "square", "sawtooth"][self.wave];
        self.last_note = format!(
            "{}{} ({midi}) — {:.1} Hz",
            NOTE_NAMES[(midi % 12) as usize],
            midi / 12 - 1,
            freq
        );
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
        let bytes = tone_wav(freq, wave, 0.45, self.volume);
        if let Ok(dec) = rodio::Decoder::new(Cursor::new(bytes)) {
            if let Some(sink) = &self.sink {
                sink.append(dec);
            }
        }
        let _ = Duration::from_millis(1);
    }
}

impl eframe::App for SynthApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Synth Keyboard");
            ui.horizontal(|ui| {
                ui.label("Waveform:");
                for (i, w) in ["sine", "square", "sawtooth"].iter().enumerate() {
                    if ui.selectable_label(self.wave == i, *w).clicked() {
                        self.wave = i;
                    }
                }
                ui.label("Oktaf:");
                for base in [48u8, 60, 72] {
                    if ui.selectable_label(self.octave_base == base, format!("C{}", base / 12 - 1)).clicked() {
                        self.octave_base = base;
                    }
                }
            });
            ui.add(egui::Slider::new(&mut self.volume, 0.0..=1.0).text("Volume"));
            if !self.last_note.is_empty() {
                ui.label(format!("Terakhir dimainkan: {}", self.last_note));
            }
            ui.label(&self.status);
            ui.separator();

            // tuts hitam (antara tuts putih tertentu)
            let black_offsets: [(usize, u8); 10] = [
                (0, 1), (1, 3), (3, 6), (4, 8), (5, 10),
                (7, 1), (8, 3), (10, 6), (11, 8), (12, 10),
            ];
            ui.horizontal(|ui| {
                for _i in 0..15 {
                    ui.label(" ");
                }
                for &(_, off) in &black_offsets {
                    let _ = off;
                    ui.label("🎹");
                }
            });
            // tuts putih dua oktaf
            let whites: [u8; 15] = [0, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17, 19, 21, 23, 24];
            ui.horizontal(|ui| {
                for &off in &whites {
                    let midi = self.octave_base + off;
                    let label = format!("{}\n{}", NOTE_NAMES[(midi % 12) as usize], midi / 12 - 1);
                    let btn = egui::Button::new(label).min_size(egui::vec2(52.0, 150.0));
                    if ui.add(btn).clicked() {
                        self.play_midi(midi);
                    }
                }
            });
            ui.label("Klik tuts untuk membunyikan nada. Klik lagi untuk nada berikutnya (suara ditumpuk oleh sink).");
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("synth-keyboard — piano GUI 2 oktaf (rodio, sine/square/sawtooth). --smoke untuk tes frekuensi.");
        return;
    }
    if has_flag(&a, "--smoke") {
        println!(
            "smoke: A4={:.1}Hz C4={:.1}Hz C5={:.1}Hz, WAV sine 440 = {} byte",
            note_freq(69),
            note_freq(60),
            note_freq(72),
            tone_wav(440.0, "sine", 0.1, 0.5).len()
        );
        return;
    }
    let app = SynthApp::new();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([920.0, 480.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Synth Keyboard",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
