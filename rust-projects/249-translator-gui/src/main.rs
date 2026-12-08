//! Translator GUI — terjemahkan teks memakai MyMemory Translation API
//! publik (tanpa kunci): api.mymemory.translated.net/get.
//! Contoh: translator-gui [--smoke]

use tools_shared::json::parse;
use tools_shared::{args, has_flag, http_get};

const LANGS: [(&str, &str); 16] = [
    ("id", "Indonesia"),
    ("en", "Inggris"),
    ("ms", "Melayu"),
    ("jv", "Jawa"),
    ("su", "Sunda"),
    ("ar", "Arab"),
    ("zh", "Tionghoa"),
    ("ja", "Jepang"),
    ("ko", "Korea"),
    ("de", "Jerman"),
    ("fr", "Prancis"),
    ("es", "Spanyol"),
    ("nl", "Belanda"),
    ("pt", "Portugis"),
    ("ru", "Rusia"),
    ("it", "Italia"),
];

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn translate(text: &str, from: &str, to: &str) -> Result<String, String> {
    if text.trim().is_empty() {
        return Err("teks kosong".into());
    }
    let url = format!(
        "https://api.mymemory.translated.net/get?q={}&langpair={from}|{to}",
        url_encode(text.trim())
    );
    let body = http_get(&url)?;
    let v = parse(&body).map_err(|e| format!("respons bukan JSON: {e}"))?;
    let status = v
        .get("responseStatus")
        .and_then(|x| x.as_f64())
        .unwrap_or(0.0) as i64;
    if status != 200 {
        let msg = v
            .get("responseDetails")
            .and_then(|x| x.as_str())
            .unwrap_or("error API tidak diketahui");
        return Err(format!("API menolak (status {status}): {msg}"));
    }
    v.get("responseData")
        .and_then(|d| d.get("translatedText"))
        .and_then(|x| x.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "translatedText tidak ada di respons".to_string())
}

struct TranslatorApp {
    input: String,
    output: String,
    from_idx: usize,
    to_idx: usize,
    status: String,
}

impl TranslatorApp {
    fn do_translate(&mut self) {
        match translate(&self.input, LANGS[self.from_idx].0, LANGS[self.to_idx].0) {
            Ok(out) => {
                self.output = out;
                self.status = format!(
                    "Diterjemahkan: {} -> {}",
                    LANGS[self.from_idx].1, LANGS[self.to_idx].1
                );
            }
            Err(e) => self.status = format!("Gagal menerjemahkan: {e}"),
        }
    }
}

impl eframe::App for TranslatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🌐 Translator");
                ui.label("Dari:");
                egui::ComboBox::from_label("").selected_text(LANGS[self.from_idx].1).show_ui(ui, |ui| {
                    for (i, (code, name)) in LANGS.iter().enumerate() {
                        ui.selectable_value(&mut self.from_idx, i, format!("{name} ({code})"));
                    }
                });
                if ui.button("⇄").clicked() {
                    std::mem::swap(&mut self.from_idx, &mut self.to_idx);
                    std::mem::swap(&mut self.input, &mut self.output);
                }
                ui.label("Ke:");
                egui::ComboBox::from_label("").selected_text(LANGS[self.to_idx].1).show_ui(ui, |ui| {
                    for (i, (code, name)) in LANGS.iter().enumerate() {
                        ui.selectable_value(&mut self.to_idx, i, format!("{name} ({code})"));
                    }
                });
                if ui.button("🔄 Terjemahkan").clicked() {
                    self.do_translate();
                }
                if ui.button("📋 Salin hasil").clicked() {
                    ctx.copy_text(self.output.clone());
                }
            });
            ui.label(&self.status);
            ui.label("Memakai MyMemory API publik (tanpa kunci); batas pemakaian anonim berlaku.");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Teks sumber").strong());
                    ui.add(egui::TextEdit::multiline(&mut self.input).desired_width(ui.available_width() / 2.0 - 8.0).desired_rows(20));
                });
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Terjemahan").strong());
                    ui.add(egui::TextEdit::multiline(&mut self.output).desired_width(ui.available_width() - 8.0).desired_rows(20));
                });
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("translator-gui — terjemahkan teks via MyMemory API. --smoke tes 'halo dunia' id->en.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match translate("halo dunia", "id", "en") {
            Ok(out) => println!("smoke: 'halo dunia' (id->en) = \"{out}\""),
            Err(e) => println!("smoke: gagal: {e}"),
        }
        return;
    }
    let app = TranslatorApp {
        input: "Halo dunia, selamat datang di Batch 12!".into(),
        output: String::new(),
        from_idx: 0,
        to_idx: 1,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1040.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Translator", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoding() {
        assert_eq!(url_encode("a b&c"), "a%20b%26c");
    }
}
