//! Firewall Rules GUI (Windows) — daftar aturan Windows Firewall via
//! `netsh advfirewall firewall show rule`, aktifkan/nonaktifkan terpilih
//! (butuh Administrator). Contoh: firewall-rules-gui [--smoke]

use std::process::Command;
use tools_shared::{args, has_flag};

#[derive(Clone)]
struct Rule {
    name: String,
    enabled: String, // Yes/No
    direction: String,
    action: String,
    program: String,
}

fn parse_netsh(text: &str) -> Vec<Rule> {
    let mut out: Vec<Rule> = Vec::new();
    let mut cur = Rule {
        name: String::new(),
        enabled: String::new(),
        direction: String::new(),
        action: String::new(),
        program: String::new(),
    };
    let mut have = false;
    let mut flush = |cur: &mut Rule, have: &mut bool, out: &mut Vec<Rule>| {
        if *have && !cur.name.is_empty() {
            out.push(cur.clone());
        }
        *cur = Rule {
            name: String::new(),
            enabled: String::new(),
            direction: String::new(),
            action: String::new(),
            program: String::new(),
        };
        *have = false;
    };
    for raw in text.lines() {
        let line = raw.trim();
        if let Some(v) = line.strip_prefix("Rule Name:") {
            flush(&mut cur, &mut have, &mut out);
            cur.name = v.trim().to_string();
            have = true;
            continue;
        }
        if !have {
            continue;
        }
        if let Some(v) = line.strip_prefix("Enabled:") {
            cur.enabled = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("Direction:") {
            cur.direction = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("Action:") {
            cur.action = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("Program:") {
            cur.program = v.trim().to_string();
        }
    }
    flush(&mut cur, &mut have, &mut out);
    out
}

fn query_rules() -> Result<Vec<Rule>, String> {
    if !cfg!(windows) {
        return Err("aturan firewall memakai netsh (Windows saja)".into());
    }
    let out = Command::new("netsh")
        .args(["advfirewall", "firewall", "show", "rule", "name=all"])
        .output()
        .map_err(|e| format!("gagal menjalankan netsh: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if text.trim().is_empty() {
        return Err(format!(
            "netsh tidak menghasilkan output: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(parse_netsh(&text))
}

fn set_enabled(name: &str, enable: bool) -> Result<String, String> {
    let flag = if enable { "yes" } else { "no" };
    let out = Command::new("netsh")
        .args([
            "advfirewall", "firewall", "set", "rule", &format!("name={name}"),
            "new", &format!("enable={flag}"),
        ])
        .output()
        .map_err(|e| e.to_string())?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
    .trim()
    .to_string();
    if out.status.success() && !text.to_ascii_lowercase().contains("no rules") && !text.to_ascii_lowercase().contains("tidak ada") {
        Ok(format!("Aturan '{name}' jadi {}.", if enable { "aktif" } else { "nonaktif" }))
    } else {
        Err(format!(
            "netsh set rule gagal (exit {:?}) — kemungkinan butuh Administrator:\n{text}",
            out.status.code()
        ))
    }
}

struct FirewallApp {
    rules: Vec<Rule>,
    search: String,
    only_enabled: bool,
    selected: Option<String>,
    status: String,
}

impl FirewallApp {
    fn refresh(&mut self) {
        match query_rules() {
            Ok(v) => {
                let enabled = v.iter().filter(|r| r.enabled.eq_ignore_ascii_case("yes")).count();
                self.status = format!("{} aturan terbaca, {enabled} aktif.", v.len());
                self.rules = v;
            }
            Err(e) => self.status = format!("Gagal membaca aturan: {e}"),
        }
    }
}

impl eframe::App for FirewallApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🧱 Firewall Rules");
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(220.0));
                ui.checkbox(&mut self.only_enabled, "Hanya aktif");
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
                if ui.add_enabled(self.selected.is_some(), egui::Button::new("▶ Aktifkan")).clicked() {
                    if let Some(name) = self.selected.clone() {
                        self.status = match set_enabled(&name, true) {
                            Ok(m) => format!("{m} Klik Segarkan untuk status terbaru."),
                            Err(m) => m,
                        };
                    }
                }
                if ui.add_enabled(self.selected.is_some(), egui::Button::new("⏸ Nonaktifkan")).clicked() {
                    if let Some(name) = self.selected.clone() {
                        self.status = match set_enabled(&name, false) {
                            Ok(m) => format!("{m} Klik Segarkan untuk status terbaru."),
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
                egui::Grid::new("rules").striped(true).show(ui, |ui| {
                    for h in ["Aktif", "Aturan", "Arah", "Aksi", "Program"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for r in self.rules.clone() {
                        let is_on = r.enabled.eq_ignore_ascii_case("yes");
                        if self.only_enabled && !is_on {
                            continue;
                        }
                        if !needle.is_empty()
                            && !r.name.to_ascii_lowercase().contains(&needle)
                            && !r.program.to_ascii_lowercase().contains(&needle)
                        {
                            continue;
                        }
                        let selected = self.selected.as_deref() == Some(r.name.as_str());
                        let dot = egui::RichText::new(if is_on { "●" } else { "○" }).color(if is_on { egui::Color32::GREEN } else { egui::Color32::GRAY });
                        ui.label(dot);
                        if ui.selectable_label(selected, &r.name).clicked() {
                            self.selected = Some(r.name.clone());
                        }
                        ui.label(format!("{} ({})", r.direction, r.enabled));
                        let acol = if r.action.eq_ignore_ascii_case("allow") { egui::Color32::GREEN } else { egui::Color32::RED };
                        ui.label(egui::RichText::new(&r.action).color(acol));
                        let mut prog = r.program.clone();
                        if prog.chars().count() > 48 {
                            prog = format!("{}…", prog.chars().take(48).collect::<String>());
                        }
                        ui.label(egui::RichText::new(prog).monospace());
                        ui.end_row();
                    }
                });
                if self.rules.is_empty() {
                    ui.label("Belum ada data — klik Segarkan.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("firewall-rules-gui — daftar & toggle aturan Windows Firewall (admin). --smoke untuk tes query.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match query_rules() {
            Ok(v) => {
                let enabled = v.iter().filter(|r| r.enabled.eq_ignore_ascii_case("yes")).count();
                println!("smoke: {} aturan, {enabled} aktif", v.len());
                for r in v.iter().take(4) {
                    println!("  [{}] {} ({}/{})", r.enabled, r.name, r.direction, r.action);
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = FirewallApp {
        rules: Vec::new(),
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
    let _ = eframe::run_native("Firewall Rules", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sample() {
        let sample = "Rule Name: BlockThing\nEnabled: Yes\nDirection: In\nAction: Block\nProgram: C:\\x.exe\n\nRule Name: AllowThing\nEnabled: No\nDirection: Out\nAction: Allow";
        let v = parse_netsh(sample);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].action, "Block");
        assert_eq!(v[1].enabled, "No");
    }
}
