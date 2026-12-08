//! Installed Apps GUI (Windows) — daftar program terpasang dari kunci
//! registry Uninstall (HKLM 64/32-bit + HKCU) via `reg.exe query /s`.
//! Contoh: installed-apps-gui [--smoke]

use std::process::Command;
use tools_shared::{args, has_flag};

#[derive(Clone)]
struct AppEntry {
    name: String,
    publisher: String,
    version: String,
    location: String,
    source: String,
}

fn parse_reg_uninstall(text: &str, source: &str) -> Vec<AppEntry> {
    let mut out: Vec<AppEntry> = Vec::new();
    let mut cur: Option<AppEntry> = None;
    let mut flush = |cur: &mut Option<AppEntry>, out: &mut Vec<AppEntry>| {
        if let Some(e) = cur.take() {
            if !e.name.trim().is_empty() {
                out.push(e);
            }
        }
    };
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with("HKEY_") {
            flush(&mut cur, &mut out);
            cur = Some(AppEntry {
                name: String::new(),
                publisher: String::new(),
                version: String::new(),
                location: String::new(),
                source: source.to_string(),
            });
            continue;
        }
        let Some(entry) = cur.as_mut() else { continue };
        // bentuk baris reg.exe: <nama>    REG_SZ    <nilai>  (nama bisa berspasi)
        let Some(idx) = line.find("REG_SZ") else { continue };
        let field_name = line[..idx].trim();
        let value = line[idx + "REG_SZ".len()..].trim().trim_matches('"').to_string();
        match field_name {
            "DisplayName" => entry.name = value,
            "Publisher" => entry.publisher = value,
            "DisplayVersion" => entry.version = value,
            "InstallLocation" => entry.location = value,
            _ => {}
        }
    }
    flush(&mut cur, &mut out);
    out
}

fn query_apps() -> Result<Vec<AppEntry>, String> {
    if !cfg!(windows) {
        return Err("daftar aplikasi ini membaca registry Windows (reg.exe)".into());
    }
    let keys: [(&str, &str); 3] = [
        (r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall", "HKLM 64-bit"),
        (r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall", "HKLM 32-bit"),
        (r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall", "HKCU"),
    ];
    let mut all: Vec<AppEntry> = Vec::new();
    for (key, label) in keys {
        let out = Command::new("reg.exe")
            .args(["query", key, "/s"])
            .output()
            .map_err(|e| format!("gagal menjalankan reg.exe: {e}"))?;
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        all.extend(parse_reg_uninstall(&text, label));
    }
    all.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
    Ok(all)
}

struct AppsApp {
    apps: Vec<AppEntry>,
    search: String,
    status: String,
}

impl AppsApp {
    fn refresh(&mut self) {
        match query_apps() {
            Ok(v) => {
                self.status = format!("{} aplikasi terbaca dari registry Uninstall.", v.len());
                self.apps = v;
            }
            Err(e) => self.status = format!("Gagal membaca aplikasi: {e}"),
        }
    }
}

impl eframe::App for AppsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🧰 Installed Apps");
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(240.0));
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let needle = self.search.to_ascii_lowercase();
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("apps").striped(true).show(ui, |ui| {
                    for h in ["Aplikasi", "Penerbit", "Versi", "Lokasi", "Sumber"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for a in self.apps.clone() {
                        if !needle.is_empty()
                            && !a.name.to_ascii_lowercase().contains(&needle)
                            && !a.publisher.to_ascii_lowercase().contains(&needle)
                        {
                            continue;
                        }
                        ui.label(egui::RichText::new(a.name).strong());
                        ui.label(&a.publisher);
                        ui.label(&a.version);
                        let mut loc = a.location.clone();
                        if loc.chars().count() > 60 {
                            loc = format!("{}…", loc.chars().take(60).collect::<String>());
                        }
                        ui.label(egui::RichText::new(loc).monospace());
                        ui.label(egui::RichText::new(a.source).color(egui::Color32::GRAY));
                        ui.end_row();
                    }
                });
                if self.apps.is_empty() {
                    ui.label("Belum ada data — klik Segarkan.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("installed-apps-gui — daftar program dari registry Uninstall Windows. --smoke untuk tes query.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match query_apps() {
            Ok(v) => {
                println!("smoke: {} aplikasi terpasang", v.len());
                for a in v.iter().take(5) {
                    println!("  {} [{}] {}", a.name, a.version, a.publisher);
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = AppsApp {
        apps: Vec::new(),
        search: String::new(),
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1180.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Installed Apps", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sample() {
        let sample = "HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\App1\n    DisplayName    REG_SZ    Aplikasi Contoh\n    Publisher    REG_SZ    ACME\n    DisplayVersion    REG_SZ    1.2.3";
        let v = parse_reg_uninstall(sample, "HKLM");
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].name, "Aplikasi Contoh");
        assert_eq!(v[0].version, "1.2.3");
    }
}
