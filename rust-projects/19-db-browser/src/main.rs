//! DB Browser v2 — SQLite asli dari terminal (rusqlite bundled).
//! Contoh: db-browser tables ./data
//!         db-browser tables ./data/app.db
//!         db-browser create-table ./data/app.db produk "nama TEXT, harga INTEGER"
//!         db-browser insert ./data/app.db --table produk --set nama=Buku,harga=15000
//!         db-browser schema ./data/app.db --table produk
//!         db-browser select ./data/app.db --table produk --where kota=Jakarta --limit 5
//!         db-browser export ./data/app.db produk.json [--table produk]

use rusqlite::{params, Connection};
use std::fs;
use std::path::{Path, PathBuf};
use tools_shared::json::JsonValue;
use tools_shared::{args, flag_value, has_flag};

fn valid_ident(s: &str) -> bool {
    !s.is_empty()
        && s.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false)
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn quote_ident(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

fn open_db(path: &str) -> Option<Connection> {
    match Connection::open(path) {
        Ok(c) => Some(c),
        Err(e) => {
            println!("Gagal membuka database {path}: {e}");
            None
        }
    }
}

fn list_tables(conn: &Connection) -> Vec<String> {
    let mut stmt = match conn.prepare(
        "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
    ) {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    let rows = stmt.query_map([], |row| row.get::<_, String>(0));
    match rows {
        Ok(mut rows) => {
            let mut out = Vec::new();
            while let Ok(Some(name)) = rows.next().transpose() {
                out.push(name);
            }
            out
        }
        Err(_) => vec![],
    }
}

fn columns(conn: &Connection, table: &str) -> Vec<(String, String)> {
    let mut stmt = match conn.prepare("SELECT name, type FROM pragma_table_info(?1)") {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    let rows = stmt.query_map(params![table], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    });
    match rows {
        Ok(mut rows) => {
            let mut out = Vec::new();
            while let Ok(Some((n, t))) = rows.next().transpose() {
                out.push((n, t));
            }
            out
        }
        Err(_) => vec![],
    }
}

fn value_to_json(v: &rusqlite::types::Value) -> JsonValue {
    match v {
        rusqlite::types::Value::Null => JsonValue::Null,
        rusqlite::types::Value::Integer(i) => JsonValue::Num(*i as f64),
        rusqlite::types::Value::Real(r) => JsonValue::Num(*r),
        rusqlite::types::Value::Text(s) => JsonValue::Str(s.clone()),
        rusqlite::types::Value::Blob(b) => JsonValue::Str(format!("<blob {} byte>", b.len())),
    }
}

fn value_to_string(v: &rusqlite::types::Value) -> String {
    match value_to_json(v) {
        JsonValue::Null => "NULL".into(),
        JsonValue::Str(s) => s,
        JsonValue::Num(n) => {
            if n == n.trunc() && n.abs() < 9e15 {
                format!("{}", n as i64)
            } else {
                format!("{n}")
            }
        }
        other => other.to_compact(),
    }
}

fn table_arg(a: &[String], start: usize) -> Option<String> {
    flag_value(a, "--table").or_else(|| {
        a.get(start)
            .filter(|w| !w.starts_with('-'))
            .cloned()
    })
}

fn main() {
    let a = args();
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("");
    if has_flag(&a, "--help") || cmd == "help" {
        println!("db-browser — SQLite dari terminal");
        println!("  db-browser tables [folder|file.db]                 daftar database / tabel");
        println!("  db-browser create-table <db> \"nama TEXT, harga INTEGER\"   buat tabel");
        println!("  db-browser insert <db> --table T --set k=v,k2=v2  tambah baris");
        println!("  db-browser schema <db> --table T                  kolom & tipe");
        println!("  db-browser select <db> --table T [--where k=v] [--order k] [--limit n]");
        println!("  db-browser export <db> <out.json> [--table T]     ekspor JSON");
        return;
    }

    match cmd {
        "tables" => {
            let target = a.get(1).cloned().unwrap_or_else(|| ".".into());
            let p = Path::new(&target);
            if p.is_file() {
                let Some(conn) = open_db(&target) else { return };
                let tables = list_tables(&conn);
                if tables.is_empty() {
                    println!("{target}: belum ada tabel.");
                }
                for t in tables {
                    let cols = columns(&conn, &t);
                    println!("  {t} ({} kolom)", cols.len());
                }
            } else {
                let mut names: Vec<String> = match fs::read_dir(&target) {
                    Ok(rd) => rd
                        .flatten()
                        .map(|e| e.path())
                        .filter(|p| {
                            p.extension()
                                .and_then(|e| e.to_str())
                                .map(|e| matches!(e, "db" | "sqlite" | "sqlite3"))
                                .unwrap_or(false)
                        })
                        .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                        .collect(),
                    Err(e) => {
                        println!("Tidak bisa membaca folder {target}: {e}");
                        return;
                    }
                };
                names.sort();
                if names.is_empty() {
                    println!("Tidak ada file database (.db/.sqlite) di {target}.");
                }
                for n in names {
                    println!("  {n}");
                }
            }
        }
        "create-table" => {
            let (Some(db), Some(table), Some(defs)) = (a.get(1), a.get(2), a.get(3)) else {
                println!("Contoh: db-browser create-table app.db produk \"nama TEXT, harga INTEGER\"");
                return;
            };
            if !valid_ident(table) {
                println!("Nama tabel tidak valid (huruf/angka/underscore, mulai huruf): {table}");
                return;
            }
            let Some(conn) = open_db(db) else { return };
            let sql = format!("CREATE TABLE IF NOT EXISTS {} ({})", quote_ident(table), defs);
            match conn.execute(&sql, []) {
                Ok(_) => println!("Tabel {table} dibuat di {db}."),
                Err(e) => println!("Gagal membuat tabel: {e}"),
            }
        }
        "insert" => {
            let (Some(db), Some(table)) = (a.get(1), table_arg(&a, 2)) else {
                println!("Contoh: db-browser insert app.db --table produk --set nama=Buku,harga=15000");
                return;
            };
            let Some(set) = flag_value(&a, "--set") else {
                println!("Sebutkan --set k=v[,k2=v2].");
                return;
            };
            if !valid_ident(&table) {
                println!("Nama tabel tidak valid: {table}");
                return;
            }
            let Some(conn) = open_db(db) else { return };
            let cols = columns(&conn, &table);
            if cols.is_empty() {
                println!("Tabel {table} tidak ditemukan.");
                return;
            }
            let mut names: Vec<String> = Vec::new();
            let mut vals: Vec<String> = Vec::new();
            for pair in set.split(',') {
                let Some((k, v)) = pair.split_once('=') else { continue };
                if !cols.iter().any(|(n, _)| n == k) {
                    println!("Kolom '{k}' tidak ada di tabel {table}.");
                    return;
                }
                names.push(quote_ident(k));
                vals.push(v.to_string());
            }
            if names.is_empty() {
                println!("Tidak ada pasangan k=v yang valid.");
                return;
            }
            let placeholders: Vec<&str> = (0..vals.len()).map(|_| "?").collect();
            let sql = format!(
                "INSERT INTO {} ({}) VALUES ({})",
                quote_ident(&table),
                names.join(", "),
                placeholders.join(", ")
            );
            let params_ref: Vec<&dyn rusqlite::ToSql> =
                vals.iter().map(|v| v as &dyn rusqlite::ToSql).collect();
            match conn.execute(&sql, rusqlite::params_from_iter(params_ref.iter())) {
                Ok(_) => println!("1 baris dimasukkan ke {table}."),
                Err(e) => println!("Insert gagal: {e}"),
            }
        }
        "schema" | "select" | "export" => {
            let Some(db) = a.get(1) else {
                println!("Sebutkan file database: db-browser {cmd} app.db --table produk");
                return;
            };
            let Some(conn) = open_db(db) else { return };

            if cmd == "schema" {
                let Some(table) = table_arg(&a, 2) else {
                    println!("Sebutkan tabel: --table <nama>");
                    return;
                };
                let cols = columns(&conn, &table);
                if cols.is_empty() {
                    println!("Tabel {table} tidak ditemukan.");
                    return;
                }
                println!("Tabel: {table} di {db}");
                for (name, ty) in &cols {
                    println!("  {name:<24} {}", if ty.is_empty() { "(tanpa tipe)" } else { ty });
                }
                return;
            }

            if cmd == "select" {
                let Some(table) = table_arg(&a, 2) else {
                    println!("Sebutkan tabel: --table <nama>");
                    return;
                };
                let cols = columns(&conn, &table);
                if cols.is_empty() {
                    println!("Tabel {table} tidak ditemukan.");
                    return;
                }
                let col_names: Vec<String> = cols.iter().map(|(n, _)| n.clone()).collect();
                let mut sql = format!("SELECT * FROM {}", quote_ident(&table));
                let mut where_col: Option<String> = None;
                let mut where_val: Option<String> = None;
                if let Some(f) = flag_value(&a, "--where") {
                    if let Some((col, val)) = f.split_once('=') {
                        if !col_names.iter().any(|n| n == col) {
                            println!("Kolom '{col}' tidak ada. Kolom: {col_names:?}");
                            return;
                        }
                        where_col = Some(col.to_string());
                        where_val = Some(val.to_string());
                    }
                }
                sql.push_str(&format!(
                    " WHERE (?1 IS NULL OR CAST({} AS TEXT) = ?1)",
                    quote_ident(where_col.as_deref().unwrap_or(&col_names[0]))
                ));
                if let Some(col) = flag_value(&a, "--order") {
                    if !col_names.iter().any(|n| *n == col) {
                        println!("Kolom order '{col}' tidak ada.");
                        return;
                    }
                    sql.push_str(&format!(" ORDER BY {}", quote_ident(&col)));
                }
                let limit: usize = flag_value(&a, "--limit")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(20);
                sql.push_str(&format!(" LIMIT {limit}"));

                let mut stmt = match conn.prepare(&sql) {
                    Ok(s) => s,
                    Err(e) => {
                        println!("Query gagal: {e}");
                        return;
                    }
                };
                let rows = stmt.query_map(params![where_val.clone()], |row| {
                    (0..col_names.len())
                        .map(|i| row.get::<_, rusqlite::types::Value>(i))
                        .collect::<Result<Vec<_>, _>>()
                });
                match rows {
                    Ok(mut rows) => {
                        println!("{}", col_names.join(" | "));
                        let mut n = 0usize;
                        while let Ok(Some(vals)) = rows.next().transpose() {
                            let cells: Vec<String> =
                                vals.iter().map(value_to_string).collect();
                            println!("{}", cells.join(" | "));
                            n += 1;
                        }
                        println!("\n{n} baris (limit {limit}).");
                    }
                    Err(e) => println!("Query gagal: {e}"),
                }
                return;
            }

            // export
            let Some(out) = a.get(2).filter(|w| !w.starts_with('-')) else {
                println!("Contoh: db-browser export app.db hasil.json [--table produk]");
                return;
            };
            let tables: Vec<String> = match table_arg(&a, 3) {
                Some(t) => vec![t],
                None => list_tables(&conn),
            };
            let mut root_pairs: Vec<(String, JsonValue)> = Vec::new();
            for table in &tables {
                let cols = columns(&conn, table);
                if cols.is_empty() {
                    continue;
                }
                let col_names: Vec<String> = cols.iter().map(|(n, _)| n.clone()).collect();
                let sql = format!("SELECT * FROM {}", quote_ident(table));
                let mut stmt = match conn.prepare(&sql) {
                    Ok(s) => s,
                    Err(_) => continue,
                };
                let rows = stmt.query_map([], |row| {
                    (0..col_names.len())
                        .map(|i| row.get::<_, rusqlite::types::Value>(i))
                        .collect::<Result<Vec<_>, _>>()
                });
                let mut items: Vec<JsonValue> = Vec::new();
                if let Ok(mut rows) = rows {
                    while let Ok(Some(vals)) = rows.next().transpose() {
                        let obj: Vec<(String, JsonValue)> = col_names
                            .iter()
                            .zip(vals.iter())
                            .map(|(n, v)| (n.clone(), value_to_json(v)))
                            .collect();
                        items.push(JsonValue::Obj(obj));
                    }
                }
                root_pairs.push((table.clone(), JsonValue::Arr(items)));
            }
            let text = if root_pairs.len() == 1 && has_flag(&a, "--table") {
                root_pairs[0].1.to_pretty(0)
            } else {
                JsonValue::Obj(root_pairs).to_pretty(0)
            };
            match fs::write(out, text) {
                Ok(()) => println!("Diekspor ke {out}."),
                Err(e) => println!("Gagal menulis {out}: {e}"),
            }
        }
        _ => println!("Perintah tak dikenal: '{cmd}' — tables/create-table/insert/schema/select/export. Lihat --help."),
    }
    let _ = PathBuf::new();
}
