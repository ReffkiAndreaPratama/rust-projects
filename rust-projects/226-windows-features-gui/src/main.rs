//! Windows Features GUI — daftar fitur Windows via DISM
//! (`dism /online /get-features /format:list`), aktifkan/nonaktifkan terpilih.
//! Perubahan fitur umumnya butuh Administrator dan kadang restart.
//! Contoh: windows-features-gui [--smoke]

use std::process::Command;
use tools_shared::{args, has_flag};

#[derive(Clone)]
struct Feature {
    name: String,
    display_name: String,
    state: String,
}

fn parse_dism_list(text: &str) -> Vec<Feature> {
    let mut out: Vec<Feature> = Vec::new();
    let mut cur = Feature {
        name: String::new(),
        display_name: String::new(),
        state: String::new(),
    };
    let mut have = false;
    let mut flush = |cur: &mut Feature, have: &mut bool, out: &mut Vec<Feature>| {
        if *have && !cur.name.is_empty() {
            out.push(cur.clone());
        }
        *cur = Feature {
            name: String::new(),
            display_name: String::new(),
            state: String::new(),
        };
        *have = false;
    };
    for raw in text.lines() {
        let line = raw.trim();
        // label DISM Inggris ("Feature Name") dan Indonesia ("Nama Fitur")
        let value_after = |prefixes: &[&str]| -> Option<String> {
            for p in prefixes {
                if let Some(v) = line.strip_prefix(p) {
                    return Some(v.trim().to_string());
                }
            }
            None
        };
        if let Some(v) = value_after(&["Feature Name :", "Nama Fitur :"]) {
            flush(&mut cur, &mut have, &mut out);
            cur.name = v;
            have = true;
        } else if let Some(v) = value_after(&["Display Name :", "Nama Tampilan :"]) {
            cur.display_name = v;
        } else if let Some(v) = value_after(&["State :", "Status :"]) {
            let lower = v.to_ascii_lowercase();
            cur.state = if lower.contains("disabl") || lower.contains("nonaktif") {
                "Disabled".to_string()
            } else if lower.contains("enabl") || lower.contains("aktif") {
                "Enabled".to_string()
            } else {
                v
            };
        }
    }
    flush(&mut cur, &mut have, &mut out);
    out
}

fn query_features() -> Result<Vec<Feature>, String> {
    if !cfg!(windows) {
        return Err("daftar fitur memakai DISM (Windows saja)".into());
    }
    let out = Command::new("dism.exe")
        .args(["/online", "/get-features", "/format:list"])
        .output()
        .map_err(|e| format!("gagal menjalankan dism.exe: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let features = parse_dism_list(&text);
    if features.is_empty() {
        let combined = format!(
            "{}{}",
            text.trim(),
            String::from_utf8_lossy(&out.stderr).trim()
        );
        let lower = combined.to_ascii_lowercase();
        if lower.contains("740") || lower.contains("elevat") || lower.contains("tinggikan") {
            return Err(
                "DISM butuh Administrator (Error 740) — jalankan aplikasi ini sebagai Administrator untuk membaca/mengubah fitur."
                    .into(),
            );
        }
        return Err(format!("DISM tidak menghasilkan daftar fitur: {combined}"));
    }
    Ok(features)
}

fn set_feature(name: &str, enable: bool) -> Result<String, String> {
    let verb = if enable { "/enable-feature" } else { "/disable-feature" };
    let feature_arg = format!("/featurename:{name}");
    let mut argv = vec!["/online", verb, feature_arg.as_str()];
    if enable {
        argv.push("/all");
    }
    argv.push("/norestart");
    let out = Command::new("dism.exe")
        .args(argv)
        .output()
        .map_err(|e| e.to_string())?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let tail: String = text.lines().rev().take(4).collect::<Vec<_>>().join("\n");
    if out.status.success() {
        Ok(format!(
            "Fitur '{name}' {} (restart mungkin diperlukan).",
            if enable { "diaktifkan" } else { "dinonaktifkan" }
        ))
    } else {
        Err(format!(
            "DISM gagal (exit {:?}) — kemungkinan butuh Administrator:\n{tail}",
            out.status.code()
        ))
    }
}

struct FeaturesApp {
    features: Vec<Feature>,
    search: String,
    only_enabled: bool,
    selected: Option<String>,
    status: String,
}

impl FeaturesApp {
    fn refresh(&mut self) {
        self.status = "Membaca daftar fitur via DISM (bisa butuh beberapa detik)…".into();
        match query_features() {
            Ok(v) => {
                let enabled = v.iter().filter(|f| f.state.eq_ignore_ascii_case("enabled")).count();
                self.status = format!("{} fitur, {enabled} aktif.", v.len());
                self.features = v;
            }
            Err(e) => self.status = format!("Gagal membaca fitur: {e}"),
        }
    }
}

impl eframe::App for FeaturesApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🧩 Windows Features (DISM)");
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(220.0));
                ui.checkbox(&mut self.only_enabled, "Hanya aktif");
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
                if ui.add_enabled(self.selected.is_some(), egui::Button::new("▶ Aktifkan")).clicked() {
                    if let Some(name) = self.selected.clone() {
                        self.status = match set_feature(&name, true) {
                            Ok(m) => m,
                            Err(m) => m,
                        };
                    }
                }
                if ui.add_enabled(self.selected.is_some(), egui::Button::new("⏸ Nonaktifkan")).clicked() {
                    if let Some(name) = self.selected.clone() {
                        self.status = match set_feature(&name, false) {
                            Ok(m) => m,
                            Err(m) => m,
                        };
                    }
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let needle = self.search.to_ascii_lowercase();
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("features").striped(true).show(ui, |ui| {
                    for h in ["State", "Feature", "Nama tampil"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for f in self.features.clone() {
                        let is_on = f.state.eq_ignore_ascii_case("enabled");
                        if self.only_enabled && !is_on {
                            continue;
                        }
                        if !needle.is_empty()
                            && !f.name.to_ascii_lowercase().contains(&needle)
                            && !f.display_name.to_ascii_lowercase().contains(&needle)
                        {
                            continue;
                        }
                        let selected = self.selected.as_deref() == Some(f.name.as_str());
                        let dot = egui::RichText::new(if is_on { "Enabled" } else { "Disabled" })
                            .color(if is_on { egui::Color32::GREEN } else { egui::Color32::GRAY });
                        ui.label(dot);
                        if ui.selectable_label(selected, egui::RichText::new(&f.name).monospace()).clicked() {
                            self.selected = Some(f.name.clone());
                        }
                        ui.label(&f.display_name);
                        ui.end_row();
                    }
                });
                if self.features.is_empty() {
                    ui.label("Belum ada data — klik Segarkan.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("windows-features-gui — fitur Windows via DISM (admin untuk ubah). --smoke untuk tes daftar.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match query_features() {
            Ok(v) => {
                let enabled = v.iter().filter(|f| f.state.eq_ignore_ascii_case("enabled")).count();
                println!("smoke: {} fitur, {enabled} Enabled", v.len());
                for f in v.iter().take(5) {
                    println!("  [{}] {} — {}", f.state, f.name, f.display_name);
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = FeaturesApp {
        features: Vec::new(),
        search: String::new(),
        only_enabled: false,
        selected: None,
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1180.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Windows Features", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sample() {
        let sample = "Feature Name : TelnetClient\nDisplay Name : Telnet Client\nState : Disabled\n\nNama Fitur : HyperV\nNama Tampilan : Hyper-V\nStatus : Diaktifkan";
        let v = parse_dism_list(sample);
        assert_eq!(v.len(), 2);
        assert_eq!(v[1].state, "Enabled");
    }
}
