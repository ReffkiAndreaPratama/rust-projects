//! SQL Playground GUI — SQLite in-memory dengan data contoh siap query.
//! Tulis SELECT/INSERT/UPDATE/DELETE bebas; hasil SELECT ditampilkan sebagai tabel.
//! Data contoh: tabel produk & penjualan. Contoh: sql-playground-gui [--smoke]

use rusqlite::types::Value;
use rusqlite::Connection;
use tools_shared::{args, has_flag};

const SEED_SQL: &str = "
CREATE TABLE produk (id INTEGER PRIMARY KEY, nama TEXT NOT NULL, harga INTEGER NOT NULL, stok INTEGER NOT NULL);
INSERT INTO produk VALUES (1,'Kopi Robusta 1kg',85000,24),(2,'Teh Melati 500g',32000,57),(3,'Gula Pasir 1kg',17500,120),(4,'Susu UHT 1L',21000,0),(5,'Cokelat Bubuk 250g',45000,13);
CREATE TABLE penjualan (id INTEGER PRIMARY KEY, produk_id INTEGER NOT NULL, jumlah INTEGER NOT NULL, tanggal TEXT NOT NULL);
INSERT INTO penjualan VALUES (1,1,3,'2026-11-01'),(2,3,10,'2026-11-01'),(3,1,2,'2026-11-02'),(4,5,4,'2026-11-03'),(5,2,6,'2026-11-03'),(6,1,5,'2026-11-04');
";

fn seed() -> Result<Connection, String> {
    let conn = Connection::open_in_memory().map_err(|e| format!("gagal buka SQLite in-memory: {e}"))?;
    conn.execute_batch(SEED_SQL)
        .map_err(|e| format!("seed data contoh gagal: {e}"))?;
    Ok(conn)
}

fn list_tables(conn: &Connection) -> Vec<String> {
    let mut stmt = match conn.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name") {
        Ok(s) => s,
        Err(_) => return Vec::new(),
    };
    let rows = stmt.query_map([], |r| r.get::<_, String>(0));
    match rows {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(_) => Vec::new(),
    }
}

fn value_label(v: &Value) -> String {
    match v {
        Value::Null => "NULL".to_string(),
        Value::Integer(i) => i.to_string(),
        Value::Real(f) => format!("{f}"),
        Value::Text(s) => s.clone(),
        Value::Blob(b) => format!("<blob {} byte>", b.len()),
    }
}

fn run_select(conn: &Connection, sql: &str) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let mut stmt = conn.prepare(sql).map_err(|e| format!("query tidak valid: {e}"))?;
    let cols: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
    let rows = stmt
        .query_map([], |row| {
            let mut out: Vec<String> = Vec::new();
            for i in 0..row.as_ref().column_count() {
                let v: Value = row.get(i).unwrap_or(Value::Null);
                out.push(value_label(&v));
            }
            Ok(out)
        })
        .map_err(|e| format!("eksekusi query gagal: {e}"))?;
    let mut result: Vec<Vec<String>> = Vec::new();
    for r in rows {
        result.push(r.map_err(|e| format!("baca baris gagal: {e}"))?);
    }
    Ok((cols, result))
}

fn is_readonly_query(sql: &str) -> bool {
    let first = sql.trim().to_ascii_uppercase();
    first.starts_with("SELECT") || first.starts_with("WITH") || first.starts_with("PRAGMA") || first.starts_with("EXPLAIN")
}

struct SqlApp {
    conn: Connection,
    query: String,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
    tables: Vec<String>,
    status: String,
}

impl SqlApp {
    fn new() -> Self {
        let conn = seed().expect("seed SQLite harus berhasil");
        let mut app = SqlApp {
            conn,
            query: "SELECT p.nama, p.harga, COALESCE(SUM(j.jumlah),0) AS terjual\nFROM produk p\nLEFT JOIN penjualan j ON j.produk_id = p.id\nGROUP BY p.id\nORDER BY terjual DESC;".into(),
            columns: Vec::new(),
            rows: Vec::new(),
            tables: Vec::new(),
            status: String::new(),
        };
        app.tables = list_tables(&app.conn);
        app.run();
        app
    }
    fn run(&mut self) {
        if is_readonly_query(&self.query) {
            match run_select(&self.conn, &self.query) {
                Ok((cols, rows)) => {
                    self.status = format!("Hasil: {} baris.", rows.len());
                    self.columns = cols;
                    self.rows = rows;
                }
                Err(e) => {
                    self.columns.clear();
                    self.rows.clear();
                    self.status = e;
                }
            }
        } else {
            match self.conn.execute_batch(&self.query) {
                Ok(()) => {
                    self.columns.clear();
                    self.rows.clear();
                    self.tables = list_tables(&self.conn);
                    self.status = "Perubahan diterapkan ke database in-memory. Klik Segarkan tabel bila perlu.".into();
                }
                Err(e) => self.status = format!("Eksekusi gagal: {e}"),
            }
        }
    }
    fn reset(&mut self) {
        match seed() {
            Ok(c) => {
                self.conn = c;
                self.tables = list_tables(&self.conn);
                self.run();
                self.status = "Database contoh direset.".into();
            }
            Err(e) => self.status = e,
        }
    }
}

impl eframe::App for SqlApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("query").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("SQL Playground (SQLite in-memory)");
                if ui.button("▶ Jalankan").clicked() {
                    self.run();
                }
                if ui.button("↺ Reset data contoh").clicked() {
                    self.reset();
                }
            });
            ui.add(
                egui::TextEdit::multiline(&mut self.query)
                    .desired_width(ui.available_width())
                    .desired_rows(5)
                    .font(egui::FontId::monospace(14.0)),
            );
            ui.label(&self.status);
        });
        egui::SidePanel::left("tables").default_width(190.0).show(ctx, |ui| {
            ui.heading("Tabel");
            for t in self.tables.clone() {
                if ui.button(format!("{t}")).clicked() {
                    self.query = format!("SELECT * FROM \"{t}\" LIMIT 50;");
                    self.run();
                }
            }
            ui.separator();
            ui.label("Data contoh reset tiap aplikasi dibuka (in-memory).");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if self.columns.is_empty() {
                    ui.label("Tidak ada hasil tabel. Jalankan query SELECT untuk melihat hasil di sini.");
                    return;
                }
                egui::Grid::new("results").striped(true).show(ui, |ui| {
                    for c in self.columns.clone() {
                        ui.label(egui::RichText::new(c).strong().monospace());
                    }
                    ui.end_row();
                    for row in self.rows.clone() {
                        for cell in row {
                            ui.label(egui::RichText::new(cell).monospace());
                        }
                        ui.end_row();
                    }
                });
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("sql-playground-gui — SQLite in-memory + data contoh, tulis SQL bebas. --smoke untuk tes query.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match seed() {
            Ok(conn) => {
                let tables = list_tables(&conn);
                println!("smoke: tabel seed = {:?}", tables);
                match run_select(&conn, "SELECT COUNT(*) AS n FROM penjualan WHERE tanggal >= '2026-11-03'") {
                    Ok((cols, rows)) => println!("smoke: {} -> {:?}", cols.join(","), rows.first().cloned().unwrap_or_default()),
                    Err(e) => println!("smoke: query gagal: {e}"),
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let app = SqlApp::new();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1080.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("SQL Playground", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_and_query() {
        let conn = seed().unwrap();
        assert_eq!(list_tables(&conn).len(), 2);
        let (_, rows) = run_select(&conn, "SELECT COUNT(*) FROM produk").unwrap();
        assert_eq!(rows[0][0], "5");
    }
}
