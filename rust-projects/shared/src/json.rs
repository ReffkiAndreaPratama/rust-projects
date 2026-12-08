//! Parser & emitter JSON minimal (std-only), cukup untuk json-tool & converter.

use crate::json_escape;

#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JsonValue>),
    Obj(Vec<(String, JsonValue)>),
}

impl JsonValue {
    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        match self {
            JsonValue::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            JsonValue::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            JsonValue::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn type_name(&self) -> &'static str {
        match self {
            JsonValue::Null => "null",
            JsonValue::Bool(_) => "boolean",
            JsonValue::Num(_) => "number",
            JsonValue::Str(_) => "string",
            JsonValue::Arr(_) => "array",
            JsonValue::Obj(_) => "object",
        }
    }
    fn scalar_string(&self) -> String {
        match self {
            JsonValue::Null => "null".into(),
            JsonValue::Bool(b) => b.to_string(),
            JsonValue::Num(n) => fmt_num(*n),
            JsonValue::Str(s) => format!("\"{}\"", json_escape(s)),
            _ => unreachable!(),
        }
    }
    pub fn to_pretty(&self, indent: usize) -> String {
        let pad = "  ".repeat(indent);
        let pad1 = "  ".repeat(indent + 1);
        match self {
            JsonValue::Arr(items) => {
                if items.is_empty() {
                    return "[]".into();
                }
                let inner: Vec<String> =
                    items.iter().map(|v| format!("{pad1}{}", v.to_pretty(indent + 1))).collect();
                format!("[\n{}\n{pad}]", inner.join(",\n"))
            }
            JsonValue::Obj(pairs) => {
                if pairs.is_empty() {
                    return "{}".into();
                }
                let inner: Vec<String> = pairs
                    .iter()
                    .map(|(k, v)| format!("{pad1}\"{}\": {}", json_escape(k), v.to_pretty(indent + 1)))
                    .collect();
                format!("{{\n{}\n{pad}}}", inner.join(",\n"))
            }
            _ => self.scalar_string(),
        }
    }
    pub fn to_compact(&self) -> String {
        match self {
            JsonValue::Arr(items) => {
                let inner: Vec<String> = items.iter().map(|v| v.to_compact()).collect();
                format!("[{}]", inner.join(","))
            }
            JsonValue::Obj(pairs) => {
                let inner: Vec<String> = pairs
                    .iter()
                    .map(|(k, v)| format!("\"{}\":{}", json_escape(k), v.to_compact()))
                    .collect();
                format!("{{{}}}", inner.join(","))
            }
            _ => self.scalar_string(),
        }
    }
    pub fn to_yaml(&self, indent: usize) -> String {
        let pad = "  ".repeat(indent);
        match self {
            JsonValue::Obj(pairs) => {
                let mut out = String::new();
                for (k, v) in pairs {
                    match v {
                        JsonValue::Obj(p) if !p.is_empty() => {
                            out.push_str(&format!("{pad}{k}:\n{}", v.to_yaml(indent + 1)));
                        }
                        JsonValue::Arr(a) if !a.is_empty() => {
                            out.push_str(&format!("{pad}{k}:\n{}", v.to_yaml(indent + 1)));
                        }
                        _ => out.push_str(&format!("{pad}{k}: {}\n", yaml_scalar(v))),
                    }
                }
                out
            }
            JsonValue::Arr(items) => {
                let mut out = String::new();
                for item in items {
                    match item {
                        JsonValue::Obj(_) | JsonValue::Arr(_) => {
                            out.push_str(&format!("{pad}-\n{}", item.to_yaml(indent + 1)));
                        }
                        _ => out.push_str(&format!("{pad}- {}\n", yaml_scalar(item))),
                    }
                }
                out
            }
            _ => format!("{pad}{}\n", yaml_scalar(self)),
        }
    }
    /// Ambil nilai berdasarkan path titik: `user.name` atau `items.0.title`.
    pub fn lookup(&self, path: &str) -> Option<&JsonValue> {
        let mut cur = self;
        for part in path.split('.') {
            if part.is_empty() {
                continue;
            }
            cur = match cur {
                JsonValue::Obj(_) => cur.get(part)?,
                JsonValue::Arr(items) => {
                    let idx: usize = part.parse().ok()?;
                    items.get(idx)?
                }
                _ => return None,
            };
        }
        Some(cur)
    }
}

fn yaml_scalar(v: &JsonValue) -> String {
    match v {
        JsonValue::Str(s) => s.clone(),
        JsonValue::Num(n) => fmt_num(*n),
        JsonValue::Bool(b) => b.to_string(),
        JsonValue::Null => "null".into(),
        JsonValue::Arr(items) if items.is_empty() => "[]".into(),
        JsonValue::Obj(p) if p.is_empty() => "{}".into(),
        _ => String::new(),
    }
}

pub fn fmt_num(n: f64) -> String {
    if n == n.trunc() && n.abs() < 9.0e15 {
        format!("{}", n as i64)
    } else {
        let s = format!("{n:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }
    fn ws(&mut self) {
        while matches!(self.peek(), Some(' ' | '\n' | '\r' | '\t')) {
            self.pos += 1;
        }
    }
    fn expect(&mut self, ch: char) -> Result<(), String> {
        if self.next() == Some(ch) {
            Ok(())
        } else {
            Err(format!("diharapkan '{ch}' di posisi {}", self.pos))
        }
    }
    fn value(&mut self) -> Result<JsonValue, String> {
        self.ws();
        match self.peek() {
            Some('{') => {
                self.next();
                let mut pairs = Vec::new();
                self.ws();
                if self.peek() == Some('}') {
                    self.next();
                    return Ok(JsonValue::Obj(pairs));
                }
                loop {
                    self.ws();
                    let key = self.string()?;
                    self.ws();
                    self.expect(':')?;
                    let v = self.value()?;
                    pairs.push((key, v));
                    self.ws();
                    match self.next() {
                        Some(',') => continue,
                        Some('}') => break,
                        other => return Err(format!("diharapkan ',' atau '}}', dapat {other:?}")),
                    }
                }
                Ok(JsonValue::Obj(pairs))
            }
            Some('[') => {
                self.next();
                let mut items = Vec::new();
                self.ws();
                if self.peek() == Some(']') {
                    self.next();
                    return Ok(JsonValue::Arr(items));
                }
                loop {
                    items.push(self.value()?);
                    self.ws();
                    match self.next() {
                        Some(',') => continue,
                        Some(']') => break,
                        other => return Err(format!("diharapkan ',' atau ']', dapat {other:?}")),
                    }
                }
                Ok(JsonValue::Arr(items))
            }
            Some('"') => Ok(JsonValue::Str(self.string()?)),
            Some('t') => self.literal("true", JsonValue::Bool(true)),
            Some('f') => self.literal("false", JsonValue::Bool(false)),
            Some('n') => self.literal("null", JsonValue::Null),
            Some(c) if c == '-' || c.is_ascii_digit() => self.number(),
            other => Err(format!("karakter tak terduga {other:?} di posisi {}", self.pos)),
        }
    }
    fn literal(&mut self, lit: &str, val: JsonValue) -> Result<JsonValue, String> {
        for expected in lit.chars() {
            if self.next() != Some(expected) {
                return Err(format!("literal tidak valid, diharapkan {lit}"));
            }
        }
        Ok(val)
    }
    fn number(&mut self) -> Result<JsonValue, String> {
        let start = self.pos;
        while matches!(self.peek(), Some(c) if c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')) {
            self.pos += 1;
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        text.parse::<f64>()
            .map(JsonValue::Num)
            .map_err(|_| format!("angka tidak valid: {text}"))
    }
    fn string(&mut self) -> Result<String, String> {
        self.expect('"')?;
        let mut out = String::new();
        loop {
            match self.next() {
                None => return Err("string tidak ditutup".into()),
                Some('"') => break,
                Some('\\') => match self.next() {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('/') => out.push('/'),
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some('b') => out.push('\u{8}'),
                    Some('f') => out.push('\u{c}'),
                    Some('u') => {
                        let mut code = 0u32;
                        for _ in 0..4 {
                            let c = self.next().ok_or("escape \\u tidak lengkap")?;
                            code = code * 16 + c.to_digit(16).ok_or("hex tidak valid")?;
                        }
                        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                    }
                    other => return Err(format!("escape tak dikenal: {other:?}")),
                },
                Some(c) => out.push(c),
            }
        }
        Ok(out)
    }
}

pub fn parse(text: &str) -> Result<JsonValue, String> {
    let mut p = Parser {
        chars: text.chars().collect(),
        pos: 0,
    };
    let v = p.value()?;
    p.ws();
    if p.pos != p.chars.len() {
        return Err(format!("ada sisa konten di posisi {}", p.pos));
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_lookup() {
        let v = parse(r#"{"user":{"name":"Tama"},"items":[1,2,3]}"#).unwrap();
        assert_eq!(v.lookup("user.name").and_then(|x| x.as_str()), Some("Tama"));
        assert_eq!(v.lookup("items.2").and_then(|x| x.as_f64()), Some(3.0));
        assert!(parse("{salah").is_err());
    }

    #[test]
    fn pretty_and_yaml() {
        let v = parse(r#"{"a":1}"#).unwrap();
        assert!(v.to_pretty(0).contains("\"a\": 1"));
        assert!(v.to_yaml(0).contains("a: 1"));
    }
}
