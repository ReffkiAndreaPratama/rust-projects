//! Windows Update GUI — daftar hotfix yang terpasang via PowerShell
//! `Get-HotFix` (diekspor CSV), cari/filter berdasarkan ID/keterangan/tanggal.
//! Contoh: windows-update-gui [--smoke]

use std::process::Command;
use tools_shared::{args, has_flag, parse_csv};

#[derive(Clone)]
struct Hotfix {
    id: String,
    description: String,
    installed_on: String,
}

fn query_hotfixes() -> Result<Vec<Hotfix>, String> {
    if !cfg!(windows) {
        return Err("query hotfix memakai PowerShell Get-HotFix (Windows saja)".into());
    }
    let script = "Get-HotFix | Sort-Object InstalledOn -Descending | Select-Object HotFixID,Description,InstalledOn,InstalledBy | ConvertTo-Csv -NoTypeInformation";
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", script])
        .output()
        .map_err(|e| format!("gagal menjalankan PowerShell: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "Get-HotFix gagal: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let rows = parse_csv(&text);
    let mut result: Vec<Hotfix> = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        if i == 0 {
            continue; // header
        }
        if r.len() >= 3 {
            result.push(Hotfix {
                id: r[0].trim().to_string(),
                description: r[1].trim().to_string(),
                installed_on: r[2].trim().to_string(),
            });
        }
    }
    Ok(result)
}

fn normalize_date(s: &str) -> String {
    // input seperti "11/28/2026 12:00:00 AM" atau "2026-11-28" — tampil apa adanya bila tak dikenal
    s.trim().to_string()
}

struct UpdateApp {
    hotfixes: Vec<Hotfix>,
    search: String,
    status: String,
}

impl UpdateApp {
    fn refresh(&mut self) {
        match query_hotfixes() {
            Ok(v) => {
                self.status = format!("{} hotfix terpasang terbaca dari Get-HotFix.", v.len());
                self.hotfixes = v;
            }
            Err(e) => self.status = format!("Gagal membaca hotfix: {e}"),
        }
    }
}

impl eframe::App for UpdateApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🧩 Windows Updates (Hotfix)");
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(220.0));
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let needle = self.search.to_ascii_lowercase();
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("hotfix").striped(true).show(ui, |ui| {
                    for h in ["HotFixID", "Keterangan", "Tanggal pasang"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for h in self.hotfixes.clone() {
                        if !needle.is_empty()
                            && !h.id.to_ascii_lowercase().contains(&needle)
                            && !h.description.to_ascii_lowercase().contains(&needle)
                            && !h.installed_on.to_ascii_lowercase().contains(&needle)
                        {
                            continue;
                        }
                        ui.label(egui::RichText::new(h.id).monospace().strong());
                        ui.label(&h.description);
                        ui.label(normalize_date(&h.installed_on));
                        ui.end_row();
                    }
                });
                if self.hotfixes.is_empty() {
                    ui.label("Belum ada data — klik Segarkan.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("windows-update-gui — daftar hotfix Windows via Get-HotFix. --smoke untuk tes query.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match query_hotfixes() {
            Ok(v) => {
                println!("smoke: {} hotfix terpasang", v.len());
                for h in v.iter().take(5) {
                    println!("  {} [{}] {}", h.id, h.description, normalize_date(&h.installed_on));
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = UpdateApp {
        hotfixes: Vec::new(),
        search: String::new(),
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1020.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Windows Updates", options, Box::new(move |_cc| Ok(Box::new(app))));
}
