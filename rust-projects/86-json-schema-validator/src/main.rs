//! JSON Schema Validator (subset) — validasi JSON terhadap skema.
//! Kata kunci: type (atau daftar type), required, properties,
//! additionalProperties=false, items, minItems/maxItems,
//! minimum/maximum, minLength/maxLength, pattern (regex), enum.
//! Contoh: json-schema-validator skema.json data.json

use std::fs;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, has_flag};

fn type_name(v: &JsonValue) -> &'static str {
    match v {
        JsonValue::Null => "null",
        JsonValue::Bool(_) => "boolean",
        JsonValue::Num(n) => {
            if n.fract() == 0.0 {
                "integer"
            } else {
                "number"
            }
        }
        JsonValue::Str(_) => "string",
        JsonValue::Arr(_) => "array",
        JsonValue::Obj(_) => "object",
    }
}

fn type_matches(v: &JsonValue, expected: &str) -> bool {
    match expected {
        "null" => matches!(v, JsonValue::Null),
        "boolean" => type_name(v) == "boolean",
        "number" => matches!(v, JsonValue::Num(_)),
        "integer" => type_name(v) == "integer",
        "string" => matches!(v, JsonValue::Str(_)),
        "array" => matches!(v, JsonValue::Arr(_)),
        "object" => matches!(v, JsonValue::Obj(_)),
        other => {
            let _ = other;
            true // tipe tak dikenal diabaikan
        }
    }
}

fn validate(inst: &JsonValue, schema: &JsonValue, path: &str, errors: &mut Vec<String>) {
    match schema {
        JsonValue::Bool(true) => return,
        JsonValue::Bool(false) => {
            errors.push(format!("{path}: tidak ada nilai yang valid (schema false)"));
            return;
        }
        JsonValue::Obj(_) => {}
        _ => return,
    }

    if let Some(JsonValue::Arr(options)) = schema.get("enum") {
        if !options.iter().any(|o| o == inst) {
            errors.push(format!("{path}: nilai tidak ada di enum"));
            return;
        }
    }

    if let Some(t) = schema.get("type") {
        let expected: Vec<String> = match t {
            JsonValue::Str(s) => vec![s.clone()],
            JsonValue::Arr(items) => items
                .iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect(),
            _ => vec![],
        };
        if !expected.is_empty() && !expected.iter().any(|e| type_matches(inst, e)) {
            errors.push(format!(
                "{path}: tipe diharapkan {}, ditemukan {}",
                expected.join("|"),
                type_name(inst)
            ));
            return;
        }
    }

    match inst {
        JsonValue::Num(n) => {
            if let Some(min) = schema.get("minimum").and_then(|v| v.as_f64()) {
                if *n < min {
                    errors.push(format!("{path}: {n} < minimum {min}"));
                }
            }
            if let Some(max) = schema.get("maximum").and_then(|v| v.as_f64()) {
                if *n > max {
                    errors.push(format!("{path}: {n} > maksimum {max}"));
                }
            }
        }
        JsonValue::Str(s) => {
            let len = s.chars().count() as f64;
            if let Some(min) = schema.get("minLength").and_then(|v| v.as_f64()) {
                if len < min {
                    errors.push(format!("{path}: string lebih pendek dari minLength {min}"));
                }
            }
            if let Some(max) = schema.get("maxLength").and_then(|v| v.as_f64()) {
                if len > max {
                    errors.push(format!("{path}: string lebih panjang dari maxLength {max}"));
                }
            }
            if let Some(pat) = schema.get("pattern").and_then(|v| v.as_str()) {
                match regex::Regex::new(pat) {
                    Ok(re) => {
                        if !re.is_match(s) {
                            errors.push(format!("{path}: tidak cocok pola /{pat}/"));
                        }
                    }
                    Err(e) => errors.push(format!("{path}: pola regex di skema tidak valid: {e}")),
                }
            }
        }
        JsonValue::Arr(items) => {
            if let Some(min) = schema.get("minItems").and_then(|v| v.as_f64()) {
                if (items.len() as f64) < min {
                    errors.push(format!("{path}: jumlah item kurang dari minItems {min}"));
                }
            }
            if let Some(max) = schema.get("maxItems").and_then(|v| v.as_f64()) {
                if (items.len() as f64) > max {
                    errors.push(format!("{path}: jumlah item lebih dari maxItems {max}"));
                }
            }
            if let Some(item_schema) = schema.get("items") {
                for (i, item) in items.iter().enumerate() {
                    validate(item, item_schema, &format!("{path}[{i}]"), errors);
                }
            }
        }
        JsonValue::Obj(pairs) => {
            if let Some(JsonValue::Arr(required)) = schema.get("required") {
                for req in required {
                    if let Some(name) = req.as_str() {
                        if inst.get(name).is_none() {
                            errors.push(format!("{path}: field wajib '{name}' hilang"));
                        }
                    }
                }
            }
            let props: Vec<(String, JsonValue)> = match schema.get("properties") {
                Some(JsonValue::Obj(p)) => p.clone(),
                _ => Vec::new(),
            };
            for (key, val) in pairs {
                match props.iter().find(|(k, _)| k == key) {
                    Some((_, subschema)) => {
                        validate(val, subschema, &format!("{path}.{key}"), errors)
                    }
                    None => {
                        if matches!(schema.get("additionalProperties"), Some(JsonValue::Bool(false))) {
                            errors.push(format!("{path}: field tambahan '{key}' tidak diizinkan"));
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("json-schema-validator <skema.json> <data.json>");
        println!("Subset kata kunci: type, required, properties, additionalProperties, items, minimum/maximum, minLength/maxLength, pattern, enum, minItems/maxItems.");
        return;
    }
    let positional: Vec<String> = a
        .iter()
        .filter(|w| !w.starts_with('-') && w.as_str() != "validate")
        .cloned()
        .collect();
    let (Some(schema_path), Some(inst_path)) = (positional.first(), positional.get(1)) else {
        println!("Contoh: json-schema-validator skema.json data.json");
        return;
    };
    let schema_text = match fs::read_to_string(schema_path) {
        Ok(t) => t,
        Err(e) => {
            println!("Gagal membaca skema: {e}");
            return;
        }
    };
    let inst_text = match fs::read_to_string(inst_path) {
        Ok(t) => t,
        Err(e) => {
            println!("Gagal membaca data: {e}");
            return;
        }
    };
    let schema = match parse(&schema_text) {
        Ok(v) => v,
        Err(e) => {
            println!("Skema bukan JSON valid: {e}");
            return;
        }
    };
    let instance = match parse(&inst_text) {
        Ok(v) => v,
        Err(e) => {
            println!("Data bukan JSON valid: {e}");
            return;
        }
    };
    let mut errors: Vec<String> = Vec::new();
    validate(&instance, &schema, "$", &mut errors);
    if errors.is_empty() {
        println!("VALID: {inst_path} cocok dengan {schema_path}.");
    } else {
        println!("TIDAK VALID ({} kesalahan):", errors.len());
        for e in &errors {
            println!("  - {e}");
        }
        std::process::exit(1);
    }
}
