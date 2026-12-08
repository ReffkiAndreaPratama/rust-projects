//! SQLite Browser GUI — jelajahi tabel SQLite asli dan jalankan query SQL.
//! Contoh: sqlite-browser-gui [file.db] [--smoke]

use rusqlite::{params, Connection};
use std::path::Path;
use tools_shared::args;

fn value_text(v: &rusqlite::types::Value) -> String {
    match v {
        rusqlite::types::Value::Null => "NULL".into(),
        rusqlite::types::Value::Integer(i) => i.to_string(),
        rusqlite::types::Value::Real(r) => format!("{r}"),
        rusqlite::types::Value::Text(s) => s.clone(),
        rusqlite::types::Value::Blob(b) => format!("<blob {} B>", b.len()),
    }
}

fn list_tables(conn: &Connection) -> Vec<String> {
    let Ok(mut stmt) = conn.prepare(
        "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
    ) else {
        return Vec::new();
    };
    let Ok(mut rows) = stmt.query([]) else { return Vec::new() };
    let mut out = Vec::new();
    while let Ok(Some(row)) = rows.next() {
        if let Ok(name) = row.get::<_, String>(0) {
            out.push(name);
        }
    }
    out
}

struct SqlApp {
    path: String,
    conn: Option<Connection>,
    tables: Vec<String>,
    selected_table: Option<String>,
    query: String,
    cols: Vec<String>,
    rows: Vec<Vec<String>>,
    status: String,
}

impl SqlApp {
    fn open(&mut self) {
        if !Path::new(&self.path).exists() {
            self.status = format!("File tidak ditemukan: {}", self.path);
            self.conn = None;
            return;
        }
        match Connection::open(&self.path) {
            Ok(conn) => {
                self.tables = list_tables(&conn);
                self.conn = Some(conn);
                if let Some(first) = self.tables.first().cloned() {
                    self.selected_table = Some(first.clone());
                    self.query = format!("SELECT * FROM \"{first}\" LIMIT 100");
                    self.run_query();
                } else {
                    self.status = "Database terbuka, belum ada tabel pengguna.".into();
                }
            }
            Err(e) => self.status = format!("Gagal membuka database: {e}"),
        }
    }
    fn run_query(&mut self) {
        let Some(conn) = &self.conn else {
            self.status = "Buka database dulu.".into();
            return;
        };
        let sql = self.query.trim().to_string();
        if sql.is_empty() {
            return;
        }
        let first_word = sql
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_uppercase();
        let select_like = matches!(first_word.as_str(), "SELECT" | "WITH" | "PRAGMA");
        if select_like {
            match conn.prepare(&sql) {
                Ok(mut stmt) => {
                    self.cols = stmt.column_names().iter().map(|s| s.to_string()).collect();
                    match stmt.query([]) {
                        Ok(mut rows) => {
                            let mut out: Vec<Vec<String>> = Vec::new();
                            while let Ok(Some(row)) = rows.next() {
                                let vals: Vec<String> = (0..self.cols.len())
                                    .map(|i| {
                                        row.get::<_, rusqlite::types::Value>(i)
                                            .map(|v| value_text(&v))
                                            .unwrap_or_default()
                                    })
                                    .collect();
                                out.push(vals);
                            }
                            self.rows = out;
                            self.status = format!("{} baris hasil.", self.rows.len());
                        }
                        Err(e) => self.status = format!("Query gagal: {e}"),
                    }
                }
                Err(e) => self.status = format!("Query gagal: {e}"),
            }
        } else {
            match conn.execute(&sql, params![]) {
                Ok(n) => {
                    self.status = format!("Pernyataan berhasil, {n} baris terpengaruh.");
                    // segarkan daftar tabel setelah DDL
                    self.tables = list_tables(conn);
                    self.cols.clear();
                    self.rows.clear();
                }
                Err(e) => self.status = format!("Pernyataan gagal: {e}"),
            }
        }
    }
}

impl eframe::App for SqlApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(360.0).hint_text("data.db"));
                if ui.button("Buka").clicked() {
                    self.open();
                }
            });
            ui.label(&self.status);
        });
        egui::SidePanel::left("tables").default_width(220.0).show(ctx, |ui| {
            ui.heading("Tabel");
            let mut clicked: Option<String> = None;
            for t in self.tables.clone() {
                if ui.selectable_label(self.selected_table.as_deref() == Some(t.as_str()), &t).clicked() {
                    clicked = Some(t);
                }
            }
            if self.tables.is_empty() {
                ui.label("Tidak ada tabel.");
            }
            if let Some(t) = clicked {
                self.selected_table = Some(t.clone());
                self.query = format!("SELECT * FROM \"{t}\" LIMIT 100");
                self.run_query();
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label("Query SQL:");
            ui.add(
                egui::TextEdit::multiline(&mut self.query)
                    .desired_width(f32::INFINITY)
                    .desired_rows(3)
                    .font(egui::FontId::monospace(13.0)),
            );
            if ui.button("▶ Jalankan").clicked() {
                self.run_query();
            }
            ui.separator();
            egui::ScrollArea::both().show(ui, |ui| {
                egui::Grid::new("results").striped(true).show(ui, |ui| {
                    for c in &self.cols {
                        ui.label(egui::RichText::new(c).strong());
                    }
                    if !self.cols.is_empty() {
                        ui.end_row();
                    }
                    for row in &self.rows {
                        for cell in row {
                            ui.label(cell);
                        }
                        ui.end_row();
                    }
                });
                if self.rows.is_empty() && !self.cols.is_empty() {
                    ui.label("(tidak ada baris)");
                }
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
        .unwrap_or_else(|| "data.db".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("sqlite-browser-gui [file.db] — browser SQLite GUI (tabel + editor query). --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match Connection::open(&path) {
            Ok(conn) => {
                let tables = list_tables(&conn);
                println!("smoke: {path} — {} tabel: {}", tables.len(), tables.join(", "));
            }
            Err(e) => println!("smoke: gagal membuka {path}: {e}"),
        }
        return;
    }
    let mut app = SqlApp {
        path,
        conn: None,
        tables: Vec::new(),
        selected_table: None,
        query: String::from("SELECT name FROM sqlite_master WHERE type='table';"),
        cols: Vec::new(),
        rows: Vec::new(),
        status: String::new(),
    };
    app.open();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "SQLite Browser",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
