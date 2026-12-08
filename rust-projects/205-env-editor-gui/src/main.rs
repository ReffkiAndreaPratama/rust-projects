//! Env Editor GUI (Windows) — sunting environment variables PENGGUNA
//! (HKCU\Environment) persisten via reg.exe: tambah/ubah/hapus + backup.
//! Perubahan berlaku untuk terminal/aplikasi BARU, bukan yang sedang jalan.
//! Contoh: env-editor-gui [--smoke]

use std::process::Command;
use tools_shared::{args, has_flag};

const ENV_KEY: &str = r"HKCU\Environment";

#[derive(Clone)]
struct EnvVar {
    name: String,
    kind: String, // REG_SZ / REG_EXPAND_SZ
    value: String,
}

fn parse_reg_env(text: &str) -> Vec<EnvVar> {
    let mut out: Vec<EnvVar> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with("HKEY") {
            continue;
        }
        for kind in ["REG_EXPAND_SZ", "REG_SZ"] {
            if let Some(idx) = line.find(kind) {
                let name = line[..idx].trim().to_string();
                let value = line[idx + kind.len()..].trim().to_string();
                if !name.is_empty() && !name.eq_ignore_ascii_case("(Default)") {
                    out.push(EnvVar {
                        name,
                        kind: kind.to_string(),
                        value,
                    });
                }
                break;
            }
        }
    }
    out.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
    out
}

fn query_env() -> Result<Vec<EnvVar>, String> {
    if !cfg!(windows) {
        return Err("editor env persisten ini memakai registry Windows (HKCU\\Environment)".into());
    }
    let out = Command::new("reg.exe")
        .args(["query", ENV_KEY])
        .output()
        .map_err(|e| format!("gagal menjalankan reg.exe: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    Ok(parse_reg_env(&text))
}

fn backup_env(vars: &[EnvVar]) {
    let mut text = String::new();
    for v in vars {
        text.push_str(&format!("{} {} {}\n", v.name, v.kind, v.value));
    }
    let _ = std::fs::write("env-user-backup.txt", text);
}

fn run_reg(argsv: &[&str]) -> Result<String, String> {
    let out = Command::new("reg.exe")
        .args(argsv)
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
        Err(format!("reg.exe gagal (exit {:?}): {text}", out.status.code()))
    }
}

struct EnvEditorApp {
    vars: Vec<EnvVar>,
    selected: Option<String>,
    form_name: String,
    form_value: String,
    form_expand: bool,
    status: String,
}

impl EnvEditorApp {
    fn refresh(&mut self) {
        match query_env() {
            Ok(v) => {
                self.status = format!("{} variabel pengguna (HKCU\\Environment). Backup terakhir di env-user-backup.txt tiap perubahan.", v.len());
                self.vars = v;
            }
            Err(e) => self.status = format!("Gagal membaca env pengguna: {e}"),
        }
    }
    fn apply_form(&mut self, is_new: bool) {
        let name = self.form_name.trim().to_string();
        let value = self.form_value.trim().to_string();
        if name.is_empty() {
            self.status = "Nama variabel wajib diisi.".into();
            return;
        }
        backup_env(&self.vars);
        let kind = if self.form_expand { "REG_EXPAND_SZ" } else { "REG_SZ" };
        match run_reg(&["add", ENV_KEY, "/v", &name, "/t", kind, "/d", &value, "/f"]) {
            Ok(_) => {
                self.status = format!(
                    "{} {} '{}' disimpan (juga dibackup ke env-user-backup.txt). Berlaku di terminal baru.",
                    if is_new { "Ditambahkan" } else { "Diubah" },
                    name,
                    value.chars().take(60).collect::<String>()
                );
                self.refresh();
            }
            Err(e) => self.status = e,
        }
    }
    fn delete_selected(&mut self) {
        let Some(name) = self.selected.clone() else {
            self.status = "Pilih variabel dulu.".into();
            return;
        };
        backup_env(&self.vars);
        match run_reg(&["delete", ENV_KEY, "/v", &name, "/f"]) {
            Ok(_) => {
                self.status = format!("{name} dihapus (backup tersimpan).");
                self.selected = None;
                self.refresh();
            }
            Err(e) => self.status = e,
        }
    }
}

impl eframe::App for EnvEditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("form").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("✏️ User Environment Editor");
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.form_name).desired_width(200.0).hint_text("NAMA_VAR"));
                ui.add(egui::TextEdit::singleline(&mut self.form_value).desired_width(380.0).hint_text("nilai (mis. C:\\Tools;%PATH%)"));
                ui.checkbox(&mut self.form_expand, "EXPAND (%VAR%)");
                if ui.button("💾 Simpan variabel").clicked() {
                    let is_new = !self.vars.iter().any(|v| v.name.eq_ignore_ascii_case(self.form_name.trim()));
                    self.apply_form(is_new);
                }
                if ui.button("🗑 Hapus terpilih").clicked() {
                    self.delete_selected();
                }
            });
            ui.label(&self.status);
            ui.label("Klik baris untuk mengisi formulir. PATH pengguna ada di sini sebagai satu variabel.");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut clicked: Option<usize> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("uservars").striped(true).show(ui, |ui| {
                    for h in ["Nama", "Tipe", "Nilai"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for (i, v) in self.vars.clone().iter().enumerate() {
                        let selected = self.selected.as_deref() == Some(v.name.as_str());
                        if ui.selectable_label(selected, egui::RichText::new(&v.name).monospace().strong()).clicked() {
                            clicked = Some(i);
                        }
                        ui.label(egui::RichText::new(&v.kind).color(egui::Color32::GRAY));
                        let mut shown = v.value.clone();
                        if shown.chars().count() > 120 {
                            shown = format!("{}…", shown.chars().take(120).collect::<String>());
                        }
                        ui.label(egui::RichText::new(shown).monospace());
                        ui.end_row();
                    }
                });
            });
            if let Some(i) = clicked {
                if let Some(v) = self.vars.get(i) {
                    self.selected = Some(v.name.clone());
                    self.form_name = v.name.clone();
                    self.form_value = v.value.clone();
                    self.form_expand = v.kind == "REG_EXPAND_SZ";
                }
            }
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("env-editor-gui — sunting env var pengguna Windows persisten (HKCU\\Environment). --smoke hanya daftar.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match query_env() {
            Ok(v) => {
                println!("smoke: {} variabel pengguna", v.len());
                for e in v.iter().take(5) {
                    println!("  {} [{}] = {}", e.name, e.kind, e.value.chars().take(60).collect::<String>());
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = EnvEditorApp {
        vars: Vec::new(),
        selected: None,
        form_name: String::new(),
        form_value: String::new(),
        form_expand: true,
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1120.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("User Environment Editor", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sample() {
        let sample = "HKEY_CURRENT_USER\\Environment\n    PATH    REG_EXPAND_SZ    C:\\Tools;%PATH%\n    EDITOR    REG_SZ    notepad";
        let v = parse_reg_env(sample);
        assert_eq!(v.len(), 2);
        assert!(v.iter().any(|e| e.name == "PATH" && e.kind == "REG_EXPAND_SZ"));
    }
}
