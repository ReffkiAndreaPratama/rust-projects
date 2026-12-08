//! Snippet Vault GUI — brankas potongan kode: judul, bahasa, tag, isi;
//! cari, tambah/sunting/hapus, salin isi ke clipboard.
//! Data di `snippets.txt`: judul \t bahasa \t tag1,tag2 \t isi (escape \n dan \\).
//! Contoh: snippet-vault-gui [--smoke]

use std::fs;
use std::path::Path;
use tools_shared::{args, flag_value, has_flag};

#[derive(Clone)]
struct Snippet {
    title: String,
    language: String,
    tags: Vec<String>,
    code: String,
}

fn escape_code(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "    ")
}

fn unescape_code(s: &str) -> String {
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

fn load_snippets(path: &Path) -> Vec<Snippet> {
    let mut out: Vec<Snippet> = Vec::new();
    if let Ok(text) = fs::read_to_string(path) {
        for line in text.lines() {
            let p: Vec<&str> = line.split('\t').collect();
            if p.len() >= 4 {
                out.push(Snippet {
                    title: p[0].trim().to_string(),
                    language: p[1].trim().to_string(),
                    tags: p[2].split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect(),
                    code: unescape_code(p[3]),
                });
            }
        }
    }
    out
}

fn save_snippets(path: &Path, snippets: &[Snippet]) -> Result<(), String> {
    let mut text = String::new();
    for s in snippets {
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            s.title,
            s.language,
            s.tags.join(","),
            escape_code(&s.code)
        ));
    }
    fs::write(path, text).map_err(|e| format!("gagal menyimpan {}: {e}", path.display()))
}

struct VaultApp {
    file: String,
    snippets: Vec<Snippet>,
    selected: Option<usize>,
    search: String,
    edit_title: String,
    edit_language: String,
    edit_tags: String,
    edit_code: String,
    status: String,
}

impl VaultApp {
    fn persist(&mut self) {
        if let Err(e) = save_snippets(Path::new(&self.file), &self.snippets) {
            self.status = e;
        }
    }
    fn load_selected(&mut self, i: usize) {
        if let Some(s) = self.snippets.get(i) {
            self.selected = Some(i);
            self.edit_title = s.title.clone();
            self.edit_language = s.language.clone();
            self.edit_tags = s.tags.join(", ");
            self.edit_code = s.code.clone();
        }
    }
    fn save_editor(&mut self) {
        if self.edit_title.trim().is_empty() {
            self.status = "Judul wajib diisi.".into();
            return;
        }
        let entry = Snippet {
            title: self.edit_title.trim().to_string(),
            language: self.edit_language.trim().to_string(),
            tags: self.edit_tags.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect(),
            code: self.edit_code.clone(),
        };
        match self.selected {
            Some(i) if i < self.snippets.len() => {
                self.snippets[i] = entry;
                self.status = "Snippet diperbarui.".into();
            }
            _ => {
                self.snippets.push(entry);
                self.selected = Some(self.snippets.len() - 1);
                self.status = "Snippet baru disimpan.".into();
            }
        }
        self.persist();
    }
    fn new_snippet(&mut self) {
        self.selected = None;
        self.edit_title.clear();
        self.edit_language = "rust".into();
        self.edit_tags.clear();
        self.edit_code.clear();
        self.status = "Snippet baru — isi lalu Simpan.".into();
    }
    fn delete_selected(&mut self) {
        if let Some(i) = self.selected {
            if i < self.snippets.len() {
                let removed = self.snippets.remove(i);
                self.persist();
                self.status = format!("Snippet '{}' dihapus.", removed.title);
                self.new_snippet();
            }
        }
    }
}

impl eframe::App for VaultApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🧩 Snippet Vault");
                if ui.button("➕ Baru").clicked() {
                    self.new_snippet();
                }
                if ui.button("💾 Simpan").clicked() {
                    self.save_editor();
                }
                if ui.button("🗑 Hapus").clicked() {
                    self.delete_selected();
                }
                if ui.button("📋 Salin kode terpilih").clicked() {
                    ctx.copy_text(self.edit_code.clone());
                    self.status = "Kode disalin ke clipboard.".into();
                }
                ui.label(&self.status);
            });
            ui.horizontal(|ui| {
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(240.0).hint_text("judul/tag/bahasa/isi…"));
            });
        });
        egui::SidePanel::left("snippets").default_width(320.0).show(ctx, |ui| {
            let needle = self.search.to_ascii_lowercase();
            let mut clicked: Option<usize> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, s) in self.snippets.iter().enumerate() {
                    if !needle.is_empty() {
                        let hay = format!("{} {} {} {}", s.title, s.language, s.tags.join(" "), s.code).to_ascii_lowercase();
                        if !hay.contains(&needle) {
                            continue;
                        }
                    }
                    let selected = self.selected == Some(i);
                    if ui.selectable_label(selected, format!("{} ({})", s.title, s.language)).clicked() {
                        clicked = Some(i);
                    }
                }
            });
            if let Some(i) = clicked {
                self.load_selected(i);
            }
            if self.snippets.is_empty() {
                ui.label("Belum ada snippet. Klik Baru.");
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.edit_title).desired_width(360.0).hint_text("Judul snippet"));
                ui.add(egui::TextEdit::singleline(&mut self.edit_language).desired_width(120.0).hint_text("rust"));
                ui.add(egui::TextEdit::singleline(&mut self.edit_tags).desired_width(260.0).hint_text("tag, koma"));
            });
            ui.add(
                egui::TextEdit::multiline(&mut self.edit_code)
                    .desired_width(ui.available_width())
                    .desired_rows(20)
                    .font(egui::FontId::monospace(13.0))
                    .hint_text("Tempel kode di sini…"),
            );
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "snippets.txt".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("snippet-vault-gui [--file DATA] — simpan & cari potongan kode. --smoke tes simpan/muat.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let sample = vec![Snippet {
            title: "Hello Rust".into(),
            language: "rust".into(),
            tags: vec!["contoh".into()],
            code: "fn main() {\n    println!(\"halo\");\n}".into(),
        }];
        let tmp = std::env::temp_dir().join("batch12-snippets-smoke.txt");
        match save_snippets(&tmp, &sample) {
            Ok(()) => {
                let loaded = load_snippets(&tmp);
                println!(
                    "smoke: {} snippet, judul '{}', kode {} baris",
                    loaded.len(),
                    loaded[0].title,
                    loaded[0].code.lines().count()
                );
                let _ = fs::remove_file(&tmp);
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let app = VaultApp {
        snippets: load_snippets(Path::new(&file)),
        file,
        selected: None,
        search: String::new(),
        edit_title: String::new(),
        edit_language: "rust".into(),
        edit_tags: String::new(),
        edit_code: String::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1140.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Snippet Vault", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_roundtrip() {
        let raw = "a\\b\nc\td";
        // tab menjadi 4 spasi saat escape (by design), newline/backslash roundtrip
        assert_eq!(unescape_code(&escape_code("a\\b\nc")), "a\\b\nc");
        let _ = raw;
    }
}
