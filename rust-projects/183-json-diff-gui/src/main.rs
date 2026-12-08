//! JSON Diff GUI — bandingkan dua dokumen JSON per jalur (path),
//! baris berubah hijau/merah/kuning. Contoh: json-diff-gui [--smoke]

use std::collections::BTreeMap;
use std::path::Path;
use tools_shared::json::{fmt_num, parse, JsonValue};
use tools_shared::{args, flag_value};

#[derive(Clone, PartialEq)]
enum Change {
    Same,
    Added,
    Removed,
    Changed,
}

fn scalar_label(v: &JsonValue) -> String {
    match v {
        JsonValue::Null => "null".to_string(),
        JsonValue::Bool(b) => b.to_string(),
        JsonValue::Num(n) => fmt_num(*n),
        JsonValue::Str(s) => format!("\"{s}\""),
        JsonValue::Arr(a) => format!("[{} item]", a.len()),
        JsonValue::Obj(o) => format!("{{{}}}", format!("{} keys", o.len())),
    }
}

fn flatten(v: &JsonValue, path: &str, out: &mut BTreeMap<String, String>) {
    match v {
        JsonValue::Obj(pairs) => {
            if pairs.is_empty() {
                out.insert(path.to_string(), "{}".into());
            }
            for (k, val) in pairs {
                let p = if path == "$" {
                    format!("$.{k}")
                } else {
                    format!("{path}.{k}")
                };
                flatten(val, &p, out);
            }
        }
        JsonValue::Arr(items) => {
            if items.is_empty() {
                out.insert(path.to_string(), "[]".into());
            }
            for (i, val) in items.iter().enumerate() {
                flatten(val, &format!("{path}[{i}]"), out);
            }
        }
        _ => {
            out.insert(path.to_string(), scalar_label(v));
        }
    }
}

fn diff_maps(a: &BTreeMap<String, String>, b: &BTreeMap<String, String>) -> Vec<(String, Change, String, String)> {
    let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
    keys.sort();
    keys.dedup();
    let mut out = Vec::new();
    for k in keys {
        let va = a.get(k).cloned();
        let vb = b.get(k).cloned();
        let (change, sa, sb) = match (va, vb) {
            (Some(x), Some(y)) => {
                if x == y {
                    (Change::Same, x, y)
                } else {
                    (Change::Changed, x, y)
                }
            }
            (Some(x), None) => (Change::Removed, x, String::new()),
            (None, Some(y)) => (Change::Added, String::new(), y),
            (None, None) => unreachable!(),
        };
        out.push((k.clone(), change, sa, sb));
    }
    out
}

fn summarize(rows: &[(String, Change, String, String)]) -> (usize, usize, usize, usize) {
    let mut counts = (0usize, 0usize, 0usize, 0usize);
    for (_, c, _, _) in rows {
        match c {
            Change::Same => counts.0 += 1,
            Change::Changed => counts.1 += 1,
            Change::Added => counts.2 += 1,
            Change::Removed => counts.3 += 1,
        }
    }
    counts
}

struct JsonDiffApp {
    path_a: String,
    path_b: String,
    text_a: String,
    text_b: String,
    rows: Vec<(String, Change, String, String)>,
    only_changed: bool,
    status: String,
}

impl JsonDiffApp {
    fn load_file(&mut self, which_ab: bool) {
        let path = if which_ab { &self.path_a } else { &self.path_b };
        match std::fs::read_to_string(path.trim()) {
            Ok(text) => {
                if which_ab {
                    self.text_a = text;
                } else {
                    self.text_b = text;
                }
                self.status = format!("Dimuat: {path}");
                self.compute();
            }
            Err(e) => self.status = format!("Gagal membaca {}: {e}", path.trim()),
        }
    }
    fn compute(&mut self) {
        let pa = parse(&self.text_a);
        let pb = parse(&self.text_b);
        match (pa, pb) {
            (Ok(va), Ok(vb)) => {
                let mut ma = BTreeMap::new();
                let mut mb = BTreeMap::new();
                flatten(&va, "$", &mut ma);
                flatten(&vb, "$", &mut mb);
                self.rows = diff_maps(&ma, &mb);
                let (same, changed, added, removed) = summarize(&self.rows);
                self.status = format!(
                    "Sama {same} · berubah {changed} · baru {added} · hilang {removed}"
                );
            }
            (Err(e), _) => self.status = format!("JSON A tidak valid: {e}"),
            (_, Err(e)) => self.status = format!("JSON B tidak valid: {e}"),
        }
    }
}

impl eframe::App for JsonDiffApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("inputs").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("JSON Diff");
                ui.checkbox(&mut self.only_changed, "Hanya yang berubah");
                if ui.button("🔍 Bandingkan").clicked() {
                    self.compute();
                }
            });
            ui.horizontal(|ui| {
                ui.label("File A:");
                ui.add(egui::TextEdit::singleline(&mut self.path_a).desired_width(300.0));
                if ui.button("Muat A").clicked() {
                    self.load_file(true);
                }
                ui.label("File B:");
                ui.add(egui::TextEdit::singleline(&mut self.path_b).desired_width(300.0));
                if ui.button("Muat B").clicked() {
                    self.load_file(false);
                }
            });
            ui.label(&self.status);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("JSON A").strong());
                    ui.add(egui::TextEdit::multiline(&mut self.text_a).desired_width(ui.available_width() / 2.0 - 8.0).desired_rows(5).font(egui::FontId::monospace(13.0)));
                });
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("JSON B").strong());
                    ui.add(egui::TextEdit::multiline(&mut self.text_b).desired_width(ui.available_width() / 2.0 - 8.0).desired_rows(5).font(egui::FontId::monospace(13.0)));
                });
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("diff").striped(true).show(ui, |ui| {
                    for h in ["Path", "Nilai A", "Nilai B", "Status"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for (path, change, sa, sb) in self.rows.clone() {
                        if self.only_changed && change == Change::Same {
                            continue;
                        }
                        let (label, col) = match change {
                            Change::Same => ("sama", egui::Color32::GRAY),
                            Change::Changed => ("berubah", egui::Color32::from_rgb(240, 180, 80)),
                            Change::Added => ("baru (B)", egui::Color32::GREEN),
                            Change::Removed => ("hilang (A)", egui::Color32::RED),
                        };
                        ui.label(egui::RichText::new(path).monospace());
                        ui.label(egui::RichText::new(sa).monospace());
                        ui.label(egui::RichText::new(sb).monospace());
                        ui.label(egui::RichText::new(label).color(col).strong());
                        ui.end_row();
                    }
                });
                if self.rows.is_empty() {
                    ui.label("Tempel / muat dua JSON lalu klik Bandingkan.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let path_a = flag_value(&a, "--a").unwrap_or_else(|| "a.json".into());
    let path_b = flag_value(&a, "--b").unwrap_or_else(|| "b.json".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("json-diff-gui [--a fileA.json] [--b fileB.json] — diff JSON per path. --smoke untuk tes diff.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let va = parse("{\"nama\":\"A\",\"umur\":30,\"tags\":[\"x\"],\"hilang\":true}").unwrap();
        let vb = parse("{\"nama\":\"A\",\"umur\":31,\"tags\":[\"x\",\"y\"],\"baru\":1}").unwrap();
        let mut ma = BTreeMap::new();
        let mut mb = BTreeMap::new();
        flatten(&va, "$", &mut ma);
        flatten(&vb, "$", &mut mb);
        let rows = diff_maps(&ma, &mb);
        let (same, changed, added, removed) = summarize(&rows);
        println!("smoke: sama {same} berubah {changed} baru {added} hilang {removed}");
        for (p, c, sa, sb) in rows.iter().filter(|r| r.1 != Change::Same).take(6) {
            println!("  {} {:?}: {sa} -> {sb}", p, match c { Change::Changed => "berubah", Change::Added => "baru", Change::Removed => "hilang", Change::Same => "sama" });
        }
        return;
    }
    let mut app = JsonDiffApp {
        path_a: path_a.clone(),
        path_b: path_b.clone(),
        text_a: String::new(),
        text_b: String::new(),
        rows: Vec::new(),
        only_changed: false,
        status: String::new(),
    };
    if Path::new(&path_a).exists() {
        app.load_file(true);
    }
    if Path::new(&path_b).exists() {
        app.load_file(false);
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1180.0, 760.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("JSON Diff", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diff_counts() {
        let va = parse("{\"a\":1,\"b\":2}").unwrap();
        let vb = parse("{\"a\":1,\"b\":3,\"c\":4}").unwrap();
        let (mut ma, mut mb) = (BTreeMap::new(), BTreeMap::new());
        flatten(&va, "$", &mut ma);
        flatten(&vb, "$", &mut mb);
        let rows = diff_maps(&ma, &mb);
        assert_eq!(summarize(&rows), (1, 1, 1, 0));
    }
}
