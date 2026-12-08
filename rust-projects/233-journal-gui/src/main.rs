//! Journal GUI — jurnal harian: judul, mood, tag, isi; cari & sunting entri.
//! Data di `journal.txt` (satu entri per baris TSV dengan isi ter-escape \n).
//! Format baris: epoch_day \t judul \t mood \t tag1,tag2 \t isi(\n literal).
//! Contoh: journal-gui [--smoke]

use std::fs;
use std::path::Path;
use tools_shared::{args, flag_value, has_flag, today_days, today_string, ymd_from_days};

#[derive(Clone)]
struct JournalEntry {
    days: i64,
    title: String,
    mood: String,
    tags: Vec<String>,
    body: String,
}

fn fmt_day(days: i64) -> String {
    let (y, m, d) = ymd_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

const MOODS: [&str; 6] = ["😄 Senang", "🙂 Biasa", "😐 Netral", "😔 Sedih", "😤 Stres", "🚀 Bersemangat"];

fn escape_body(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', " ")
}

fn unescape_body(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn load_journal(path: &Path) -> Vec<JournalEntry> {
    let mut out: Vec<JournalEntry> = Vec::new();
    if let Ok(text) = fs::read_to_string(path) {
        for line in text.lines() {
            let p: Vec<&str> = line.split('\t').collect();
            if p.len() >= 5 {
                if let Ok(days) = p[0].trim().parse::<i64>() {
                    out.push(JournalEntry {
                        days,
                        title: p[1].trim().to_string(),
                        mood: p[2].trim().to_string(),
                        tags: p[3].split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect(),
                        body: unescape_body(p[4]),
                    });
                }
            }
        }
    }
    out.sort_by_key(|e| e.days);
    out
}

fn save_journal(path: &Path, entries: &[JournalEntry]) -> Result<(), String> {
    let mut text = String::new();
    for e in entries {
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            e.days,
            e.title,
            e.mood,
            e.tags.join(","),
            escape_body(&e.body)
        ));
    }
    fs::write(path, text).map_err(|e| format!("gagal menyimpan {}: {e}", path.display()))
}

struct JournalApp {
    file: String,
    entries: Vec<JournalEntry>,
    selected: Option<usize>,
    edit_title: String,
    edit_mood: String,
    edit_tags: String,
    edit_body: String,
    edit_date: String,
    search: String,
    status: String,
}

impl JournalApp {
    fn persist(&mut self) {
        if let Err(e) = save_journal(Path::new(&self.file), &self.entries) {
            self.status = e;
        }
    }
    fn load_selected_into_editor(&mut self, idx: usize) {
        if let Some(e) = self.entries.get(idx) {
            self.selected = Some(idx);
            self.edit_title = e.title.clone();
            self.edit_mood = e.mood.clone();
            self.edit_tags = e.tags.join(", ");
            self.edit_body = e.body.clone();
            self.edit_date = fmt_day(e.days);
        }
    }
    fn save_editor(&mut self) {
        let days = tools_shared::parse_date(self.edit_date.trim()).unwrap_or_else(today_days);
        let tags: Vec<String> = self
            .edit_tags
            .split(',')
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();
        let entry = JournalEntry {
            days,
            title: self.edit_title.trim().to_string(),
            mood: self.edit_mood.clone(),
            tags,
            body: self.edit_body.clone(),
        };
        match self.selected {
            Some(i) if i < self.entries.len() => {
                self.entries[i] = entry;
                self.status = "Entri diperbarui.".into();
            }
            _ => {
                self.entries.push(entry);
                self.status = "Entri baru disimpan.".into();
            }
        }
        self.entries.sort_by_key(|e| e.days);
        // sesuaikan selected ke entri yang baru disimpan (cari berdasarkan tanggal+judul)
        self.persist();
    }
    fn new_entry(&mut self) {
        self.selected = None;
        self.edit_title.clear();
        self.edit_mood = MOODS[1].to_string();
        self.edit_tags.clear();
        self.edit_body.clear();
        self.edit_date = today_string();
        self.status = "Entri baru — isi lalu Simpan.".into();
    }
    fn delete_selected(&mut self) {
        if let Some(i) = self.selected {
            if i < self.entries.len() {
                let removed = self.entries.remove(i);
                self.persist();
                self.status = format!("Entri '{}' dihapus.", removed.title);
                self.new_entry();
            }
        }
    }
}

impl eframe::App for JournalApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let _ = ctx;
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("📓 Journal");
                if ui.button("➕ Entri baru").clicked() {
                    self.new_entry();
                }
                if ui.button("💾 Simpan entri").clicked() {
                    self.save_editor();
                }
                if ui.button("🗑 Hapus").clicked() {
                    self.delete_selected();
                }
                ui.label(&self.status);
            });
            ui.horizontal(|ui| {
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(240.0).hint_text("judul/tag/isi…"));
            });
        });
        egui::SidePanel::left("entries").default_width(320.0).show(ctx, |ui| {
            ui.heading("Entri");
            let needle = self.search.to_ascii_lowercase();
            let mut clicked: Option<usize> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, e) in self.entries.iter().enumerate().rev() {
                    if !needle.is_empty() {
                        let hay = format!("{} {} {} {}", e.title, e.mood, e.tags.join(" "), e.body).to_ascii_lowercase();
                        if !hay.contains(&needle) {
                            continue;
                        }
                    }
                    let selected = self.selected == Some(i);
                    let label = format!("{} — {}", fmt_day(e.days), if e.title.is_empty() { "(tanpa judul)" } else { &e.title });
                    if ui.selectable_label(selected, label).clicked() {
                        clicked = Some(i);
                    }
                    if !e.mood.is_empty() {
                        ui.label(egui::RichText::new(format!("   {} {}", e.mood, e.tags.join(" · "))).color(egui::Color32::GRAY));
                    }
                }
            });
            if let Some(i) = clicked {
                self.load_selected_into_editor(i);
            }
            if self.entries.is_empty() {
                ui.label("Belum ada entri. Klik Entri baru untuk mulai.");
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Tanggal:");
                ui.add(egui::TextEdit::singleline(&mut self.edit_date).desired_width(120.0));
                ui.label("Mood:");
                egui::ComboBox::from_label("").selected_text(self.edit_mood.clone()).show_ui(ui, |ui| {
                    for m in MOODS {
                        ui.selectable_value(&mut self.edit_mood, m.to_string(), m);
                    }
                });
            });
            ui.add(egui::TextEdit::singleline(&mut self.edit_title).desired_width(ui.available_width()).hint_text("Judul hari ini…"));
            ui.add(egui::TextEdit::singleline(&mut self.edit_tags).desired_width(ui.available_width()).hint_text("tag, pisah, koma"));
            ui.add(
                egui::TextEdit::multiline(&mut self.edit_body)
                    .desired_width(ui.available_width())
                    .desired_rows(18)
                    .hint_text("Tulis isi jurnal di sini…"),
            );
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "journal.txt".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("journal-gui [--file DATA] — jurnal harian dengan mood & tag. --smoke tes simpan/muat.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let today = today_days();
        let sample = vec![JournalEntry {
            days: today,
            title: "Hari yang baik".into(),
            mood: MOODS[0].into(),
            tags: vec!["kerja".into(), "rust".into()],
            body: "Baris satu\nBaris dua dengan \\ miring".into(),
        }];
        let tmp = std::env::temp_dir().join("batch11-journal-smoke.txt");
        match save_journal(&tmp, &sample) {
            Ok(()) => {
                let loaded = load_journal(&tmp);
                println!(
                    "smoke: {} entri, judul '{}', body mengandung newline={}",
                    loaded.len(),
                    loaded[0].title,
                    loaded[0].body.contains('\n')
                );
                let _ = fs::remove_file(&tmp);
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = JournalApp {
        entries: load_journal(Path::new(&file)),
        file,
        selected: None,
        edit_title: String::new(),
        edit_mood: MOODS[1].to_string(),
        edit_tags: String::new(),
        edit_body: String::new(),
        edit_date: today_string(),
        search: String::new(),
        status: String::new(),
    };
    if !app.entries.is_empty() {
        let last = app.entries.len() - 1;
        app.load_selected_into_editor(last);
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1140.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Journal", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_roundtrip() {
        let raw = "a\\b\nc";
        assert_eq!(unescape_body(&escape_body(raw)), raw);
    }
}
