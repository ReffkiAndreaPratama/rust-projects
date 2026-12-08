//! CSV Viewer GUI — tabel spreadsheet: muat, saring, urutkan per kolom.
//! Terinspirasi Modern CSV / spreadsheet viewer. Contoh: csv-viewer [data.csv]

use std::fs;
use tools_shared::{args, parse_csv};

struct CsvApp {
    path: String,
    header: Vec<String>,
    rows: Vec<Vec<String>>,
    filter: String,
    sort_col: Option<usize>,
    sort_asc: bool,
    status: String,
}

impl CsvApp {
    fn load(&mut self) {
        match fs::read_to_string(&self.path) {
            Ok(text) => {
                let all = parse_csv(&text);
                if all.is_empty() {
                    self.header.clear();
                    self.rows.clear();
                    self.status = "File kosong.".into();
                } else {
                    self.header = all[0].clone();
                    self.rows = all[1..].to_vec();
                    self.status = format!("{} baris, {} kolom", self.rows.len(), self.header.len());
                }
            }
            Err(e) => self.status = format!("Gagal membaca: {e}"),
        }
    }
    fn visible_indices(&self) -> Vec<usize> {
        let f = self.filter.to_ascii_lowercase();
        let mut idx: Vec<usize> = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, r)| f.is_empty() || r.iter().any(|c| c.to_ascii_lowercase().contains(&f)))
            .map(|(i, _)| i)
            .collect();
        if let Some(col) = self.sort_col {
            let rows = &self.rows;
            idx.sort_by(|&a, &b| {
                let (va, vb) = (
                    rows[a].get(col).cloned().unwrap_or_default(),
                    rows[b].get(col).cloned().unwrap_or_default(),
                );
                let ord = match (va.trim().parse::<f64>(), vb.trim().parse::<f64>()) {
                    (Ok(x), Ok(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
                    _ => va.cmp(&vb),
                };
                if self.sort_asc { ord } else { ord.reverse() }
            });
        }
        idx
    }
}

impl eframe::App for CsvApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(320.0).hint_text("data.csv"));
                if ui.button("Muat").clicked() {
                    self.load();
                }
                ui.label("Saring:");
                ui.add(egui::TextEdit::singleline(&mut self.filter).desired_width(160.0));
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.header.is_empty() {
                ui.label("Muat file CSV untuk melihat tabelnya.");
                return;
            }
            let indices = self.visible_indices();
            let ncols = self.header.len().max(1);
            let mut builder = egui_extras::TableBuilder::new(ui);
            for _ in 0..ncols {
                builder = builder.column(egui_extras::Column::initial(120.0).resizable(true));
            }
            builder
                .header(28.0, |mut header| {
                    for (ci, h) in self.header.iter().enumerate() {
                        let arrow = match self.sort_col {
                            Some(c) if c == ci => {
                                if self.sort_asc { " ▲" } else { " ▼" }
                            }
                            _ => "",
                        };
                        header.col(|ui| {
                            button_header(ui, &format!("{h}{arrow}"));
                        });
                        // klik header -> toggle sort (dicek lewat tombol di dalam col di atas tidak
                        // mengembalikan nilai; sebagai gantinya cek di bawah via pointer tidak tersedia,
                        // jadi sort diatur lewat baris kontrol di bawah tabel)
                    }
                })
                .body(|body| {
                    body.rows(24.0, indices.len(), |mut row| {
                    let ridx = indices[row.index() as usize];
                    for ci in 0..ncols {
                        let cell = self
                            .rows
                            .get(ridx)
                            .and_then(|r| r.get(ci))
                            .cloned()
                            .unwrap_or_default();
                        row.col(|ui| {
                            ui.label(cell);
                        });
                    }
                    });
                });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Urutkan kolom (0-based):");
                for ci in 0..self.header.len() {
                    if ui.button(format!("{}:{}", ci, self.header[ci])).clicked() {
                        if self.sort_col == Some(ci) {
                            self.sort_asc = !self.sort_asc;
                        } else {
                            self.sort_col = Some(ci);
                            self.sort_asc = true;
                        }
                    }
                }
            });
        });
    }
}

fn button_header(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).strong());
}

fn main() {
    let a = args();
    let path_arg = a.iter().find(|w| !w.starts_with('-')).cloned();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("csv-viewer [data.csv] — viewer tabel CSV GUI (filter + sortir). --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let path = path_arg.unwrap_or_else(|| "data.csv".into());
        match fs::read_to_string(&path) {
            Ok(t) => {
                let rows = parse_csv(&t);
                println!(
                    "smoke: {} baris x {} kolom dari {path}",
                    rows.len().saturating_sub(1),
                    rows.first().map(|r| r.len()).unwrap_or(0)
                );
            }
            Err(e) => println!("smoke: gagal membaca {path}: {e}"),
        }
        return;
    }
    let mut app = CsvApp {
        path: path_arg.unwrap_or_else(|| "data.csv".into()),
        header: Vec::new(),
        rows: Vec::new(),
        filter: String::new(),
        sort_col: None,
        sort_asc: true,
        status: String::new(),
    };
    app.load();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([940.0, 620.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "CSV Viewer",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
