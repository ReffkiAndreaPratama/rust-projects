//! Subtitle Editor GUI — sunting subtitle .srt: teks & waktu per baris.
//! Contoh: subtitle-editor [file.srt] [--smoke]

use std::fs;
use tools_shared::args;

#[derive(Clone)]
struct Sub {
    start_ms: i64,
    end_ms: i64,
    text: String,
}

fn parse_ts(s: &str) -> Option<i64> {
    // HH:MM:SS,mmm  atau HH:MM:SS.mmm
    let t = s.trim().replace('.', ",");
    let (hms, ms_part) = t.split_once(',')?;
    let p: Vec<i64> = hms.split(':').filter_map(|x| x.parse().ok()).collect();
    if p.len() != 3 {
        return None;
    }
    let ms: i64 = ms_part.parse().ok()?;
    Some(((p[0] * 60 + p[1]) * 60 + p[2]) * 1000 + ms)
}

fn fmt_ts(ms: i64) -> String {
    let s = ms.max(0);
    format!(
        "{:02}:{:02}:{:02},{:03}",
        s / 3_600_000,
        (s / 60_000) % 60,
        (s / 1000) % 60,
        s % 1000
    )
}

fn parse_srt(text: &str) -> Vec<Sub> {
    let normalized = text.replace("\r\n", "\n");
    let mut subs: Vec<Sub> = Vec::new();
    for block in normalized.split("\n\n") {
        let mut lines = block.lines();
        // lewati nomor indeks bila ada
        let first = match lines.next() {
            Some(f) => f.trim(),
            None => continue,
        };
        let timing_line = if first.contains("-->") {
            first.to_string()
        } else {
            match lines.next() {
                Some(l) => l.to_string(),
                None => continue,
            }
        };
        let Some((a, b)) = timing_line.split_once("-->") else {
            continue;
        };
        let (Some(start_ms), Some(end_ms)) = (parse_ts(a), parse_ts(b)) else {
            continue;
        };
        subs.push(Sub {
            start_ms,
            end_ms,
            text: lines.collect::<Vec<_>>().join("\n"),
        });
    }
    subs
}

fn render_srt(subs: &[Sub]) -> String {
    let mut out = String::new();
    for (i, s) in subs.iter().enumerate() {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            i + 1,
            fmt_ts(s.start_ms),
            fmt_ts(s.end_ms),
            s.text
        ));
    }
    out
}

struct SubApp {
    path: String,
    subs: Vec<Sub>,
    selected: Option<usize>,
    f_text: String,
    f_start: String,
    f_end: String,
    status: String,
}

impl SubApp {
    fn load(&mut self) {
        match fs::read_to_string(&self.path) {
            Ok(text) => {
                self.subs = parse_srt(&text);
                self.selected = if self.subs.is_empty() { None } else { Some(0) };
                self.sync_fields();
                self.status = format!("{} subtitle dimuat.", self.subs.len());
            }
            Err(e) => self.status = format!("Gagal membaca SRT: {e}"),
        }
    }
    fn sync_fields(&mut self) {
        match self.selected.and_then(|i| self.subs.get(i)) {
            Some(s) => {
                self.f_text = s.text.clone();
                self.f_start = fmt_ts(s.start_ms);
                self.f_end = fmt_ts(s.end_ms);
            }
            None => {
                self.f_text.clear();
                self.f_start.clear();
                self.f_end.clear();
            }
        }
    }
    fn apply_edit(&mut self) {
        let Some(i) = self.selected else { return };
        match (parse_ts(&self.f_start), parse_ts(&self.f_end)) {
            (Some(s), Some(e)) => {
                if i < self.subs.len() {
                    self.subs[i].start_ms = s;
                    self.subs[i].end_ms = e;
                    self.subs[i].text = self.f_text.clone();
                    self.status = "Perubahan diterapkan (klik Simpan untuk menulis file).".into();
                }
            }
            _ => self.status = "Format waktu harus HH:MM:SS,mmm.".into(),
        }
    }
    fn save(&mut self) {
        match fs::write(&self.path, render_srt(&self.subs)) {
            Ok(()) => self.status = format!("Tersimpan ke {} ({} subtitle).", self.path, self.subs.len()),
            Err(e) => self.status = format!("Gagal menyimpan: {e}"),
        }
    }
}

impl eframe::App for SubApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(360.0).hint_text("film.srt"));
                if ui.button("Muat").clicked() {
                    self.load();
                }
                if ui.button("💾 Simpan").clicked() {
                    self.save();
                }
            });
            ui.label(&self.status);
        });
        egui::SidePanel::left("subs").default_width(340.0).show(ctx, |ui| {
            let mut clicked: Option<usize> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, s) in self.subs.clone().iter().enumerate() {
                    let label = format!(
                        "{}. {} → {}  {}",
                        i + 1,
                        fmt_ts(s.start_ms),
                        fmt_ts(s.end_ms),
                        s.text.lines().next().unwrap_or("")
                    );
                    if ui.selectable_label(self.selected == Some(i), label).clicked() {
                        clicked = Some(i);
                    }
                }
                if self.subs.is_empty() {
                    ui.label("Belum ada subtitle dimuat.");
                }
            });
            if let Some(i) = clicked {
                self.selected = Some(i);
                self.sync_fields();
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.selected.is_none() {
                ui.label("Pilih subtitle di daftar kiri untuk menyuntingnya.");
                return;
            }
            ui.heading("Sunting subtitle terpilih");
            ui.horizontal(|ui| {
                ui.label("Mulai:");
                ui.add(egui::TextEdit::singleline(&mut self.f_start).desired_width(140.0));
                ui.label("Selesai:");
                ui.add(egui::TextEdit::singleline(&mut self.f_end).desired_width(140.0));
            });
            ui.label("Teks:");
            ui.add(egui::TextEdit::multiline(&mut self.f_text).desired_width(520.0).desired_rows(5));
            if ui.button("Terapkan perubahan").clicked() {
                self.apply_edit();
            }
            ui.separator();
            ui.label("Format waktu: HH:MM:SS,mmm — contoh 00:01:23,456");
        });
    }
}

const SAMPLE_SRT: &str = "1\n00:00:01,000 --> 00:00:03,500\nHalo dunia subtitle\n\n2\n00:00:04,000 --> 00:00:06,250\nBaris kedua di sini\n";

fn main() {
    let a = args();
    let path = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| "subtitle.srt".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("subtitle-editor [file.srt] — editor subtitle GUI. --smoke untuk tes parser.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let file_subs = if std::path::Path::new(&path).exists() {
            fs::read_to_string(&path).map(|t| parse_srt(&t)).unwrap_or_default()
        } else {
            Vec::new()
        };
        let subs = if file_subs.is_empty() { parse_srt(SAMPLE_SRT) } else { file_subs };
        println!(
            "smoke: {} subtitle ter-parse (pertama: {} → {})",
            subs.len(),
            subs.first().map(|s| fmt_ts(s.start_ms)).unwrap_or_default(),
            subs.first().map(|s| fmt_ts(s.end_ms)).unwrap_or_default()
        );
        return;
    }
    let mut app = SubApp {
        path,
        subs: Vec::new(),
        selected: None,
        f_text: String::new(),
        f_start: String::new(),
        f_end: String::new(),
        status: String::new(),
    };
    app.load();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Subtitle Editor",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_srt_roundtrip() {
        let subs = parse_srt(SAMPLE_SRT);
        assert_eq!(subs.len(), 2);
        assert_eq!(subs[0].start_ms, 1000);
        assert_eq!(subs[0].end_ms, 3500);
        let rendered = render_srt(&subs);
        assert!(rendered.contains("00:00:01,000 --> 00:00:03,500"));
    }
}
