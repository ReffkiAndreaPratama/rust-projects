//! Hex Editor GUI — lihat & edit byte file dalam hex dump.
//! Contoh: hex-editor [file] [--smoke]

use std::fs;
use std::path::Path;
use tools_shared::args;

#[derive(Clone)]
struct HexApp {
    path: String,
    data: Vec<u8>,
    selected: Option<usize>,
    edit_hex: String,
    search_hex: String,
    status: String,
}

impl HexApp {
    fn load(&mut self) {
        match fs::read(&self.path) {
            Ok(d) => {
                self.status = format!("{} byte dimuat dari {}", d.len(), self.path);
                self.data = d;
                self.selected = None;
                self.edit_hex.clear();
            }
            Err(e) => self.status = format!("Gagal membaca file: {e}"),
        }
    }
    fn apply_edit(&mut self) {
        let Some(i) = self.selected else {
            self.status = "Pilih byte dulu.".into();
            return;
        };
        let t = self.edit_hex.trim();
        match u8::from_str_radix(t, 16) {
            Ok(b) if t.len() == 2 => {
                if i < self.data.len() {
                    self.data[i] = b;
                    self.status = format!("Byte {i} sekarang {:02X}. Jangan lupa Simpan.", b);
                }
            }
            _ => self.status = "Ketik tepat 2 digit hex, mis. FF.".into(),
        }
    }
    fn save(&mut self) {
        match fs::write(&self.path, &self.data) {
            Ok(()) => self.status = format!("Tersimpan ke {} ({} byte).", self.path, self.data.len()),
            Err(e) => self.status = format!("Gagal menyimpan: {e}"),
        }
    }
    fn search(&mut self) {
        let cleaned: String = self.search_hex.chars().filter(|c| !c.is_whitespace()).collect();
        if cleaned.len() % 2 != 0 || cleaned.is_empty() {
            self.status = "Pola cari harus genap digit hex, mis. DE AD BE EF.".into();
            return;
        }
        let mut pat: Vec<u8> = Vec::new();
        let chars: Vec<char> = cleaned.chars().collect();
        for pair in chars.chunks(2) {
            let s: String = pair.iter().collect();
            match u8::from_str_radix(&s, 16) {
                Ok(b) => pat.push(b),
                Err(_) => {
                    self.status = "Pola cari bukan hex yang valid.".into();
                    return;
                }
            }
        }
        if pat.is_empty() || self.data.len() < pat.len() {
            self.status = "Tidak ditemukan.".into();
            return;
        }
        let mut count = 0usize;
        let mut first: Option<usize> = None;
        for i in 0..=self.data.len() - pat.len() {
            if &self.data[i..i + pat.len()] == pat.as_slice() {
                if first.is_none() {
                    first = Some(i);
                }
                count += 1;
            }
        }
        match first {
            Some(pos) => {
                self.selected = Some(pos);
                self.edit_hex = format!("{:02X}", self.data[pos]);
                self.status = format!("Ditemukan {count}x, pertama di offset {pos} (0x{pos:X}).");
            }
            None => self.status = "Tidak ditemukan.".into(),
        }
    }
}

impl eframe::App for HexApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(340.0).hint_text("path/file.bin"));
                if ui.button("Buka").clicked() {
                    self.load();
                }
                if ui.button("💾 Simpan").clicked() {
                    self.save();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Cari (hex):");
                ui.add(egui::TextEdit::singleline(&mut self.search_hex).desired_width(200.0).hint_text("DE AD"));
                if ui.button("Cari").clicked() {
                    self.search();
                }
                ui.label("Edit byte:");
                ui.add(egui::TextEdit::singleline(&mut self.edit_hex).desired_width(56.0).hint_text("FF"));
                if ui.button("Terapkan").clicked() {
                    self.apply_edit();
                }
                match self.selected {
                    Some(i) if i < self.data.len() => {
                        ui.label(format!("offset {i} (0x{i:X}) = {:02X}", self.data[i]));
                    }
                    _ => {}
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.data.is_empty() {
                ui.label("Muat file biner untuk melihat hex dump-nya.");
                return;
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.vertical(|ui| {
                    for (row_idx, chunk) in self.data.chunks(16).enumerate() {
                        let offset = row_idx * 16;
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(format!("{offset:08X}:")).monospace().color(egui::Color32::GRAY));
                            for (j, byte) in chunk.iter().enumerate() {
                                let i = offset + j;
                                let mut btn = egui::Button::new(egui::RichText::new(format!("{byte:02X}")).monospace());
                                if self.selected == Some(i) {
                                    btn = btn.fill(egui::Color32::from_rgb(50, 90, 160));
                                }
                                if ui.add(btn).clicked() {
                                    self.selected = Some(i);
                                    self.edit_hex = format!("{:02X}", self.data[i]);
                                }
                            }
                            let ascii: String = chunk
                                .iter()
                                .map(|b| if b.is_ascii_graphic() || *b == b' ' { *b as char } else { '·' })
                                .collect();
                            ui.label(egui::RichText::new(ascii).monospace().color(egui::Color32::GRAY));
                        });
                    }
                });
            });
        });
    }
}

fn main() {
    let a = args();
    let path = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| "file.bin".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("hex-editor [file] — editor hex GUI (klik byte untuk edit). --smoke untuk tes muat.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match fs::read(&path) {
            Ok(d) => println!("smoke: {} byte dari {path}, byte pertama {:?}", d.len(), d.first()),
            Err(e) => println!("smoke: gagal membaca {path}: {e}"),
        }
        return;
    }
    let mut app = HexApp {
        path: path.clone(),
        data: Vec::new(),
        selected: None,
        edit_hex: String::new(),
        search_hex: String::new(),
        status: String::new(),
    };
    if Path::new(&path).exists() {
        app.load();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Hex Editor",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
