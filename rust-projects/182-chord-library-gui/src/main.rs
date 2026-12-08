//! Chord Library GUI — diagram akor gitar (nada senar EADGBE) + putar bunyinya.
//! Frekuensi senar terbuka: E2 A2 D3 G3 B3 E4, naik semitone per fret.
//! Klik nama akor untuk diagramnya, klik Strum untuk mendengar bunyinya (rodio).
//! Contoh: chord-library-gui [--smoke]

use std::io::Cursor;
use tools_shared::{args, flag_value, has_flag};

#[derive(Clone)]
struct Chord {
    name: &'static str,
    kind: &'static str,
    frets: [i8; 6], // senar E A D G B e; -1 = bisu, 0 = terbuka
}

const OPEN_FREQ: [f64; 6] = [82.41, 110.0, 146.83, 196.0, 246.94, 329.63];
const SR: u32 = 44100;

const CHORDS: [Chord; 16] = [
    Chord { name: "C", kind: "Mayor", frets: [-1, 3, 2, 0, 1, 0] },
    Chord { name: "G", kind: "Mayor", frets: [3, 2, 0, 0, 0, 3] },
    Chord { name: "D", kind: "Mayor", frets: [-1, -1, 0, 2, 3, 2] },
    Chord { name: "A", kind: "Mayor", frets: [-1, 0, 2, 2, 2, 0] },
    Chord { name: "E", kind: "Mayor", frets: [0, 2, 2, 1, 0, 0] },
    Chord { name: "F", kind: "Mayor (barre)", frets: [1, 3, 3, 2, 1, 1] },
    Chord { name: "Am", kind: "Minor", frets: [-1, 0, 2, 2, 1, 0] },
    Chord { name: "Em", kind: "Minor", frets: [0, 2, 2, 0, 0, 0] },
    Chord { name: "Dm", kind: "Minor", frets: [-1, -1, 0, 2, 3, 1] },
    Chord { name: "Bm", kind: "Minor (barre)", frets: [-1, 2, 4, 4, 3, 2] },
    Chord { name: "G7", kind: "7", frets: [3, 2, 0, 0, 0, 1] },
    Chord { name: "C7", kind: "7", frets: [-1, 3, 2, 3, 1, 0] },
    Chord { name: "D7", kind: "7", frets: [-1, -1, 0, 2, 1, 2] },
    Chord { name: "Am7", kind: "minor 7", frets: [-1, 0, 2, 0, 1, 0] },
    Chord { name: "Cmaj7", kind: "mayor 7", frets: [-1, 3, 2, 0, 0, 0] },
    Chord { name: "Fmaj7", kind: "mayor 7", frets: [-1, -1, 3, 2, 1, 0] },
];

fn freq_for(string_idx: usize, fret: i8) -> Option<f64> {
    if fret < 0 {
        return None;
    }
    Some(OPEN_FREQ[string_idx] * 2.0f64.powf(fret as f64 / 12.0))
}

fn strum_wav(chord: &Chord) -> Vec<u8> {
    let total_secs = 1.6f64;
    let n = (SR as f64 * total_secs) as usize;
    let mut samples = vec![0.0f32; n];
    let mut start = 0usize;
    for (si, &fret) in chord.frets.iter().enumerate() {
        if let Some(freq) = freq_for(si, fret) {
            let dur = (SR as f64 * 0.9) as usize;
            for i in 0..dur {
                let idx = start + i;
                if idx >= n {
                    break;
                }
                let t = i as f64 / SR as f64;
                let frac = i as f64 / dur as f64;
                let env = (1.0 - frac).powf(1.2);
                // petikan sederhana: fundamental + harmonik ke-2 yang lebih lemah
                let v = ((2.0 * std::f64::consts::PI * freq * t).sin()
                    + 0.35 * (2.0 * std::f64::consts::PI * freq * 2.0 * t).sin())
                    * env
                    * 0.45;
                samples[idx] += v as f32;
            }
        }
        start += (0.07 * SR as f64) as usize;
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

struct ChordApp {
    selected: usize,
    search: String,
    stream: Option<(rodio::OutputStream, rodio::OutputStreamHandle)>,
    sink: Option<rodio::Sink>,
    status: String,
    volume: f64,
}

impl ChordApp {
    fn play_selected(&mut self) {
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
        let chord = &CHORDS[self.selected.min(CHORDS.len() - 1)];
        let bytes = strum_wav(chord);
        if let Ok(dec) = rodio::Decoder::new(Cursor::new(bytes)) {
            if let Some(sink) = &self.sink {
                sink.set_volume((self.volume as f32).clamp(0.0, 1.0));
                sink.append(dec);
                self.status = format!("Memainkan strum {}.", chord.name);
            }
        }
    }
}

impl eframe::App for ChordApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("chords").default_width(220.0).show(ctx, |ui| {
            ui.heading("Perpustakaan Akor");
            ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(190.0).hint_text("Cari (C, Am, G7…)"));
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, c) in CHORDS.iter().enumerate() {
                    if !self.search.trim().is_empty()
                        && !c.name.to_ascii_lowercase().contains(&self.search.trim().to_ascii_lowercase())
                    {
                        continue;
                    }
                    if ui.selectable_label(self.selected == i, format!("{} — {}", c.name, c.kind)).clicked() {
                        self.selected = i;
                    }
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let chord = &CHORDS[self.selected.min(CHORDS.len() - 1)];
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("{} ({})", chord.name, chord.kind)).size(24.0).strong());
                if ui.button("🎸 Strum").clicked() {
                    self.play_selected();
                }
            });
            ui.add(egui::Slider::new(&mut self.volume, 0.0..=1.0).text("Volume"));
            ui.label(&self.status);
            ui.separator();
            // diagram: 6 senar vertikal, 4 fret dari fret dasar
            let positive: Vec<i8> = chord.frets.iter().copied().filter(|f| *f > 0).collect();
            let base_fret = positive.iter().min().copied().unwrap_or(1).max(1);
            ui.label(format!("Fret mulai: {base_fret} · ● = jari di fret · ○ = senar terbuka · × = bisu"));
            let (rect, _) = ui.allocate_exact_size(egui::vec2(360.0, 300.0), egui::Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(30, 24, 18));
            let left = rect.left() + 50.0;
            let right = rect.right() - 30.0;
            let top = rect.top() + 46.0;
            let row_h = 52.0;
            let string_names = ["E", "A", "D", "G", "B", "e"];
            for si in 0..6 {
                let x = left + si as f32 * (right - left) / 5.0;
                // garis senar
                painter.line_segment(
                    [egui::pos2(x, top), egui::pos2(x, top + row_h * 4.0)],
                    egui::Stroke::new(1.5, egui::Color32::from_rgb(200, 180, 150)),
                );
                // label senar di atas
                painter.text(
                    egui::pos2(x, top - 30.0),
                    egui::Align2::CENTER_CENTER,
                    string_names[si],
                    egui::FontId::default(),
                    egui::Color32::LIGHT_GRAY,
                );
                let fret = chord.frets[si];
                if fret < 0 {
                    painter.text(egui::pos2(x, top - 14.0), egui::Align2::CENTER_CENTER, "×", egui::FontId::default(), egui::Color32::from_rgb(230, 110, 110));
                } else if fret == 0 {
                    painter.text(egui::pos2(x, top - 14.0), egui::Align2::CENTER_CENTER, "○", egui::FontId::default(), egui::Color32::from_rgb(120, 220, 150));
                } else {
                    let row = (fret - base_fret).max(0) as usize;
                    let y = top + row as f32 * row_h + row_h / 2.0;
                    painter.circle_filled(egui::pos2(x, y), 13.0, egui::Color32::from_rgb(250, 200, 80));
                    painter.text(egui::pos2(x, y), egui::Align2::CENTER_CENTER, fret.to_string(), egui::FontId::default(), egui::Color32::BLACK);
                }
            }
            // garis fret + nut
            for fi in 0..=4 {
                let y = top + fi as f32 * row_h;
                let w = if fi == 0 && base_fret == 1 { 5.0 } else { 2.0 };
                painter.line_segment(
                    [egui::pos2(left, y), egui::pos2(right, y)],
                    egui::Stroke::new(w, egui::Color32::from_rgb(170, 150, 120)),
                );
                if fi < 4 {
                    painter.text(
                        egui::pos2(left - 12.0, y + row_h / 2.0),
                        egui::Align2::CENTER_CENTER,
                        format!("{}", base_fret + fi as i8),
                        egui::FontId::monospace(12.0),
                        egui::Color32::GRAY,
                    );
                }
            }
            ui.separator();
            ui.label("Frekuensi tiap senar:");
            for (si, &fret) in chord.frets.iter().enumerate() {
                let label = match freq_for(si, fret) {
                    Some(f) => format!("{:.1} Hz", f),
                    None => "— (bisu)".to_string(),
                };
                ui.label(format!("Senar {}: fret {} → {}", string_names[si], if fret < 0 { "×".to_string() } else { fret.to_string() }, label));
            }
        });
    }
}

fn main() {
    let a = args();
    let initial_name = flag_value(&a, "--chord").unwrap_or_default();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("chord-library-gui — diagram + bunyi akor gitar. --smoke [--chord C] tes hitung frekuensi.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let idx = CHORDS
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(&initial_name))
            .unwrap_or(0);
        let chord = &CHORDS[idx];
        let freqs: Vec<String> = chord
            .frets
            .iter()
            .enumerate()
            .map(|(si, f)| match freq_for(si, *f) {
                Some(v) => format!("{v:.1}"),
                None => "x".into(),
            })
            .collect();
        println!(
            "smoke: {} akor tersedia; {} ({}) frekuensi senar EADGBE = {:?}, wav strum {} byte",
            CHORDS.len(),
            chord.name,
            chord.kind,
            freqs,
            strum_wav(chord).len()
        );
        return;
    }
    let selected = CHORDS
        .iter()
        .position(|c| c.name.eq_ignore_ascii_case(&initial_name))
        .unwrap_or(0);
    let app = ChordApp {
        selected,
        search: String::new(),
        stream: None,
        sink: None,
        status: String::new(),
        volume: 0.8,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([760.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Chord Library", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frequencies_sane() {
        assert!((freq_for(1, 0).unwrap() - 110.0).abs() < 0.01);
        assert!((freq_for(1, 2).unwrap() - 123.47).abs() < 0.1);
        assert!(freq_for(0, -1).is_none());
        assert!(strum_wav(&CHORDS[0]).len() > 1000);
    }
}
