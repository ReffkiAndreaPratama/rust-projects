//! Power Plan GUI (Windows) — lihat skema daya via `powercfg /list`
//! dan aktifkan skema pilihan (`powercfg /setactive`).
//! Contoh: power-plan-gui [--smoke]

use std::process::Command;
use tools_shared::{args, has_flag};

#[derive(Clone)]
struct PowerPlan {
    guid: String,
    name: String,
    active: bool,
}

fn parse_powercfg(text: &str) -> Vec<PowerPlan> {
    let mut out: Vec<PowerPlan> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        let Some(guid_part) = line.strip_prefix("Power Scheme GUID:") else {
            continue;
        };
        let guid_part = guid_part.trim();
        // bentuk: <guid>  (Nama Skema)  [*]
        let (guid, rest) = match guid_part.find(' ') {
            Some(i) => (&guid_part[..i], guid_part[i..].trim()),
            None => (guid_part, ""),
        };
        let name = rest
            .trim()
            .trim_start_matches('(')
            .split(')')
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        let active = line.ends_with('*');
        out.push(PowerPlan {
            guid: guid.to_string(),
            name,
            active,
        });
    }
    out
}

fn list_plans() -> Result<Vec<PowerPlan>, String> {
    if !cfg!(windows) {
        return Err("skema daya memakai powercfg (Windows saja)".into());
    }
    let out = Command::new("powercfg")
        .args(["/list"])
        .output()
        .map_err(|e| format!("gagal menjalankan powercfg: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let plans = parse_powercfg(&text);
    if plans.is_empty() {
        return Err(format!(
            "powercfg tidak menghasilkan daftar skema: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(plans)
}

fn set_active(guid: &str) -> Result<String, String> {
    let out = Command::new("powercfg")
        .args(["/setactive", guid])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(format!("Skema {guid} diaktifkan."))
    } else {
        Err(format!(
            "powercfg /setactive gagal (exit {:?}): {}",
            out.status.code(),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

struct PowerApp {
    plans: Vec<PowerPlan>,
    status: String,
}

impl PowerApp {
    fn refresh(&mut self) {
        match list_plans() {
            Ok(v) => {
                let active = v.iter().find(|p| p.active).map(|p| p.name.clone()).unwrap_or_else(|| "-".into());
                self.status = format!("{} skema daya · aktif: {active}", v.len());
                self.plans = v;
            }
            Err(e) => self.status = format!("Gagal membaca skema: {e}"),
        }
    }
}

impl eframe::App for PowerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🔋 Power Plans");
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for p in self.plans.clone() {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if p.active {
                                ui.label(egui::RichText::new("●").color(egui::Color32::GREEN));
                                ui.label(egui::RichText::new(&p.name).strong().size(16.0));
                                ui.label(egui::RichText::new("(aktif)").color(egui::Color32::GREEN));
                            } else {
                                ui.label("○");
                                ui.label(egui::RichText::new(&p.name).size(16.0));
                                if ui.button("Aktifkan").clicked() {
                                    self.status = match set_active(&p.guid) {
                                        Ok(m) => {
                                            self.refresh();
                                            m
                                        }
                                        Err(e) => e,
                                    };
                                }
                            }
                        });
                        ui.label(egui::RichText::new(&p.guid).monospace().color(egui::Color32::GRAY));
                    });
                }
                if self.plans.is_empty() {
                    ui.label("Belum ada data — klik Segarkan.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("power-plan-gui — lihat & aktifkan skema daya Windows. --smoke untuk tes daftar.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match list_plans() {
            Ok(v) => {
                println!("smoke: {} skema daya", v.len());
                for p in &v {
                    println!("  {}{} ({} {})", if p.active { "* " } else { "  " }, p.name, p.guid, if p.active { "AKTIF" } else { "" });
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = PowerApp {
        plans: Vec::new(),
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([860.0, 540.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Power Plans", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sample() {
        let sample = "Power Scheme GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (Balanced) *\nPower Scheme GUID: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (High performance)";
        let v = parse_powercfg(sample);
        assert_eq!(v.len(), 2);
        assert!(v[0].active);
        assert_eq!(v[1].name, "High performance");
    }
}
