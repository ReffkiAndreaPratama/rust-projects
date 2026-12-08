//! Drum Machine GUI — step sequencer 16 langkah x 4 instrumen (rodio).
//! Kick = sine drop, Snare/Hat/Clap = noise tersaring sederhana.
//! Contoh: drum-machine [--smoke]

use std::io::Cursor;
use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, Rng};

const INSTRUMENTS: [&str; 4] = ["Kick", "Snare", "HiHat", "Clap"];
const STEPS: usize = 16;
const SR: u32 = 44_100;

fn wav_bytes(samples: &[i16]) -> Vec<u8> {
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

fn make_sound(inst: usize, rng: &mut Rng) -> Vec<u8> {
    let dur = match inst {
        0 => 0.18,     // kick
        1 => 0.16,     // snare
        2 => 0.06,     // hihat
        _ => 0.20,     // clap
    };
    let n = (SR as f64 * dur) as usize;
    let mut samples: Vec<i16> = Vec::with_capacity(n);
    let mut phase = 0.0f64;
    for i in 0..n {
        let t = i as f64 / SR as f64;
        let frac = i as f64 / n.max(1) as f64;
        let env = (1.0 - frac).powf(1.5);
        let v = match inst {
            0 => {
                let f = 150.0 - 100.0 * frac;
                phase += 2.0 * std::f64::consts::PI * f / SR as f64;
                phase.sin() * env
            }
            1 => {
                let noise = (rng.next_u64() % 2000) as f64 / 1000.0 - 1.0;
                let tone = (2.0 * std::f64::consts::PI * 190.0 * t).sin();
                (noise * 0.7 + tone * 0.5) * env
            }
            2 => {
                let noise = (rng.next_u64() % 2000) as f64 / 1000.0 - 1.0;
                noise * env * 0.6
            }
            _ => {
                let bursts = if i % 4000 < 1500 { 1.0 } else { 0.3 };
                let noise = (rng.next_u64() % 2000) as f64 / 1000.0 - 1.0;
                noise * env * bursts * 0.8
            }
        };
        samples.push((v.clamp(-1.0, 1.0) * 24000.0) as i16);
    }
    wav_bytes(&samples)
}

struct DrumApp {
    pattern: [[bool; STEPS]; 4],
    bpm: f64,
    playing: bool,
    current_step: usize,
    last_step: Instant,
    sounds: Vec<Vec<u8>>,
    sink: Option<rodio::Sink>,
    stream: Option<(rodio::OutputStream, rodio::OutputStreamHandle)>,
    status: String,
}

impl DrumApp {
    fn new() -> Self {
        let stream = match rodio::OutputStream::try_default() {
            Ok(pair) => Some(pair),
            Err(e) => {
                eprintln!("peringatan: tidak ada perangkat audio ({e})");
                None
            }
        };
        let mut rng = Rng::from_system();
        let sounds: Vec<Vec<u8>> = (0..4).map(|i| make_sound(i, &mut rng)).collect();
        let mut app = DrumApp {
            pattern: [[false; STEPS]; 4],
            bpm: 120.0,
            playing: false,
            current_step: 0,
            last_step: Instant::now(),
            sounds,
            sink: None,
            stream,
            status: String::new(),
        };
        app.load_preset_rock();
        app
    }
    fn load_preset_rock(&mut self) {
        self.pattern = [[false; STEPS]; 4];
        for &s in &[0usize, 4, 8, 12] {
            self.pattern[0][s] = true; // kick
        }
        for &s in &[4usize, 12] {
            self.pattern[1][s] = true; // snare
        }
        for s in (0..STEPS).step_by(2) {
            self.pattern[2][s] = true; // hihat
        }
        self.pattern[3][14] = true; // clap
    }
    fn step_duration(&self) -> Duration {
        Duration::from_secs_f64(60.0 / self.bpm.max(1.0) / 4.0)
    }
    fn play_step(&mut self, step: usize) {
        if self.sink.is_none() {
            if let Some((_, handle)) = &self.stream {
                if let Ok(s) = rodio::Sink::try_new(handle) {
                    self.sink = Some(s);
                }
            }
        }
        let Some(sink) = &self.sink else { return };
        for inst in 0..4 {
            if self.pattern[inst][step] {
                if let Ok(dec) = rodio::Decoder::new(Cursor::new(self.sounds[inst].clone())) {
                    sink.append(dec);
                }
            }
        }
    }
}

impl eframe::App for DrumApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.playing && self.last_step.elapsed() >= self.step_duration() {
            self.last_step = Instant::now();
            self.play_step(self.current_step);
            self.current_step = (self.current_step + 1) % STEPS;
        }
        if self.playing {
            ctx.request_repaint_after(Duration::from_millis(20));
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Drum Machine");
                if ui.button(if self.playing { "⏸ Berhenti" } else { "▶ Putar" }).clicked() {
                    self.playing = !self.playing;
                    self.last_step = Instant::now();
                }
                ui.add(egui::Slider::new(&mut self.bpm, 40.0..=240.0).text("BPM"));
                if ui.button("Preset Rock").clicked() {
                    self.load_preset_rock();
                }
                if ui.button("Bersihkan").clicked() {
                    self.pattern = [[false; STEPS]; 4];
                }
            });
            ui.label(&self.status);
            ui.separator();
            egui::Grid::new("seq").striped(false).show(ui, |ui| {
                ui.label("");
                for s in 0..STEPS {
                    let lbl = if s % 4 == 0 { format!("{}", s / 4 + 1) } else { "·".to_string() };
                    ui.label(lbl);
                }
                ui.end_row();
                for inst in 0..4 {
                    ui.label(egui::RichText::new(INSTRUMENTS[inst]).strong());
                    for step in 0..STEPS {
                        let on = self.pattern[inst][step];
                        let is_now = self.playing && self.current_step == step;
                        let mut btn = egui::Button::new(if on { "●" } else { "○" }).min_size(egui::vec2(32.0, 32.0));
                        if on {
                            btn = btn.fill(egui::Color32::from_rgb(70, 150, 90));
                        }
                        if is_now {
                            btn = btn.fill(egui::Color32::from_rgb(200, 160, 60));
                        }
                        if ui.add(btn).clicked() {
                            self.pattern[inst][step] = !self.pattern[inst][step];
                        }
                    }
                    ui.end_row();
                }
            });
            ui.label("Klik sel untuk mengaktifkan instrumen di langkah itu. Setiap langkah = 1/16 nada.");
        });
    }
}

fn main() {
    let a = args();
    let bpm: f64 = flag_value(&a, "--bpm")
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(120.0)
        .clamp(30.0, 300.0);
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("drum-machine — step sequencer drum (rodio). --smoke untuk tes sintesis suara.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut rng = Rng::new(3);
        let lens: Vec<usize> = (0..4).map(|i| make_sound(i, &mut rng).len()).collect();
        println!("smoke: 4 suara tersintesis, ukuran WAV = {lens:?}");
        return;
    }
    let mut app = DrumApp::new();
    app.bpm = bpm;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 520.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Drum Machine",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
