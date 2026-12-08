//! Metronome GUI — metronom audio dengan aksen beat pertama, tap tempo.
//! Memakai `rodio` (SineWave). Contoh: metronome-gui [--bpm 100] [--smoke]

use rodio::Source;
use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, has_flag};

struct MetroApp {
    bpm: f64,
    beats_per_bar: usize,
    playing: bool,
    beat: usize,
    last_beat: Instant,
    last_tap: Option<Instant>,
    taps: Vec<Instant>,
    stream: Option<(rodio::OutputStream, rodio::OutputStreamHandle)>,
    sink: Option<rodio::Sink>,
    status: String,
}

impl MetroApp {
    fn new(bpm: f64) -> Self {
        let stream = match rodio::OutputStream::try_default() {
            Ok(pair) => Some(pair),
            Err(e) => {
                eprintln!("peringatan: tidak ada perangkat audio ({e})");
                None
            }
        };
        MetroApp {
            bpm,
            beats_per_bar: 4,
            playing: false,
            beat: 0,
            last_beat: Instant::now(),
            last_tap: None,
            taps: Vec::new(),
            stream,
            sink: None,
            status: String::new(),
        }
    }
    fn interval(&self) -> Duration {
        Duration::from_secs_f64(60.0 / self.bpm.max(1.0))
    }
    fn ensure_sink(&mut self) -> bool {
        if self.sink.is_some() {
            return true;
        }
        let Some((_, handle)) = &self.stream else {
            self.status = "Tidak ada perangkat audio.".into();
            return false;
        };
        match rodio::Sink::try_new(handle) {
            Ok(s) => {
                self.sink = Some(s);
                true
            }
            Err(e) => {
                self.status = format!("Audio tidak tersedia: {e}");
                false
            }
        }
    }
    fn click(&mut self) {
        if !self.ensure_sink() {
            return;
        }
        let freq = if self.beat == 0 { 1500.0 } else { 900.0 };
        let src = rodio::source::SineWave::new(freq).take_duration(Duration::from_millis(60));
        if let (Some(sink), false) = (&self.sink, self.sink.as_ref().map(|s| s.is_paused()).unwrap_or(false)) {
            sink.append(src);
        } else if let Some(sink) = &self.sink {
            sink.append(src);
        }
    }
    fn tap_tempo(&mut self) {
        let now = Instant::now();
        if let Some(prev) = self.last_tap {
            if now.duration_since(prev) > Duration::from_secs(2) {
                self.taps.clear();
            }
        }
        self.last_tap = Some(now);
        self.taps.push(now);
        if self.taps.len() >= 2 {
            let span = self.taps.last().unwrap().duration_since(self.taps[0]);
            let intervals = (self.taps.len() - 1) as f64;
            if intervals > 0.0 && span.as_secs_f64() > 0.0 {
                self.bpm = (60.0 / (span.as_secs_f64() / intervals)).clamp(30.0, 300.0);
            }
        }
        if self.taps.len() > 8 {
            self.taps.remove(0);
        }
    }
}

impl eframe::App for MetroApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.playing && self.last_beat.elapsed() >= self.interval() {
            self.click();
            self.beat = (self.beat + 1) % self.beats_per_bar;
            self.last_beat = Instant::now();
        }
        if self.playing {
            let remaining = self.interval().saturating_sub(self.last_beat.elapsed());
            ctx.request_repaint_after(remaining.min(Duration::from_millis(50)));
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Metronome");
            ui.label(
                egui::RichText::new(format!("{:.0} BPM", self.bpm.round()))
                    .size(42.0)
                    .strong(),
            );
            ui.label(format!("Interval: {:.0} ms per ketukan", self.interval().as_millis()));
            ui.add(egui::Slider::new(&mut self.bpm, 30.0..=300.0).text("Tempo (BPM)"));

            ui.horizontal(|ui| {
                ui.label("Ketukan per bar:");
                for n in [2usize, 3, 4, 6] {
                    if ui.selectable_label(self.beats_per_bar == n, n.to_string()).clicked() {
                        self.beats_per_bar = n;
                        self.beat = 0;
                    }
                }
            });

            // indikator beat
            ui.horizontal(|ui| {
                for i in 0..self.beats_per_bar {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                    let color = if self.playing && self.beat == i {
                        if i == 0 {
                            egui::Color32::from_rgb(240, 120, 60)
                        } else {
                            egui::Color32::from_rgb(90, 200, 120)
                        }
                    } else {
                        egui::Color32::from_rgb(55, 58, 66)
                    };
                    ui.painter().circle_filled(rect.center(), 15.0, color);
                }
            });

            ui.horizontal(|ui| {
                let label = if self.playing { "⏸ Berhenti" } else { "▶ Mulai" };
                if ui.button(egui::RichText::new(label).size(18.0)).clicked() {
                    self.playing = !self.playing;
                    self.beat = 0;
                    self.last_beat = Instant::now();
                    if self.playing {
                        self.click();
                        self.beat = 1 % self.beats_per_bar.max(1);
                    }
                }
                if ui.button("👆 Tap tempo").clicked() {
                    self.tap_tempo();
                }
            });
            ui.label(&self.status);
            ui.label("Ketukan pertama (aksen) lebih tinggi nadanya. Tap tempo: klik berirama mengikuti tempo lagu.");
        });
    }
}

fn main() {
    let a = args();
    let bpm: f64 = flag_value(&a, "--bpm")
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(120.0)
        .clamp(30.0, 300.0);
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("metronome-gui — metronom audio GUI (rodio) dengan tap tempo.");
        println!("  --bpm <N>   tempo awal (default 120)");
        return;
    }
    if has_flag(&a, "--smoke") {
        println!("smoke: BPM {bpm} -> interval {:.0} ms", 60_000.0 / bpm);
        return;
    }
    let app = MetroApp::new(bpm);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([480.0, 460.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Metronome",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
