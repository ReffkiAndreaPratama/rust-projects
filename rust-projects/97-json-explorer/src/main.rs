//! JSON Explorer GUI — pohon JSON interaktif: expand/collapse, pencarian path.
//! Terinspirasi JSON Crack / jq viewer. Contoh: json-explorer [file.json]

use std::fs;
use tools_shared::json::{parse, JsonValue};
use tools_shared::args;

fn display_scalar(v: &JsonValue) -> String {
    match v {
        JsonValue::Str(s) => format!("\"{s}\""),
        other => other.to_compact(),
    }
}

fn subtree_contains(v: &JsonValue, needle: &str) -> bool {
    match v {
        JsonValue::Obj(pairs) => pairs.iter().any(|(k, val)| {
            k.to_ascii_lowercase().contains(needle) || subtree_contains(val, needle)
        }),
        JsonValue::Arr(items) => items.iter().any(|item| subtree_contains(item, needle)),
        JsonValue::Str(s) => s.to_ascii_lowercase().contains(needle),
        other => other.to_compact().to_ascii_lowercase().contains(needle),
    }
}

fn render_node(ui: &mut egui::Ui, label: &str, value: &JsonValue, path: &str, search: &str) {
    let needle = search.to_ascii_lowercase();
    if !needle.is_empty()
        && !path.to_ascii_lowercase().contains(&needle)
        && !subtree_contains(value, &needle)
    {
        return;
    }
    match value {
        JsonValue::Obj(pairs) => {
            let header = format!("{label}: object ({} kunci)", pairs.len());
            egui::CollapsingHeader::new(header)
                .id_salt(path.to_string())
                .default_open(path.is_empty())
                .show(ui, |ui| {
                    for (k, val) in pairs {
                        let child_path = if path.is_empty() {
                            k.clone()
                        } else {
                            format!("{path}.{k}")
                        };
                        render_node(ui, k, val, &child_path, search);
                    }
                });
        }
        JsonValue::Arr(items) => {
            let header = format!("{label}: array [{}]", items.len());
            egui::CollapsingHeader::new(header)
                .id_salt(path.to_string())
                .default_open(path.is_empty())
                .show(ui, |ui| {
                    for (i, item) in items.iter().enumerate() {
                        let child_path = if path.is_empty() {
                            format!("{i}")
                        } else {
                            format!("{path}.{i}")
                        };
                        render_node(ui, &i.to_string(), item, &child_path, search);
                    }
                });
        }
        JsonValue::Str(s) => {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("{label}:")).strong());
                ui.label(format!("\"{s}\"  (string)"));
            });
        }
        other => {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("{label}:")).strong());
                ui.label(format!("{}  ({})", display_scalar(other), other.type_name()));
            });
        }
    }
}

struct JsonApp {
    path: String,
    root: Option<JsonValue>,
    search: String,
    status: String,
}

impl JsonApp {
    fn load(&mut self) {
        match fs::read_to_string(&self.path) {
            Ok(text) => match parse(&text) {
                Ok(v) => {
                    self.status = format!("Dimuat: {} ({})", self.path, v.type_name());
                    self.root = Some(v);
                }
                Err(e) => self.status = format!("JSON tidak valid: {e}"),
            },
            Err(e) => self.status = format!("Gagal membaca file: {e}"),
        }
    }
}

impl eframe::App for JsonApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(340.0).hint_text("data.json"));
                if ui.button("Muat").clicked() {
                    self.load();
                }
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(180.0).hint_text("kunci / nilai"));
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                match &self.root {
                    Some(root) => {
                        let root = root.clone();
                        render_node(ui, "$", &root, "", &self.search.clone());
                    }
                    None => {
                        ui.label("Muat file JSON untuk menjelajahi pohonnya di sini.");
                    }
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let path_arg = a.iter().find(|w| !w.starts_with('-')).cloned();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("json-explorer [file.json] — penjelajah pohon JSON GUI. --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let sample = path_arg
            .as_deref()
            .and_then(|p| fs::read_to_string(p).ok())
            .unwrap_or_else(|| "{\"contoh\":[1,2,3]}".to_string());
        match parse(&sample) {
            Ok(v) => println!("smoke: JSON ter-parse, akar bertipe {}", v.type_name()),
            Err(e) => println!("smoke: parse gagal: {e}"),
        }
        return;
    }
    let mut app = JsonApp {
        path: path_arg.unwrap_or_else(|| "data.json".into()),
        root: None,
        search: String::new(),
        status: String::new(),
    };
    app.load();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([820.0, 620.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "JSON Explorer",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
