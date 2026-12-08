//! JWT Decoder GUI — decode header/payload JSON Web Token (base64url),
//! tampilkan klaim + status exp/iat/nbf. CATATAN: ini decode saja,
//! TIDAK memverifikasi signature (jangan percaya token dari sini untuk auth).
//! Contoh: jwt-decoder-gui [--smoke]

use std::time::{SystemTime, UNIX_EPOCH};
use tools_shared::json::parse;
use tools_shared::{args, has_flag, ymd_from_days};

fn b64url_val(c: u8) -> Option<u32> {
    match c {
        b'A'..=b'Z' => Some((c - b'A') as u32),
        b'a'..=b'z' => Some((c - b'a' + 26) as u32),
        b'0'..=b'9' => Some((c - b'0' + 52) as u32),
        b'-' => Some(62),
        b'_' => Some(63),
        b'=' => None, // padding diabaikan
        _ => None,
    }
}

fn decode_b64url(s: &str) -> Result<Vec<u8>, String> {
    let cleaned: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut out: Vec<u8> = Vec::new();
    let mut acc: u32 = 0;
    let mut nbits: u32 = 0;
    for &c in &cleaned {
        if c == b'=' {
            continue;
        }
        let v = b64url_val(c).ok_or_else(|| format!("karakter base64url tidak valid: '{}'", c as char))?;
        acc = (acc << 6) | v;
        nbits += 6;
        if nbits >= 8 {
            nbits -= 8;
            out.push(((acc >> nbits) & 0xff) as u8);
        }
    }
    Ok(out)
}

fn epoch_label(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let (y, m, d) = ymd_from_days(days);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC", tod / 3600, (tod % 3600) / 60, tod % 60)
}

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

struct Decoded {
    header_pretty: String,
    payload_pretty: String,
    header_alg: String,
    exp_line: String,
    signature_bytes: usize,
}

fn decode_token(token: &str) -> Result<Decoded, String> {
    let parts: Vec<&str> = token.trim().split('.').collect();
    if parts.len() != 3 {
        return Err(format!("token harus 3 bagian dipisah titik (ditemukan {})", parts.len()));
    }
    let header_bytes = decode_b64url(parts[0])?;
    let payload_bytes = decode_b64url(parts[1])?;
    let sig_bytes = decode_b64url(parts[2]).unwrap_or_default();
    let header_text = String::from_utf8_lossy(&header_bytes).into_owned();
    let payload_text = String::from_utf8_lossy(&payload_bytes).into_owned();
    let header = parse(&header_text).map_err(|e| format!("header bukan JSON valid: {e}"))?;
    let payload = parse(&payload_text).map_err(|e| format!("payload bukan JSON valid: {e}"))?;
    let alg = header
        .get("alg")
        .and_then(|x| x.as_str())
        .unwrap_or("(tidak ada)")
        .to_string();
    // baris klaim waktu
    let claim_time = |key: &str| -> Option<i64> {
        payload.get(key).and_then(|x| x.as_f64()).map(|n| n as i64)
    };
    let now = now_secs();
    let mut lines: Vec<String> = Vec::new();
    if let Some(exp) = claim_time("exp") {
        let status = if exp >= now { "masih berlaku" } else { "SUDAH KEDALUWARSA" };
        lines.push(format!("exp : {} ({status})", epoch_label(exp)));
    } else {
        lines.push("exp : (tidak ada — token tidak punya masa berlaku)".into());
    }
    if let Some(iat) = claim_time("iat") {
        lines.push(format!("iat : {}", epoch_label(iat)));
    }
    if let Some(nbf) = claim_time("nbf") {
        let status = if nbf <= now { "sudah aktif" } else { "belum aktif" };
        lines.push(format!("nbf : {} ({status})", epoch_label(nbf)));
    }
    Ok(Decoded {
        header_pretty: header.to_pretty(0),
        payload_pretty: payload.to_pretty(0),
        header_alg: alg,
        exp_line: lines.join("\n"),
        signature_bytes: sig_bytes.len(),
    })
}

const SAMPLE_TOKEN: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4gRG9lIiwiaWF0IjoxNTE2MjM5MDIyfQ.SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c";

struct JwtApp {
    token: String,
    result: Option<Decoded>,
    error: String,
}

impl JwtApp {
    fn refresh(&mut self) {
        self.result = None;
        self.error.clear();
        if self.token.trim().is_empty() {
            return;
        }
        match decode_token(&self.token) {
            Ok(d) => self.result = Some(d),
            Err(e) => self.error = e,
        }
    }
}

impl eframe::App for JwtApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.refresh();
        egui::TopBottomPanel::top("input").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("JWT Decoder");
                if ui.button("Contoh token").clicked() {
                    self.token = SAMPLE_TOKEN.into();
                }
            });
            ui.add(
                egui::TextEdit::multiline(&mut self.token)
                    .desired_width(ui.available_width())
                    .desired_rows(4)
                    .hint_text("Tempel JWT di sini (header.payload.signature)…"),
            );
            ui.label(
                egui::RichText::new("Decode saja — signature TIDAK diverifikasi. Jangan pakai untuk keputusan keamanan.")
                    .color(egui::Color32::from_rgb(240, 180, 80)),
            );
            if !self.error.is_empty() {
                ui.label(egui::RichText::new(&self.error).color(egui::Color32::RED));
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            match &self.result {
                Some(d) => {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(format!("alg: {}", d.header_alg));
                            ui.label(format!("signature: {} byte", d.signature_bytes));
                        });
                        ui.separator();
                        ui.label(egui::RichText::new(&d.exp_line).monospace());
                        ui.separator();
                        ui.heading("Header");
                        ui.label(egui::RichText::new(&d.header_pretty).monospace());
                        ui.separator();
                        ui.heading("Payload");
                        ui.label(egui::RichText::new(&d.payload_pretty).monospace());
                    });
                }
                None => {
                    if self.error.is_empty() {
                        ui.label("Tempel token JWT untuk melihat header & payload-nya ter-decode.");
                    }
                }
            }
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("jwt-decoder-gui — decode JWT (tanpa verifikasi signature). --smoke untuk tes token contoh.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match decode_token(SAMPLE_TOKEN) {
            Ok(d) => {
                println!("smoke: alg={} signature={} byte", d.header_alg, d.signature_bytes);
                println!("payload:\n{}", d.payload_pretty);
                println!("{}", d.exp_line);
            }
            Err(e) => println!("smoke: gagal decode token contoh: {e}"),
        }
        return;
    }
    let app = JwtApp {
        token: String::new(),
        result: None,
        error: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([900.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("JWT Decoder", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b64url_and_sample() {
        let d = decode_token(SAMPLE_TOKEN).expect("token contoh valid");
        assert_eq!(d.header_alg, "HS256");
        assert!(d.payload_pretty.contains("John Doe"));
        assert_eq!(decode_b64url("aGVsbG8").unwrap(), b"hello".to_vec());
    }
}
