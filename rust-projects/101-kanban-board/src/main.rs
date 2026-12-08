//! Kanban Board GUI — papan Todo/Doing/Done dengan kartu yang bisa digeser.
//! Data tersimpan di file JSON (kanban.json). Terinspirasi Trello.
//! Contoh: kanban-board [--file papan.json]

use std::fs;
use std::path::Path;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value};

#[derive(Clone)]
struct Card {
    id: u64,
    text: String,
}

struct KanbanApp {
    file: String,
    columns: [Vec<Card>; 3],
    new_text: String,
    status: String,
}

const TITLES: [&str; 3] = ["📋 Todo", "🔨 Doing", "✅ Done"];

impl KanbanApp {
    fn load(file: &str) -> Self {
        let mut columns: [Vec<Card>; 3] = [Vec::new(), Vec::new(), Vec::new()];
        if let Ok(text) = fs::read_to_string(file) {
            if let Ok(JsonValue::Obj(pairs)) = parse(&text) {
                if let Some(JsonValue::Arr(cols)) = pairs.iter().find(|(k, _)| k == "columns").map(|(_, v)| v) {
                    for (ci, col) in cols.iter().take(3).enumerate() {
                        if let JsonValue::Arr(cards) = col {
                            for c in cards {
                                columns[ci].push(Card {
                                    id: c.get("id").and_then(|v| v.as_f64()).unwrap_or(0.0) as u64,
                                    text: c.get("text").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                                });
                            }
                        }
                    }
                }
            }
        }
        KanbanApp {
            file: file.to_string(),
            columns,
            new_text: String::new(),
            status: String::new(),
        }
    }
    fn persist(&self) {
        let cols: Vec<JsonValue> = self
            .columns
            .iter()
            .map(|col| {
                JsonValue::Arr(
                    col.iter()
                        .map(|c| {
                            JsonValue::Obj(vec![
                                ("id".into(), JsonValue::Num(c.id as f64)),
                                ("text".into(), JsonValue::Str(c.text.clone())),
                            ])
                        })
                        .collect(),
                )
            })
            .collect();
        let root = JsonValue::Obj(vec![("columns".into(), JsonValue::Arr(cols))]);
        let _ = fs::write(&self.file, root.to_pretty(0));
    }
    fn next_id(&self) -> u64 {
        self.columns
            .iter()
            .flatten()
            .map(|c| c.id)
            .max()
            .unwrap_or(0)
            + 1
    }
    fn total_cards(&self) -> usize {
        self.columns.iter().map(|c| c.len()).sum()
    }
}

enum Action {
    Move(usize, usize, i32), // kolom, indeks kartu, delta kolom
    Delete(usize, usize),
}

impl eframe::App for KanbanApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Kanban Board");
                ui.label(format!("({} kartu — {})", self.total_cards(), self.file));
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut action: Option<Action> = None;
            ui.columns(3, |cols| {
                for ci in 0..3 {
                    cols[ci].heading(TITLES[ci]);
                    if ci == 0 {
                        cols[ci].horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.new_text)
                                    .desired_width(150.0)
                                    .hint_text("Kartu baru..."),
                            );
                            if ui.button("＋ Tambah").clicked() {
                                let text = self.new_text.trim().to_string();
                                if !text.is_empty() {
                                    let id = self.next_id();
                                    self.columns[0].push(Card { id, text });
                                    self.new_text.clear();
                                    self.persist();
                                    self.status = "Kartu ditambahkan.".into();
                                }
                            }
                        });
                    }
                    let cards_snapshot = self.columns[ci].clone();
                    egui::ScrollArea::vertical()
                        .id_salt(format!("col{ci}"))
                        .show(&mut cols[ci], |ui| {
                            for (idx, card) in cards_snapshot.iter().enumerate() {
                                egui::Frame::group(ui.style()).show(ui, |ui| {
                                    ui.label(&card.text);
                                    ui.horizontal(|ui| {
                                        if ci > 0 && ui.small_button("◀").clicked() {
                                            action = Some(Action::Move(ci, idx, -1));
                                        }
                                        if ci < 2 && ui.small_button("▶").clicked() {
                                            action = Some(Action::Move(ci, idx, 1));
                                        }
                                        if ui.small_button("🗑").clicked() {
                                            action = Some(Action::Delete(ci, idx));
                                        }
                                    });
                                });
                            }
                            if cards_snapshot.is_empty() {
                                ui.label("(kosong)");
                            }
                        });
                }
            });
            if let Some(act) = action {
                match act {
                    Action::Move(ci, idx, delta) => {
                        let target = (ci as i32 + delta) as usize;
                        if idx < self.columns[ci].len() {
                            let card = self.columns[ci].remove(idx);
                            self.columns[target].push(card);
                        }
                    }
                    Action::Delete(ci, idx) => {
                        if idx < self.columns[ci].len() {
                            self.columns[ci].remove(idx);
                            self.status = "Kartu dihapus.".into();
                        }
                    }
                }
                self.persist();
            }
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file")
        .or_else(|| a.iter().find(|w| !w.starts_with('-') && w.ends_with(".json")).cloned())
        .unwrap_or_else(|| "kanban.json".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("kanban-board — papan kanban GUI (Todo/Doing/Done), tersimpan di JSON.");
        println!("  --file <path>   file data (default kanban.json)  |  --smoke untuk tes");
        return;
    }
    let app = KanbanApp::load(&file);
    if a.iter().any(|x| x == "--smoke") {
        println!(
            "smoke: {} kartu di {} (Todo {} / Doing {} / Done {})",
            app.total_cards(),
            file,
            app.columns[0].len(),
            app.columns[1].len(),
            app.columns[2].len()
        );
        return;
    }
    let _ = Path::new(&file);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1020.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Kanban Board",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
