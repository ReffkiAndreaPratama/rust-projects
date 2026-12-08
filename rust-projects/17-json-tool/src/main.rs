//! JSON Tool — validasi, format (pretty), ambil nilai by path, ringkasan tipe.
//! Contoh: json-tool validate data.json
//!         json-tool pretty data.json
//!         json-tool get data.json user.name
//!         json-tool get data.json items.0.title

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, has_flag};

fn read_source(a: &[String], from: usize) -> Option<(String, String)> {
    // file = argumen posisi pertama >= from yang bukan flag; "-" berarti stdin
    let file = a[from..]
        .iter()
        .find(|w| !w.starts_with('-') || *w == "-")?
        .clone();
    if file == "-" {
        let mut s = String::new();
        let _ = std::io::stdin().read_to_string(&mut s);
        Some((s, "<stdin>".into()))
    } else {
        match fs::read_to_string(&file) {
            Ok(s) => Some((s, file)),
            Err(e) => {
                println!("Gagal membaca {file}: {e}");
                None
            }
        }
    }
}

fn summarize(v: &JsonValue, counts: &mut HashMap<&'static str, usize>, keys: &mut HashMap<String, usize>) {
    *counts.entry(v.type_name()).or_default() += 1;
    match v {
        JsonValue::Obj(pairs) => {
            for (k, val) in pairs {
                *keys.entry(k.clone()).or_default() += 1;
                summarize(val, counts, keys);
            }
        }
        JsonValue::Arr(items) => {
            for item in items {
                summarize(item, counts, keys);
            }
        }
        _ => {}
    }
}

fn flatten(v: &JsonValue, path: String, out: &mut Vec<(String, &'static str)>) {
    match v {
        JsonValue::Obj(pairs) => {
            if pairs.is_empty() {
                out.push((path.clone(), "object"));
            }
            for (k, val) in pairs {
                let p = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
                flatten(val, p, out);
            }
        }
        JsonValue::Arr(items) => {
            if items.is_empty() {
                out.push((path.clone(), "array"));
            }
            for (i, item) in items.iter().enumerate() {
                let p = if path.is_empty() {
                    format!("{i}")
                } else {
                    format!("{path}.{i}")
                };
                flatten(item, p, out);
            }
        }
        _ => out.push((path, v.type_name())),
    }
}

fn deep_merge(a: JsonValue, b: JsonValue) -> JsonValue {
    match (a, b) {
        (JsonValue::Obj(mut pa), JsonValue::Obj(pb)) => {
            for (k, vb) in pb {
                if let Some(existing) = pa.iter_mut().find(|(ek, _)| *ek == k) {
                    let old = std::mem::replace(&mut existing.1, JsonValue::Null);
                    existing.1 = deep_merge(old, vb);
                } else {
                    pa.push((k, vb));
                }
            }
            JsonValue::Obj(pa)
        }
        (JsonValue::Arr(mut a), JsonValue::Arr(b)) => {
            a.extend(b);
            JsonValue::Arr(a)
        }
        (_, b) => b,
    }
}

fn main() {
    let a = args();
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("");
    if has_flag(&a, "--help") || cmd == "help" {
        println!("json-tool — perkakas JSON dari terminal");
        println!("  json-tool validate <file>     cek JSON valid atau tidak");
        println!("  json-tool pretty <file>       formatkan dengan indentasi rapi");
        println!("  json-tool get <file> <path>   ambil nilai, path titik: user.name, items.0");
        println!("  json-tool types <file>        ringkasan tipe & nama key");
        println!("  json-tool keys <file>         semua path (flatten) + tipenya");
        println!("  json-tool minify <file>       JSON satu baris tanpa spasi");
        println!("  json-tool merge <file1> <file2> ...  gabung banyak JSON (deep merge)");
        println!("  Gunakan '-' sebagai file untuk membaca dari stdin (pipe).");
        return;
    }
    if cmd == "merge" {
        let files: Vec<String> = a[1..]
            .iter()
            .filter(|w| !w.starts_with('-'))
            .cloned()
            .collect();
        if files.len() < 2 {
            println!("Contoh: json-tool merge file1.json file2.json");
            return;
        }
        let mut acc: Option<JsonValue> = None;
        for f in &files {
            let text = match fs::read_to_string(f) {
                Ok(t) => t,
                Err(e) => {
                    println!("Gagal membaca {f}: {e}");
                    return;
                }
            };
            let v = match parse(&text) {
                Ok(v) => v,
                Err(e) => {
                    println!("{f} tidak valid: {e}");
                    return;
                }
            };
            acc = Some(match acc {
                None => v,
                Some(prev) => deep_merge(prev, v),
            });
        }
        if let Some(v) = acc {
            println!("{}", v.to_pretty(0));
        }
        return;
    }
    let Some((text, label)) = read_source(&a, 1) else {
        println!("Sebutkan file JSON. Contoh: json-tool pretty data.json");
        return;
    };
    let value = match parse(&text) {
        Ok(v) => v,
        Err(e) => {
            if cmd == "validate" {
                println!("{label}: TIDAK VALID — {e}");
            } else {
                println!("JSON tidak valid: {e}");
            }
            return;
        }
    };
    match cmd {
        "validate" => println!("{label}: valid ({})", value.type_name()),
        "pretty" => println!("{}", value.to_pretty(0)),
        "get" => {
            // path = argumen setelah nama file
            let path = a.iter().skip(2).find(|w| **w != label && !w.starts_with('-')).cloned();
            match path {
                Some(p) => match value.lookup(&p) {
                    Some(JsonValue::Str(s)) => println!("{s}"),
                    Some(v) => println!("{}", v.to_pretty(0)),
                    None => println!("Path '{p}' tidak ditemukan."),
                },
                None => println!("Sebutkan path-nya. Contoh: json-tool get data.json user.name"),
            }
        }
        "types" => {
            let mut counts: HashMap<&'static str, usize> = HashMap::new();
            let mut keys: HashMap<String, usize> = HashMap::new();
            summarize(&value, &mut counts, &mut keys);
            println!("Ringkasan tipe di {label}:");
            let mut cs: Vec<_> = counts.iter().collect();
            cs.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
            for (t, n) in cs {
                println!("  {t:<10} x{n}");
            }
            if !keys.is_empty() {
                println!("\nKey yang muncul:");
                let mut ks: Vec<_> = keys.iter().collect();
                ks.sort_by(|x, y| y.1.cmp(x.1).then(x.0.cmp(y.0)));
                for (k, n) in ks.iter().take(20) {
                    println!("  {k:<24} x{n}");
                }
            }
        }
        "minify" => println!("{}", value.to_compact()),
        "keys" => {
            let mut out: Vec<(String, &'static str)> = Vec::new();
            flatten(&value, String::new(), &mut out);
            for (p, t) in out {
                let shown = if p.is_empty() { "(root)".to_string() } else { p };
                println!("{shown:<40} {t}");
            }
        }
        _ => println!("Perintah tak dikenal: '{cmd}' — pakai validate/pretty/get/types/keys/minify/merge. Lihat --help."),
    }
}
