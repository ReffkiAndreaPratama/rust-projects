//! Startup Manager GUI (Windows, HKCU saja) — daftar program auto-start
//! dari registry Run, nonaktifkan (disimpan cadangannya) / aktifkan lagi.
//! Nonaktif = nilai dihapus dari Run dan disimpan di file cadangan lokal,
//! jadi bisa dikembalikan kapan pun lewat tombol Aktifkan.
//! Contoh: startup-manager-gui [--smoke]

use std::path::PathBuf;
use std::process::Command;
use tools_shared::{args, flag_value, has_flag, read_lines, write_lines};

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const BACKUP_FILE: &str = "startup-manager-backup.txt";

#[derive(Clone)]
struct StartupEntry {
    name: String,
    command: String,
}

fn run_reg_query() -> Result<Vec<StartupEntry>, String> {
    if !cfg!(windows) {
        return Err("manajer startup ini memakai registry Windows (HKCU\\...\\Run)".into());
    }
    let out = Command::new("reg.exe")
        .args(["query", RUN_KEY])
        .output()
        .map_err(|e| format!("gagal menjalankan reg.exe: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    Ok(parse_reg_query(&text))
}

fn parse_reg_query(text: &str) -> Vec<StartupEntry> {
    let mut out: Vec<StartupEntry> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("HKEY") {
            continue;
        }
        if let Some((name, rest)) = line.split_once("    REG_SZ    ") {
            out.push(StartupEntry {
                name: name.trim().to_string(),
                command: rest.trim().to_string(),
            });
        } else if let Some(pos) = line.find("REG_SZ") {
            let before = &line[..pos];
            let after = &line[pos + "REG_SZ".len()..];
            let name = before.trim().trim_end().to_string();
            if !name.is_empty() && !name.eq_ignore_ascii_case("(Default)") {
                out.push(StartupEntry {
                    name,
                    command: after.trim().to_string(),
                });
            }
        }
    }
    out
}

fn load_disabled() -> Vec<StartupEntry> {
    let path = PathBuf::from(BACKUP_FILE);
    if !path.exists() {
        return Vec::new();
    }
    read_lines(&path)
        .iter()
        .filter_map(|l| {
            let (name, cmd) = l.split_once('\t')?;
            Some(StartupEntry {
                name: name.trim().to_string(),
                command: cmd.trim().to_string(),
            })
        })
        .collect()
}

fn save_disabled(entries: &[StartupEntry]) {
    let lines: Vec<String> = entries
        .iter()
        .map(|e| format!("{}\t{}", e.name, e.command))
        .collect();
    let _ = write_lines(&PathBuf::from(BACKUP_FILE), &lines);
}

fn reg_delete(name: &str) -> Result<String, String> {
    let out = Command::new("reg.exe")
        .args(["delete", RUN_KEY, "/v", name, "/f"])
        .output()
        .map_err(|e| e.to_string())?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
    .trim()
    .to_string();
    if out.status.success() {
        Ok(text)
    } else {
        Err(format!("reg delete gagal (exit {:?}): {text}", out.status.code()))
    }
}

fn reg_add(name: &str, command: &str) -> Result<String, String> {
    let out = Command::new("reg.exe")
        .args(["add", RUN_KEY, "/v", name, "/t", "REG_SZ", "/d", command, "/f"])
        .output()
        .map_err(|e| e.to_string())?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
    .trim()
    .to_string();
    if out.status.success() {
        Ok(text)
    } else {
        Err(format!("reg add gagal (exit {:?}): {text}", out.status.code()))
    }
}

struct StartupApp {
    active: Vec<StartupEntry>,
    disabled: Vec<StartupEntry>,
    selected: Option<String>,
    status: String,
}

impl StartupApp {
    fn refresh(&mut self) {
        match run_reg_query() {
            Ok(v) => {
                self.status = format!(
                    "{} aktif · {} nonaktif (cadangan di {BACKUP_FILE})",
                    v.len(),
                    self.disabled.len()
                );
                self.active = v;
            }
            Err(e) => self.status = format!("Gagal membaca startup: {e}"),
        }
    }
}

impl eframe::App for StartupApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let _ = ctx;
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.heading("Startup Manager (HKCU Run)");
            ui.horizontal(|ui| {
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
                let is_active = self
                    .active
                    .iter()
                    .any(|e| Some(&e.name) == self.selected.as_ref());
                let is_disabled = self
                    .disabled
                    .iter()
                    .any(|e| Some(&e.name) == self.selected.as_ref());
                if ui.add_enabled(is_active, egui::Button::new("⏸ Nonaktifkan terpilih")).clicked() {
                    if let Some(name) = self.selected.clone() {
                        if let Some(entry) = self.active.iter().find(|e| e.name == name).cloned() {
                            match reg_delete(&name) {
                                Ok(_) => {
                                    if !self.disabled.iter().any(|e| e.name == name) {
                                        self.disabled.push(entry);
                                    }
                                    save_disabled(&self.disabled);
                                    self.status = format!("{name} dinonaktifkan (cadangan disimpan).");
                                    self.refresh();
                                }
                                Err(e) => self.status = e,
                            }
                        }
                    }
                }
                if ui.add_enabled(is_disabled, egui::Button::new("▶ Aktifkan terpilih")).clicked() {
                    if let Some(name) = self.selected.clone() {
                        if let Some(entry) = self.disabled.iter().find(|e| e.name == name).cloned() {
                            match reg_add(&name, &entry.command) {
                                Ok(_) => {
                                    self.disabled.retain(|e| e.name != name);
                                    save_disabled(&self.disabled);
                                    self.status = format!("{name} diaktifkan lagi.");
                                    self.refresh();
                                }
                                Err(e) => self.status = e,
                            }
                        }
                    }
                }
            });
            ui.label(&self.status);
            ui.label("Hanya HKCU (pengguna saat ini) yang dikelola di sini. Nonaktif menyimpan cadangan lokal sebelum menghapus nilai Run.");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Aktif saat login");
                for e in self.active.clone() {
                    let selected = self.selected.as_deref() == Some(e.name.as_str());
                    if ui.selectable_label(selected, format!("{} — {}", e.name, e.command)).clicked() {
                        self.selected = Some(e.name.clone());
                    }
                }
                if self.active.is_empty() {
                    ui.label("(tidak ada entri aktif terbaca)");
                }
                ui.separator();
                ui.heading("Nonaktif (cadangan lokal)");
                for e in self.disabled.clone() {
                    let selected = self.selected.as_deref() == Some(e.name.as_str());
                    if ui.selectable_label(selected, format!("{} — {}", e.name, e.command)).clicked() {
                        self.selected = Some(e.name.clone());
                    }
                }
                if self.disabled.is_empty() {
                    ui.label("(tidak ada yang dinonaktifkan lewat aplikasi ini)");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let _ = flag_value(&a, "--unused");
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("startup-manager-gui — kelola auto-start HKCU Windows (nonaktif = cadangan dulu). --smoke untuk tes daftar.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match run_reg_query() {
            Ok(v) => {
                println!("smoke: {} entri startup aktif (HKCU Run)", v.len());
                for e in v.iter().take(5) {
                    println!("  {} = {}", e.name, e.command);
                }
                println!("smoke: {} entri nonaktif di cadangan lokal", load_disabled().len());
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = StartupApp {
        active: Vec::new(),
        disabled: load_disabled(),
        selected: None,
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 620.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Startup Manager", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_reg_sample() {
        let sample = "\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\n    OneDrive    REG_SZ    \"C:\\\\OneDrive.exe\"\n    Spotify    REG_SZ    C:\\Spotify.exe";
        let v = parse_reg_query(sample);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].name, "OneDrive");
    }
}
