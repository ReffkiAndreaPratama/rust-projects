//! Services GUI (Windows) — daftar layanan Windows via `sc.exe queryex`,
//! cari/filter, mulai/hentikan layanan terpilih (butuh izin admin untuk kebanyakan).
//! Contoh: services-gui [--smoke]

use std::process::Command;
use tools_shared::{args, has_flag};

#[derive(Clone)]
struct ServiceInfo {
    name: String,
    display: String,
    state: String,
    state_code: u32,
    typ: String,
}

fn parse_sc_query(text: &str) -> Vec<ServiceInfo> {
    let mut out: Vec<ServiceInfo> = Vec::new();
    let mut cur = ServiceInfo {
        name: String::new(),
        display: String::new(),
        state: String::new(),
        state_code: 0,
        typ: String::new(),
    };
    let mut have = false;
    let flush = |cur: &ServiceInfo, out: &mut Vec<ServiceInfo>| {
        if !cur.name.is_empty() {
            out.push(cur.clone());
        }
    };
    for raw in text.lines() {
        let line = raw.trim();
        if let Some(v) = line.strip_prefix("SERVICE_NAME:") {
            flush(&cur, &mut out);
            cur = ServiceInfo {
                name: v.trim().to_string(),
                display: String::new(),
                state: String::new(),
                state_code: 0,
                typ: String::new(),
            };
            have = true;
            continue;
        }
        if !have {
            continue;
        }
        if let Some(v) = line.strip_prefix("DISPLAY_NAME:") {
            cur.display = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("TYPE") {
            cur.typ = v.trim_start_matches([':', ' ']).to_string();
        } else if let Some(v) = line.strip_prefix("STATE") {
            let rest = v.trim_start_matches([':', ' ']);
            let mut parts = rest.splitn(2, ' ');
            if let Some(code) = parts.next() {
                cur.state_code = code.trim().parse().unwrap_or(0);
            }
            cur.state = rest.to_string();
        }
    }
    flush(&cur, &mut out);
    out
}

fn query_services() -> Result<Vec<ServiceInfo>, String> {
    if !cfg!(windows) {
        return Err("manajemen layanan ini memakai sc.exe (Windows saja)".into());
    }
    let out = Command::new("sc.exe")
        .args(["queryex", "type=", "service", "state=", "all"])
        .output()
        .map_err(|e| format!("gagal menjalankan sc.exe: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    Ok(parse_sc_query(&text))
}

fn state_color(code: u32) -> egui::Color32 {
    match code {
        4 => egui::Color32::GREEN, // RUNNING
        1 => egui::Color32::GRAY,  // STOPPED
        2 => egui::Color32::from_rgb(240, 180, 80),
        _ => egui::Color32::LIGHT_GRAY,
    }
}

fn run_sc(action: &str, name: &str) -> Result<String, String> {
    let out = Command::new("sc.exe")
        .args([action, name])
        .output()
        .map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    if out.status.success() {
        Ok(format!(
            "sc {action} {name} berhasil.\n{}",
            stdout.lines().take(4).collect::<Vec<_>>().join("\n")
        ))
    } else {
        Err(format!(
            "sc {action} {name} gagal (exit {:?}) — kemungkinan butuh Run as Administrator:\n{}",
            out.status.code(),
            [stdout, stderr].join("\n").trim().to_string()
        ))
    }
}

struct ServicesApp {
    services: Vec<ServiceInfo>,
    search: String,
    selected: Option<String>,
    status: String,
}

impl ServicesApp {
    fn refresh(&mut self) {
        match query_services() {
            Ok(v) => {
                self.status = format!("{} layanan terbaca dari sc.exe.", v.len());
                self.services = v;
            }
            Err(e) => self.status = format!("Gagal membaca layanan: {e}"),
        }
    }
}

impl eframe::App for ServicesApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Windows Services");
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(220.0));
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
                let running = self
                    .services
                    .iter()
                    .find(|s| Some(&s.name) == self.selected.as_ref())
                    .map(|s| s.state_code == 4)
                    .unwrap_or(false);
                if ui.add_enabled(self.selected.is_some() && !running, egui::Button::new("▶ Mulai")).clicked() {
                    if let Some(name) = self.selected.clone() {
                        self.status = match run_sc("start", &name) {
                            Ok(m) => format!("{m}\n(Klik Segarkan untuk melihat status terbaru.)"),
                            Err(m) => m,
                        };
                    }
                }
                if ui.add_enabled(self.selected.is_some() && running, egui::Button::new("⏹ Hentikan")).clicked() {
                    if let Some(name) = self.selected.clone() {
                        self.status = match run_sc("stop", &name) {
                            Ok(m) => format!("{m}\n(Klik Segarkan untuk melihat status terbaru.)"),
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
                egui::Grid::new("services").striped(true).show(ui, |ui| {
                    for h in ["Status", "Nama layanan", "Nama tampil"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for s in self.services.clone() {
                        if !needle.is_empty()
                            && !s.name.to_ascii_lowercase().contains(&needle)
                            && !s.display.to_ascii_lowercase().contains(&needle)
                        {
                            continue;
                        }
                        let selected = self.selected.as_deref() == Some(s.name.as_str());
                        let dot = egui::RichText::new("●").color(state_color(s.state_code));
                        ui.label(dot);
                        if ui.selectable_label(selected, egui::RichText::new(&s.name).monospace()).clicked() {
                            self.selected = Some(s.name.clone());
                        }
                        ui.label(&s.display);
                        ui.end_row();
                    }
                });
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("services-gui — kelola layanan Windows via sc.exe (start/stop butuh admin). --smoke untuk tes query.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match query_services() {
            Ok(v) => {
                let running = v.iter().filter(|s| s.state_code == 4).count();
                println!("smoke: {} layanan, {running} sedang RUNNING", v.len());
                for s in v.iter().take(4) {
                    println!("  {} [{}] {}", s.name, s.state_code, s.display);
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = ServicesApp {
        services: Vec::new(),
        search: String::new(),
        selected: None,
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1020.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Windows Services", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sample() {
        let sample = "SERVICE_NAME: wuauserv\n        DISPLAY_NAME: Windows Update\n        TYPE               : 20  WIN32_SHARE_PROCESS\n        STATE              : 4  RUNNING";
        let v = parse_sc_query(sample);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].name, "wuauserv");
        assert_eq!(v[0].state_code, 4);
    }
}
