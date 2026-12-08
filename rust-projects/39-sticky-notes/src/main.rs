//! Sticky Notes — catatan tempel digital dengan label warna & pin.
//! Data: `sticky.txt` (format: warna|pin|teks)
//! Contoh: sticky-notes add "Beli kopi" --color kuning --pin
//!         sticky-notes list

use std::path::Path;
use tools_shared::{args, flag_value, has_flag, read_lines, write_lines};

const FILE: &str = "sticky.txt";

#[derive(Clone)]
struct Note {
    color: String,
    pinned: bool,
    text: String,
}

fn dot(color: &str) -> &'static str {
    match color.to_ascii_lowercase().as_str() {
        "kuning" | "yellow" => "🟡",
        "hijau" | "green" => "🟢",
        "merah" | "red" => "🔴",
        "biru" | "blue" => "🔵",
        "ungu" | "purple" => "🟣",
        _ => "⚪",
    }
}

fn load() -> Vec<Note> {
    read_lines(Path::new(FILE))
        .iter()
        .filter_map(|l| {
            let p: Vec<&str> = l.splitn(3, '|').collect();
            if p.len() < 3 {
                return None;
            }
            Some(Note {
                color: p[0].into(),
                pinned: p[1] == "1",
                text: p[2].into(),
            })
        })
        .collect()
}

fn save(notes: &[Note]) {
    let lines: Vec<String> = notes
        .iter()
        .map(|n| format!("{}|{}|{}", n.color, if n.pinned { 1 } else { 0 }, n.text))
        .collect();
    write_lines(Path::new(FILE), &lines).expect("gagal menyimpan sticky.txt");
}

// ---------------------------------------------------------------- GUI (egui)

const GUI_COLORS: [&str; 6] = ["kuning", "hijau", "merah", "biru", "ungu", "putih"];

fn color32(name: &str) -> egui::Color32 {
    match name.to_ascii_lowercase().as_str() {
        "kuning" | "yellow" => egui::Color32::YELLOW,
        "hijau" | "green" => egui::Color32::GREEN,
        "merah" | "red" => egui::Color32::RED,
        "biru" | "blue" => egui::Color32::LIGHT_BLUE,
        "ungu" | "purple" => egui::Color32::from_rgb(200, 120, 255),
        _ => egui::Color32::WHITE,
    }
}

struct GuiApp {
    notes: Vec<Note>,
    new_text: String,
    color_idx: usize,
    status: String,
}

impl GuiApp {
    fn new() -> Self {
        GuiApp {
            notes: load(),
            new_text: String::new(),
            color_idx: 0,
            status: "Tambah catatan tempel, pin, atau hapus dari sini.".into(),
        }
    }
}

impl eframe::App for GuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut clicked: Option<(usize, bool)> = None; // (index, true=pin / false=hapus)
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Sticky Notes");
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_text)
                        .desired_width(240.0)
                        .hint_text("Catatan baru..."),
                );
                egui::ComboBox::from_label("Warna")
                    .selected_text(GUI_COLORS[self.color_idx])
                    .show_ui(ui, |ui| {
                        for (i, c) in GUI_COLORS.iter().enumerate() {
                            ui.selectable_value(&mut self.color_idx, i, *c);
                        }
                    });
                if ui.button("Tambah").clicked() {
                    let text = self.new_text.trim().to_string();
                    if !text.is_empty() {
                        self.notes.push(Note {
                            color: GUI_COLORS[self.color_idx].to_string(),
                            pinned: false,
                            text,
                        });
                        self.new_text.clear();
                        save(&self.notes);
                        self.status = "Catatan ditambahkan.".into();
                    }
                }
            });
            ui.separator();
            let snapshot = self.notes.clone();
            egui::ScrollArea::vertical().show(ui, |ui| {
                if snapshot.is_empty() {
                    ui.label("Belum ada catatan tempel.");
                }
                for (i, n) in snapshot.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("●").color(color32(&n.color)));
                        ui.label(&n.text);
                        if ui
                            .small_button(if n.pinned { "📍" } else { "📌" })
                            .clicked()
                        {
                            clicked = Some((i, true));
                        }
                        if ui.small_button("🗑").clicked() {
                            clicked = Some((i, false));
                        }
                    });
                }
            });
            ui.separator();
            ui.label(&self.status);
        });

        if let Some((idx, is_pin)) = clicked {
            if idx < self.notes.len() {
                if is_pin {
                    self.notes[idx].pinned = !self.notes[idx].pinned;
                    self.status = if self.notes[idx].pinned {
                        "Catatan di-pin.".into()
                    } else {
                        "Pin dilepas.".into()
                    };
                } else {
                    let removed = self.notes.remove(idx);
                    self.status = format!("Dihapus: {}", removed.text);
                }
                save(&self.notes);
            }
        }
    }
}

fn run_gui() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([500.0, 440.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Sticky Notes",
        options,
        Box::new(|_cc| Ok(Box::new(GuiApp::new()))),
    );
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--gui") {
        run_gui();
        return;
    }
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("list");
    let mut notes = load();
    match cmd {
        "--help" | "-h" | "help" => {
            println!("sticky-notes — catatan tempel dengan warna & pin");
            println!("  sticky-notes add <teks> [--color kuning|hijau|merah|biru|ungu] [--pin]");
            println!("  sticky-notes list              semua catatan (yang di-pin di atas)");
            println!("  sticky-notes pin <nomor>       pin/unpin catatan");
            println!("  sticky-notes remove <nomor>    hapus catatan");
            println!("  sticky-notes search <kata>     cari catatan");
        }
        "add" => {
            let color = flag_value(&a, "--color").unwrap_or_else(|| "kuning".into());
            let pinned = has_flag(&a, "--pin");
            let mut words: Vec<String> = Vec::new();
            let mut skip = false;
            for w in &a[1..] {
                if skip {
                    skip = false;
                    continue;
                }
                if w == "--color" {
                    skip = true;
                    continue;
                }
                if !w.starts_with("--") {
                    words.push(w.clone());
                }
            }
            let text = words.join(" ");
            if text.trim().is_empty() {
                println!("Contoh: sticky-notes add \"Beli kopi\" --color kuning");
                return;
            }
            notes.push(Note { color, pinned, text });
            save(&notes);
            println!("Catatan ditambahkan (nomor {}).", notes.len());
        }
        "list" => {
            if notes.is_empty() {
                println!("Belum ada catatan tempel.");
                return;
            }
            // tampilkan yang di-pin duluan, tetap tandai nomor aslinya
            let mut indexed: Vec<(usize, &Note)> = notes.iter().enumerate().collect();
            indexed.sort_by_key(|(_, n)| std::cmp::Reverse(n.pinned));
            for (i, n) in indexed {
                println!(
                    "{}. {} {} {}",
                    i + 1,
                    dot(&n.color),
                    if n.pinned { "📌" } else { "  " },
                    n.text
                );
            }
        }
        "pin" | "remove" | "delete" => {
            let Some(n) = a.get(1).and_then(|s| s.parse::<usize>().ok()) else {
                println!("Sebutkan nomornya, contoh: sticky-notes pin 1");
                return;
            };
            if n == 0 || n > notes.len() {
                println!("Tidak ada catatan nomor {n}.");
                return;
            }
            if cmd == "pin" {
                notes[n - 1].pinned = !notes[n - 1].pinned;
                println!(
                    "Catatan {n} {}",
                    if notes[n - 1].pinned { "di-pin 📌" } else { "di-unpin" }
                );
            } else {
                let r = notes.remove(n - 1);
                println!("Dihapus: {}", r.text);
            }
            save(&notes);
        }
        "search" => {
            let kw = a[1..].join(" ").to_lowercase();
            let mut found = 0;
            for (i, n) in notes.iter().enumerate() {
                if n.text.to_lowercase().contains(&kw) {
                    println!("{}. {} {}", i + 1, dot(&n.color), n.text);
                    found += 1;
                }
            }
            println!("{found} catatan cocok.");
        }
        other => println!("Perintah tak dikenal: {other} (coba --help)"),
    }
}
