//! UUID Gen — generate UUID v4 acak dan validasi format UUID.
//! Contoh: uuid-gen
//!         uuid-gen --count 5
//!         uuid-gen check 550e8400-e29b-41d4-a716-446655440000

use tools_shared::{args, flag_value, has_flag, Rng};

fn format_uuid(bytes: &[u8; 16]) -> String {
    let hex: Vec<String> = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let joined: String = hex.join("");
    format!(
        "{}-{}-{}-{}-{}",
        &joined[0..8],
        &joined[8..12],
        &joined[12..16],
        &joined[16..20],
        &joined[20..32]
    )
}

fn make_v4(rng: &mut Rng) -> String {
    let mut b = [0u8; 16];
    b[0..8].copy_from_slice(&rng.next_u64().to_le_bytes());
    b[8..16].copy_from_slice(&rng.next_u64().to_le_bytes());
    b[6] = (b[6] & 0x0f) | 0x40; // version 4
    b[8] = (b[8] & 0x3f) | 0x80; // variant RFC 4122
    format_uuid(&b)
}

fn check_uuid(s: &str) -> (bool, String) {
    let t = s.trim();
    if t.len() != 36 {
        return (false, "panjang harus 36 karakter".into());
    }
    let bytes = t.as_bytes();
    for (i, &c) in bytes.iter().enumerate() {
        if [8, 13, 18, 23].contains(&i) {
            if c != b'-' {
                return (false, format!("posisi {i} harus '-'"));
            }
        } else if !(c as char).is_ascii_hexdigit() {
            return (false, format!("karakter tidak hex di posisi {i}"));
        }
    }
    let version = t.chars().nth(14).unwrap_or('?');
    let variant = t.chars().nth(19).unwrap_or('?');
    (
        true,
        format!("UUID valid (versi {version}, awalan varian '{variant}')"),
    )
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("uuid-gen — generator & validator UUID v4");
        println!("  uuid-gen [--count N]          buat UUID baru");
        println!("  uuid-gen check <uuid>         validasi format UUID");
        return;
    }
    if a.first().map(|s| s.as_str()) == Some("check") {
        let Some(u) = a.get(1) else {
            println!("Contoh: uuid-gen check 550e8400-e29b-41d4-a716-446655440000");
            return;
        };
        let (ok, msg) = check_uuid(u);
        println!("{}", if ok { format!("VALID: {msg}") } else { format!("TIDAK VALID: {msg}") });
        if !ok {
            std::process::exit(1);
        }
        return;
    }
    let count: usize = flag_value(&a, "--count")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1)
        .clamp(1, 100_000);
    let mut rng = Rng::from_system();
    for _ in 0..count {
        println!("{}", make_v4(&mut rng));
    }
}
