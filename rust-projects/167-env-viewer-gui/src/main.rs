//! Env Viewer GUI — tampilkan semua environment variable proses ini,
//! cari/filter, salin nilai (nilai rahasia disamarkan secara default).
//! Contoh: env-viewer-gui [--smoke]

use std::collections::BTreeMap;
use tools_shared::{args, has_flag};

fn snapshot() -> Vec<(String, String)> {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    for (k, v) in std::env::vars_os() {
        map.insert(k.to_string_lossy().into_owned(), v.to_string_lossy().into_owned());
    }
    map.into_iter().collect()
}

fn is_secret_key(key: &str) -> bool {
    let k = key.to_ascii_uppercase();
    k.contains("SECRET")
        || k.contains("TOKEN")
        || k.contains("PASS")
        || k.contains("APIKEY")
        || k.contains("API_KEY")
        || k.contains("PRIVATE")
        || k.contains("CREDENTIAL")
        || k.ends_with("_KEY")
}

struct EnvApp {
    vars: Vec<(String, String)>,
    search: String,
    show_secrets: bool,
    selected: Option<String>,
    status: String,
}

impl EnvApp {
    fn new() -> Self {
        EnvApp {
            vars: snapshot(),
            search: String::new(),
            show_secrets: false,
            selected: None,
            status: String::new(),
        }
    }
}

impl eframe::App for EnvApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Environment Variables");
                ui.label(format!("{} variabel", self.vars.len()));
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(220.0));
                ui.checkbox(&mut self.show_secrets, "Tampilkan nilai rahasia");
            });
            ui.label("Nilai yang mengandung SECRET/TOKEN/PASS/API_KEY/PRIVATE/CREDENTIAL disamarkan kecuali checkbox di atas dicentang.");
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let needle = self.search.to_ascii_lowercase();
            let mut clicked: Option<String> = None;
            let mut copy_value: Option<String> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("env").striped(true).show(ui, |ui| {
                    ui.label(egui::RichText::new("Nama").strong());
                    ui.label(egui::RichText::new("Nilai").strong());
                    ui.label(egui::RichText::new("").strong());
                    ui.end_row();
                    for (k, v) in self.vars.clone() {
                        if !needle.is_empty()
                            && !k.to_ascii_lowercase().contains(&needle)
                            && !v.to_ascii_lowercase().contains(&needle)
                        {
                            continue;
                        }
                        let masked = is_secret_key(&k) && !self.show_secrets;
                        let shown = if masked {
                            "••• disamarkan •••".to_string()
                        } else {
                            let mut s: String = v.chars().take(110).collect();
                            if v.chars().count() > 110 {
                                s.push('…');
                            }
                            s
                        };
                        let selected = self.selected.as_deref() == Some(k.as_str());
                        if ui.selectable_label(selected, egui::RichText::new(&k).monospace()).clicked() {
                            clicked = Some(k.clone());
                        }
                        ui.label(egui::RichText::new(shown).monospace());
                        if ui.small_button("📋").clicked() && !masked {
                            copy_value = Some(v.clone());
                        }
                        ui.end_row();
                    }
                });
            });
            if let Some(k) = clicked {
                self.selected = Some(k);
            }
            if let Some(v) = copy_value {
                ctx.copy_text(v);
                self.status = "Nilai disalin ke clipboard.".into();
            }
            if let Some(sel) = &self.selected {
                if let Some((_, v)) = self.vars.iter().find(|(k, _)| k == sel) {
                    ui.separator();
                    ui.label(egui::RichText::new(format!("Terpilih: {sel}")).strong());
                    let shown = if is_secret_key(sel) && !self.show_secrets {
                        "••• disamarkan •••".to_string()
                    } else {
                        v.clone()
                    };
                    ui.label(egui::RichText::new(shown).monospace());
                }
            }
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("env-viewer-gui — lihat environment variable proses (rahasia disamarkan). --smoke untuk tes snapshot.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let vars = snapshot();
        println!("smoke: {} environment variable tercatat", vars.len());
        for (i, (k, v)) in vars.iter().take(5).enumerate() {
            println!("  {}. {} = {}", i + 1, k, v.chars().take(50).collect::<String>());
        }
        return;
    }
    let app = EnvApp::new();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1020.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Env Viewer", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_detection() {
        assert!(is_secret_key("MY_API_KEY"));
        assert!(is_secret_key("AWS_SECRET_ACCESS_KEY"));
        assert!(!is_secret_key("PATH"));
        assert!(!is_secret_key("HOME"));
    }
}
