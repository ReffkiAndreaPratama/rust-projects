//! Format Converter — konversi antar CSV / JSON / YAML (subset umum).
//! Contoh: format-converter data.csv data.json
//!         format-converter data.json data.yaml
//!         format-converter data.yaml data.json

use std::fs;
use tools_shared::json::{fmt_num, parse, JsonValue};
use tools_shared::{args, csv_escape, parse_csv};

fn ext(p: &str) -> String {
    p.rsplit('.').next().unwrap_or("").to_ascii_lowercase()
}

fn infer_scalar(s: &str) -> JsonValue {
    let t = s.trim();
    if t == "null" || t.is_empty() {
        JsonValue::Null
    } else if t == "true" {
        JsonValue::Bool(true)
    } else if t == "false" {
        JsonValue::Bool(false)
    } else if let Ok(n) = t.parse::<f64>() {
        JsonValue::Num(n)
    } else {
        JsonValue::Str(t.to_string())
    }
}

fn csv_to_json(text: &str) -> JsonValue {
    let rows = parse_csv(text);
    if rows.is_empty() {
        return JsonValue::Arr(vec![]);
    }
    let headers = &rows[0];
    let items = rows[1..]
        .iter()
        .map(|r| {
            JsonValue::Obj(
                headers
                    .iter()
                    .enumerate()
                    .map(|(i, h)| (h.clone(), infer_scalar(r.get(i).map(|s| s.as_str()).unwrap_or(""))))
                    .collect(),
            )
        })
        .collect();
    JsonValue::Arr(items)
}

fn cell_text(v: &JsonValue) -> String {
    match v {
        JsonValue::Str(s) => s.clone(),
        JsonValue::Num(n) => fmt_num(*n),
        JsonValue::Bool(b) => b.to_string(),
        JsonValue::Null => String::new(),
        _ => v.to_pretty(0),
    }
}

fn json_to_csv(v: &JsonValue) -> String {
    let arr = match v {
        JsonValue::Arr(a) => a.clone(),
        JsonValue::Obj(_) => vec![v.clone()],
        _ => vec![],
    };
    let mut headers: Vec<String> = Vec::new();
    for item in &arr {
        if let JsonValue::Obj(pairs) = item {
            for (k, _) in pairs {
                if !headers.contains(k) {
                    headers.push(k.clone());
                }
            }
        }
    }
    let mut out = String::new();
    out.push_str(
        &headers
            .iter()
            .map(|h| csv_escape(h))
            .collect::<Vec<_>>()
            .join(","),
    );
    out.push('\n');
    for item in &arr {
        let cells: Vec<String> = headers
            .iter()
            .map(|h| {
                csv_escape(
                    &item
                        .get(h)
                        .map(cell_text)
                        .unwrap_or_default(),
                )
            })
            .collect();
        out.push_str(&cells.join(","));
        out.push('\n');
    }
    out
}

// ---- Parser YAML subset: map, list, list-of-map, skalar. Cukup untuk
// file YAML umum hasil converter ini & file config sederhana.

#[derive(Clone)]
struct YLine {
    indent: usize,
    text: String,
}

fn yaml_lines(text: &str) -> Vec<YLine> {
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .map(|l| YLine {
            indent: l.len() - l.trim_start_matches(' ').len(),
            text: l.trim().to_string(),
        })
        .collect()
}

fn yaml_scalar(s: &str) -> JsonValue {
    let t = s.trim();
    let unq = t
        .strip_prefix('"')
        .and_then(|x| x.strip_suffix('"'))
        .or_else(|| t.strip_prefix('\'').and_then(|x| x.strip_suffix('\'')));
    match unq {
        Some(u) => JsonValue::Str(u.to_string()),
        None => infer_scalar(t),
    }
}

struct YParser {
    lines: Vec<YLine>,
    pos: usize,
}

impl YParser {
    fn peek(&self) -> Option<&YLine> {
        self.lines.get(self.pos)
    }
    fn block(&mut self, indent: usize) -> JsonValue {
        match self.peek() {
            None => JsonValue::Null,
            Some(l) if l.text == "-" || l.text.starts_with("- ") => self.list(indent),
            Some(_) => self.map(indent),
        }
    }
    fn entry_value(&mut self, rest: &str, indent: usize) -> JsonValue {
        let rest = rest.trim();
        if rest.is_empty() {
            match self.peek() {
                Some(next) if next.indent > indent => {
                    let ni = next.indent;
                    self.block(ni)
                }
                _ => JsonValue::Null,
            }
        } else {
            yaml_scalar(rest)
        }
    }
    fn split_entry(text: &str) -> Option<(String, String)> {
        let idx = text.find(':')?;
        let after = &text[idx + 1..];
        if !after.is_empty() && !after.starts_with(' ') {
            return None; // titik dua di dalam kata/URL, bukan pemisah key
        }
        Some((text[..idx].trim().to_string(), after.trim().to_string()))
    }
    fn map(&mut self, indent: usize) -> JsonValue {
        let mut pairs: Vec<(String, JsonValue)> = Vec::new();
        while let Some(l) = self.peek().cloned() {
            if l.indent != indent {
                break;
            }
            let Some((key, rest)) = Self::split_entry(&l.text) else {
                break;
            };
            self.pos += 1;
            let val = self.entry_value(&rest, indent);
            pairs.push((key, val));
        }
        JsonValue::Obj(pairs)
    }
    fn list(&mut self, indent: usize) -> JsonValue {
        let mut items = Vec::new();
        while let Some(l) = self.peek().cloned() {
            if l.indent != indent || !(l.text == "-" || l.text.starts_with("- ")) {
                break;
            }
            let content = l.text.trim_start_matches('-').trim().to_string();
            self.pos += 1;
            if content.is_empty() {
                match self.peek() {
                    Some(next) if next.indent > indent => {
                        let ni = next.indent;
                        items.push(self.block(ni));
                    }
                    _ => items.push(JsonValue::Null),
                }
            } else if let Some((key, rest)) = Self::split_entry(&content) {
                // item list berupa map: entry pertama di baris -, lanjutannya indent+2
                let item_indent = indent + 2;
                let mut pairs = Vec::new();
                let val = self.entry_value(&rest, item_indent);
                pairs.push((key, val));
                while let Some(nl) = self.peek().cloned() {
                    if nl.indent != item_indent {
                        break;
                    }
                    let Some((k2, r2)) = Self::split_entry(&nl.text) else {
                        break;
                    };
                    self.pos += 1;
                    let v2 = self.entry_value(&r2, item_indent);
                    pairs.push((k2, v2));
                }
                items.push(JsonValue::Obj(pairs));
            } else {
                items.push(yaml_scalar(&content));
            }
        }
        JsonValue::Arr(items)
    }
}

fn yaml_to_json(text: &str) -> JsonValue {
    let lines = yaml_lines(text);
    if lines.is_empty() {
        return JsonValue::Null;
    }
    let first_indent = lines[0].indent;
    let mut p = YParser { lines, pos: 0 };
    p.block(first_indent)
}

fn json_to_toml(v: &JsonValue) -> toml::Value {
    match v {
        JsonValue::Null => toml::Value::String(String::new()),
        JsonValue::Bool(b) => toml::Value::Boolean(*b),
        JsonValue::Num(n) => {
            if *n == n.trunc() && n.abs() < 9.0e15 {
                toml::Value::Integer(*n as i64)
            } else {
                toml::Value::Float(*n)
            }
        }
        JsonValue::Str(s) => toml::Value::String(s.clone()),
        JsonValue::Arr(items) => {
            toml::Value::Array(items.iter().map(json_to_toml).collect())
        }
        JsonValue::Obj(pairs) => {
            let mut map = toml::map::Map::new();
            for (k, val) in pairs {
                map.insert(k.clone(), json_to_toml(val));
            }
            toml::Value::Table(map)
        }
    }
}

fn toml_to_json(v: &toml::Value) -> JsonValue {
    match v {
        toml::Value::String(s) => JsonValue::Str(s.clone()),
        toml::Value::Boolean(b) => JsonValue::Bool(*b),
        toml::Value::Integer(i) => JsonValue::Num(*i as f64),
        toml::Value::Float(f) => JsonValue::Num(*f),
        toml::Value::Datetime(dt) => JsonValue::Str(dt.to_string()),
        toml::Value::Array(items) => {
            JsonValue::Arr(items.iter().map(toml_to_json).collect())
        }
        toml::Value::Table(map) => JsonValue::Obj(
            map.iter().map(|(k, val)| (k.clone(), toml_to_json(val))).collect(),
        ),
    }
}

fn parse_toml(text: &str) -> Result<JsonValue, String> {
    text.parse::<toml::Value>()
        .map(|v| toml_to_json(&v))
        .map_err(|e| e.to_string())
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("format-converter <input> <output> — CSV / JSON / YAML");
        println!("Tentukan arah konversi dari ekstensi file input & output.");
        return;
    }
    let (Some(input), Some(output)) = (a.first(), a.get(1)) else {
        println!("Contoh: format-converter data.csv data.json");
        return;
    };
    let text = match fs::read_to_string(input) {
        Ok(t) => t,
        Err(e) => {
            println!("Gagal membaca {input}: {e}");
            return;
        }
    };
    let (ie, oe) = (ext(input), ext(output));
    let result: Result<String, String> = match (ie.as_str(), oe.as_str()) {
        ("csv", "json") => Ok(csv_to_json(&text).to_pretty(0)),
        ("csv", "yaml") => Ok(csv_to_json(&text).to_yaml(0)),
        ("json", "csv") => parse(&text).map(|v| json_to_csv(&v)),
        ("json", "yaml") => parse(&text).map(|v| v.to_yaml(0)),
        ("json", "json") => parse(&text).map(|v| v.to_pretty(0)),
        ("yaml" | "yml", "json") => Ok(yaml_to_json(&text).to_pretty(0)),
        ("yaml" | "yml", "csv") => Ok(json_to_csv(&yaml_to_json(&text))),
        ("toml", "json") => parse_toml(&text).map(|v| v.to_pretty(0)),
        ("toml", "yaml") => parse_toml(&text).map(|v| v.to_yaml(0)),
        ("toml", "csv") => parse_toml(&text).map(|v| json_to_csv(&v)),
        ("json", "toml") => parse(&text)
            .map(|v| json_to_toml(&v))
            .and_then(|tv| toml::to_string(&tv).map_err(|e| e.to_string())),
        ("yaml" | "yml", "toml") => {
            let j = yaml_to_json(&text);
            toml::to_string(&json_to_toml(&j)).map_err(|e| e.to_string())
        }
        ("csv", "toml") => {
            let j = csv_to_json(&text);
            toml::to_string(&json_to_toml(&j)).map_err(|e| e.to_string())
        }
        _ => Err(format!("kombinasi {ie} -> {oe} belum didukung (coba csv/json/yaml/toml)")),
    };
    match result {
        Ok(out) => match fs::write(output, out) {
            Ok(()) => println!("{input} -> {output} selesai."),
            Err(e) => println!("Gagal menulis {output}: {e}"),
        },
        Err(e) => println!("Konversi gagal: {e}"),
    }
}
