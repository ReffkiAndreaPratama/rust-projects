//! Base Converter — konversi basis bilangan (2/8/10/16/dst) & operasi bitwise.
//! Contoh: base-converter 255 10 2
//!         base-converter ff --from 16 --to 10
//!         base-converter bitwise 12 and 10

use tools_shared::{args, flag_value, has_flag};

fn parse_in_radix(s: &str, radix: u32) -> Option<i128> {
    let t = s.trim();
    let (sign, digits) = if let Some(rest) = t.strip_prefix('-') {
        (-1i128, rest)
    } else {
        (1i128, t.strip_prefix('+').unwrap_or(t))
    };
    i128::from_str_radix(digits, radix).ok().map(|v| v * sign)
}

fn format_radix(mut v: i128, radix: u32) -> String {
    if v == 0 {
        return "0".to_string();
    }
    let neg = v < 0;
    if neg {
        v = -v;
    }
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = Vec::new();
    while v > 0 {
        out.push(digits[(v % radix as i128) as usize] as char);
        v /= radix as i128;
    }
    if neg {
        out.push('-');
    }
    out.iter().rev().collect()
}

fn parse_auto(s: &str) -> Option<i128> {
    let t = s.trim();
    if let Some(rest) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        return parse_in_radix(rest, 16);
    }
    if let Some(rest) = t.strip_prefix("0b").or_else(|| t.strip_prefix("0B")) {
        return parse_in_radix(rest, 2);
    }
    if let Some(rest) = t.strip_prefix("0o").or_else(|| t.strip_prefix("0O")) {
        return parse_in_radix(rest, 8);
    }
    t.parse::<i128>().ok()
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("base-converter — konversi basis & bitwise");
        println!("  base-converter <nilai> <basis-asal> <basis-tujuan>");
        println!("  base-converter <nilai> --from <basis> --to <basis>");
        println!("  base-converter bitwise <a> <and|or|xor|shl|shr> <b>   (a/b boleh 0x.. desimal)");
        return;
    }

    if a.first().map(|s| s.as_str()) == Some("bitwise") {
        let (Some(x), Some(y)) = (a.get(1).and_then(|s| parse_auto(s)), a.get(3).and_then(|s| parse_auto(s))) else {
            println!("Contoh: base-converter bitwise 12 and 10");
            return;
        };
        let op = a.get(2).map(|s| s.as_str()).unwrap_or("");
        let result: Option<i128> = match op {
            "and" => Some(x & y),
            "or" => Some(x | y),
            "xor" => Some(x ^ y),
            "shl" => {
                if y < 0 || y > 126 {
                    None
                } else {
                    Some(x << y)
                }
            }
            "shr" => {
                if y < 0 || y > 126 {
                    None
                } else {
                    Some(x >> y)
                }
            }
            _ => None,
        };
        match result {
            Some(r) => println!("{x} {op} {y} = {r} (biner: {})", format_radix(r, 2)),
            None => println!("Operator/pergeseran tidak valid: {op}"),
        }
        return;
    }

    let value_s = flag_value(&a, "--value")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned());
    let from_radix: u32 = flag_value(&a, "--from")
        .and_then(|v| v.parse().ok())
        .or_else(|| a.get(1).and_then(|s| s.parse().ok()))
        .unwrap_or(10);
    let to_radix: u32 = flag_value(&a, "--to")
        .and_then(|v| v.parse().ok())
        .or_else(|| a.get(2).and_then(|s| s.parse().ok()))
        .unwrap_or(10);
    let Some(value_s) = value_s else {
        println!("Contoh: base-converter 255 10 2");
        return;
    };
    let effective_from = if flag_value(&a, "--from").is_none()
        && value_s.len() > 2
        && (value_s.starts_with("0x") || value_s.starts_with("0X") || value_s.starts_with("0b") || value_s.starts_with("0B") || value_s.starts_with("0o") || value_s.starts_with("0O"))
    {
        // auto-detect prefix bila basis asal tidak diberikan eksplisit
        if a.len() < 3 { if value_s[1..].starts_with(['x', 'X']) { 16 } else if value_s[1..].starts_with(['b', 'B']) { 2 } else { 8 } } else { from_radix }
    } else {
        from_radix
    };
    let digits_part = if effective_from != from_radix && value_s.len() > 2 {
        &value_s[2..]
    } else {
        value_s.as_str()
    };
    match parse_in_radix(digits_part, effective_from) {
        Some(v) => println!(
            "{} (basis {}) = {} (basis {})",
            value_s,
            effective_from,
            format_radix(v, to_radix),
            to_radix
        ),
        None => println!("Nilai '{value_s}' tidak valid untuk basis {effective_from}."),
    }
}
