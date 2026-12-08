//! Hash Verifier GUI — hitung SHA-256/SHA-512/SHA-1 dari file (streaming)
//! atau teks, lalu bandingkan dengan hash yang diharapkan.
//! Contoh: hash-verifier-gui [file] [--smoke]

use sha1::Digest as Sha1Digest;
use sha2::Digest as Sha2Digest;
use std::io::Read;
use tools_shared::{args, flag_value};

#[derive(Clone, Copy, PartialEq)]
enum Algo {
    Sha256,
    Sha512,
    Sha1,
}

const ALGOS: [(Algo, &str); 3] = [
    (Algo::Sha256, "SHA-256"),
    (Algo::Sha512, "SHA-512"),
    (Algo::Sha1, "SHA-1"),
];

fn hash_reader<R: Read>(reader: &mut R, algo: Algo) -> Result<String, String> {
    let mut buf = [0u8; 8192];
    match algo {
        Algo::Sha256 => {
            let mut h = sha2::Sha256::new();
            loop {
                let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
            }
            Ok(format!("{:x}", h.finalize()))
        }
        Algo::Sha512 => {
            let mut h = sha2::Sha512::new();
            loop {
                let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
            }
            Ok(format!("{:x}", h.finalize()))
        }
        Algo::Sha1 => {
            let mut h = sha1::Sha1::new();
            loop {
                let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
            }
            Ok(format!("{:x}", h.finalize()))
        }
    }
}

fn hash_file(path: &str, algo: Algo) -> Result<String, String> {
    let mut f = std::fs::File::open(path).map_err(|e| format!("gagal membuka {path}: {e}"))?;
    hash_reader(&mut f, algo)
}

fn hash_text(text: &str, algo: Algo) -> Result<String, String> {
    let mut cursor = std::io::Cursor::new(text.as_bytes());
    hash_reader(&mut cursor, algo)
}

fn normalize_hash(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_hexdigit())
        .collect::<String>()
        .to_ascii_lowercase()
}

struct HashApp {
    path: String,
    text_input: String,
    use_text: bool,
    algo_idx: usize,
    expected: String,
    result: String,
    matches: Option<bool>,
    status: String,
}

impl HashApp {
    fn compute(&mut self) {
        let algo = ALGOS[self.algo_idx].0;
        let computed = if self.use_text {
            hash_text(&self.text_input, algo)
        } else {
            hash_file(self.path.trim(), algo)
        };
        match computed {
            Ok(hex) => {
                self.result = hex.clone();
                let expected_norm = normalize_hash(&self.expected);
                self.matches = if expected_norm.is_empty() {
                    None
                } else {
                    Some(expected_norm == hex)
                };
                self.status = match self.matches {
                    Some(true) => "✅ Hash COCOK dengan yang diharapkan.".into(),
                    Some(false) => "❌ Hash TIDAK cocok dengan yang diharapkan.".into(),
                    None => "Hash terhitung (isi hash harapan untuk membandingkan).".into(),
                };
            }
            Err(e) => {
                self.result.clear();
                self.matches = None;
                self.status = format!("Gagal menghitung: {e}");
            }
        }
    }
}

impl eframe::App for HashApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let _ = ctx;
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🔑 Hash Verifier");
            ui.horizontal(|ui| {
                if ui.selectable_label(!self.use_text, "File").clicked() {
                    self.use_text = false;
                }
                if ui.selectable_label(self.use_text, "Teks").clicked() {
                    self.use_text = true;
                }
                ui.label("Algoritma:");
                for (i, (_, name)) in ALGOS.iter().enumerate() {
                    if ui.selectable_label(self.algo_idx == i, *name).clicked() {
                        self.algo_idx = i;
                    }
                }
            });
            if self.use_text {
                ui.add(
                    egui::TextEdit::multiline(&mut self.text_input)
                        .desired_width(ui.available_width())
                        .desired_rows(4)
                        .hint_text("Teks yang akan di-hash (UTF-8)…"),
                );
            } else {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(560.0).hint_text("path/file.bin"));
            }
            ui.label("Hash yang diharapkan (boleh berisi spasi/titik dua):");
            ui.add(egui::TextEdit::singleline(&mut self.expected).desired_width(ui.available_width()).hint_text("e.g. sha256sum output…"));
            if ui.button("🧮 Hitung & verifikasi").clicked() {
                self.compute();
            }
            ui.label(&self.status);
            ui.separator();
            if !self.result.is_empty() {
                ui.label(egui::RichText::new(format!("{}:", ALGOS[self.algo_idx].1)).strong());
                ui.label(egui::RichText::new(&self.result).monospace().size(13.0));
                if ui.button("📋 Salin hasil").clicked() {
                    ctx.copy_text(self.result.clone());
                }
            }
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("hash-verifier-gui [file] — SHA-256/512/1 file atau teks + bandingkan. --smoke tes vektor dikenal.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let h256 = hash_text("hello", Algo::Sha256).unwrap_or_default();
        let h1 = hash_text("hello", Algo::Sha1).unwrap_or_default();
        let known256 = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
        println!(
            "smoke: sha256('hello') ok={} sha1('hello')={}",
            h256 == known256,
            h1
        );
        if let Some(file) = a.iter().find(|w| !w.starts_with('-')).cloned() {
            match hash_file(&file, Algo::Sha256) {
                Ok(hex) => println!("  file {file} sha256 = {hex}"),
                Err(e) => println!("  file {file}: {e}"),
            }
        }
        return;
    }
    let initial = flag_value(&a, "--file")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "file.bin".into());
    let app = HashApp {
        path: initial,
        text_input: String::new(),
        use_text: false,
        algo_idx: 0,
        expected: String::new(),
        result: String::new(),
        matches: None,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([920.0, 560.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Hash Verifier", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_vectors() {
        assert_eq!(
            hash_text("hello", Algo::Sha256).unwrap(),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
        assert_eq!(
            hash_text("hello", Algo::Sha1).unwrap(),
            "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d"
        );
        assert_eq!(normalize_hash("2c:f2 4D"), "2cf24d");
    }
}
