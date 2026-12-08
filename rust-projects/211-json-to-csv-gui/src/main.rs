//! JSON to CSV GUI — ubah array objek JSON (atau satu objek) menjadi CSV,
//! header = gabungan semua kunci. Contoh: json-to-csv-gui [--smoke]

use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, has_flag};

fn cell_label(v: &JsonValue) -> String {
    match v {
        JsonValue::Null => String::new(),
        JsonValue::Bool(b) => b.to_string(),
        JsonValue::Num(n) => tools_shared::json::fmt_num(*n),
        JsonValue::Str(s) => s.clone(),
        JsonValue::Arr(_) | JsonValue::Obj(_) => v.to_compact(),
    }
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn json_to_csv(text: &str) -> Result<(Vec<String>, String), String> {
    let v = parse(text).map_err(|e| format!("JSON tidak valid: {e}"))?;
    let rows: Vec<&Vec<(String, JsonValue)>> = match &v {
        JsonValue::Arr(items) => {
            let mut out: Vec<&Vec<(String, JsonValue)>> = Vec::new();
            for it in items {
                match it {
                    JsonValue::Obj(pairs) => out.push(pairs),
                    _ => return Err("semua elemen array harus berupa objek JSON".into()),
                }
            }
            if out.is_empty() {
                return Err("array kosong".into());
            }
            out
        }
        JsonValue::Obj(pairs) => vec![pairs],
        _ => return Err("JSON harus berupa array objek atau satu objek".into()),
    };
    let mut headers: Vec<String> = Vec::new();
    for pairs in &rows {
        for (k, _) in pairs.iter() {
            if !headers.contains(k) {
                headers.push(k.clone());
            }
        }
    }
    let mut csv = String::new();
    csv.push_str(&headers.iter().map(|h| csv_escape(h)).collect::<Vec<_>>().join(","));
    csv.push('\n');
    for pairs in &rows {
        let cells: Vec<String> = headers
            .iter()
            .map(|h| {
                let val = pairs.iter().find(|(k, _)| k == h).map(|(_, v)| cell_label(v)).unwrap_or_default();
                csv_escape(&val)
            })
            .collect();
        csv.push_str(&cells.join(","));
        csv.push('\n');
    }
    Ok((headers, csv))
}

struct JsonCsvApp {
    input: String,
    output: String,
    save_path: String,
    status: String,
}

impl JsonCsvApp {
    fn convert(&mut self) {
        match json_to_csv(&self.input) {
            Ok((headers, csv)) => {
                let n = csv.lines().count().saturating_sub(1);
                self.output = csv;
                self.status = format!("{} baris data, kolom: {}", n, headers.join(", "));
            }
            Err(e) => {
                self.output.clear();
                self.status = e;
            }
        }
    }
    fn save(&mut self) {
        match std::fs::write(self.save_path.trim(), &self.output) {
            Ok(()) => self.status = format!("CSV disimpan ke {}", self.save_path.trim()),
            Err(e) => self.status = format!("Gagal menyimpan: {e}"),
        }
    }
}

impl eframe::App for JsonCsvApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("JSON → CSV");
                if ui.button("Contoh").clicked() {
                    self.input = "[{\"nama\":\"Budi\",\"kota\":\"Jakarta\",\"skor\":90},{\"nama\":\"Sari\",\"skor\":85,\"aktif\":true}]".into();
                }
                if ui.button("🔄 Konversi").clicked() {
                    self.convert();
                }
                ui.add(egui::TextEdit::singleline(&mut self.save_path).desired_width(180.0).hint_text("hasil.csv"));
                if ui.button("💾 Simpan CSV").clicked() {
                    self.save();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Input JSON (array objek)").strong());
                    ui.add(egui::TextEdit::multiline(&mut self.input).desired_width(ui.available_width() / 2.0 - 8.0).desired_rows(24).font(egui::FontId::monospace(13.0)));
                });
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Output CSV").strong());
                    ui.add(egui::TextEdit::multiline(&mut self.output).desired_width(ui.available_width() - 8.0).desired_rows(24).font(egui::FontId::monospace(13.0)));
                });
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("json-to-csv-gui — ubah array objek JSON menjadi CSV. --smoke tes konversi.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let sample = "[{\"nama\":\"Budi\",\"kota\":\"Jakarta, ID\",\"skor\":90},{\"nama\":\"Sari\",\"skor\":85}]";
        match json_to_csv(sample) {
            Ok((headers, csv)) => {
                println!("smoke: kolom {:?}, {} baris data", headers, csv.lines().count().saturating_sub(1));
                for line in csv.lines() {
                    println!("  {line}");
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let app = JsonCsvApp {
        input: "[{\"nama\":\"Budi\",\"kota\":\"Jakarta\",\"skor\":90}]".into(),
        output: String::new(),
        save_path: "hasil.csv".into(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1140.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("JSON to CSV", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_and_headers() {
        let (headers, csv) = json_to_csv("[{\"a\":\"x,y\",\"b\":1},{\"a\":\"z\"}]").unwrap();
        assert_eq!(headers, vec!["a".to_string(), "b".to_string()]);
        assert!(csv.contains("\"x,y\",1"));
        assert!(csv.trim_end().ends_with("z,"));
    }
}
