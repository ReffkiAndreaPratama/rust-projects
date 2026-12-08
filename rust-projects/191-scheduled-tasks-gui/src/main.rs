//! Scheduled Tasks GUI (Windows) — daftar tugas terjadwal via
//! `schtasks /query /fo LIST /v`, aktifkan/nonaktifkan tugas terpilih
//! (umumnya butuh Administrator). Contoh: scheduled-tasks-gui [--smoke]

use std::process::Command;
use tools_shared::{args, has_flag};

#[derive(Clone)]
struct TaskInfo {
    name: String,
    next_run: String,
    status: String,
    schedule: String,
}

fn parse_schtasks_list(text: &str) -> Vec<TaskInfo> {
    let mut out: Vec<TaskInfo> = Vec::new();
    let mut cur = TaskInfo {
        name: String::new(),
        next_run: String::new(),
        status: String::new(),
        schedule: String::new(),
    };
    let mut have = false;
    let mut flush = |cur: &mut TaskInfo, have: &mut bool, out: &mut Vec<TaskInfo>| {
        if *have && !cur.name.is_empty() {
            out.push(cur.clone());
        }
        *cur = TaskInfo {
            name: String::new(),
            next_run: String::new(),
            status: String::new(),
            schedule: String::new(),
        };
        *have = false;
    };
    for raw in text.lines() {
        let line = raw.trim();
        if let Some(v) = line.strip_prefix("TaskName:") {
            flush(&mut cur, &mut have, &mut out);
            cur.name = v.trim().to_string();
            have = true;
            continue;
        }
        if !have {
            continue;
        }
        if let Some(v) = line.strip_prefix("Next Run Time:") {
            cur.next_run = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("Status:") {
            cur.status = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("Schedule Type:") {
            cur.schedule = v.trim().to_string();
        }
    }
    flush(&mut cur, &mut have, &mut out);
    out
}

fn query_tasks() -> Result<Vec<TaskInfo>, String> {
    if !cfg!(windows) {
        return Err("daftar tugas terjadwal memakai schtasks (Windows saja)".into());
    }
    let out = Command::new("schtasks")
        .args(["/query", "/fo", "LIST", "/v"])
        .output()
        .map_err(|e| format!("gagal menjalankan schtasks: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if text.trim().is_empty() {
        return Err(format!(
            "schtasks tidak menghasilkan output: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(parse_schtasks_list(&text))
}

fn run_change(name: &str, enable: bool) -> Result<String, String> {
    let flag = if enable { "/enable" } else { "/disable" };
    let out = Command::new("schtasks")
        .args(["/change", "/tn", name, flag])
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
        Ok(format!("{name}: {}", if enable { "diaktifkan" } else { "dinonaktifkan" }))
    } else {
        Err(format!(
            "schtasks /change gagal (exit {:?}) — kemungkinan butuh Administrator:\n{text}",
            out.status.code()
        ))
    }
}

struct TasksApp {
    tasks: Vec<TaskInfo>,
    search: String,
    selected: Option<String>,
    status: String,
}

impl TasksApp {
    fn refresh(&mut self) {
        match query_tasks() {
            Ok(v) => {
                self.status = format!("{} tugas terjadwal terbaca.", v.len());
                self.tasks = v;
            }
            Err(e) => self.status = format!("Gagal membaca tugas: {e}"),
        }
    }
}

impl eframe::App for TasksApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("⏰ Scheduled Tasks");
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(220.0));
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
                if ui.add_enabled(self.selected.is_some(), egui::Button::new("▶ Aktifkan")).clicked() {
                    if let Some(name) = self.selected.clone() {
                        self.status = match run_change(&name, true) {
                            Ok(m) => format!("{m}. Klik Segarkan untuk status terbaru."),
                            Err(m) => m,
                        };
                    }
                }
                if ui.add_enabled(self.selected.is_some(), egui::Button::new("⏸ Nonaktifkan")).clicked() {
                    if let Some(name) = self.selected.clone() {
                        self.status = match run_change(&name, false) {
                            Ok(m) => format!("{m}. Klik Segarkan untuk status terbaru."),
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
                egui::Grid::new("tasks").striped(true).show(ui, |ui| {
                    for h in ["Tugas", "Jadwal berikutnya", "Status", "Tipe jadwal"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for t in self.tasks.clone() {
                        if !needle.is_empty() && !t.name.to_ascii_lowercase().contains(&needle) {
                            continue;
                        }
                        let selected = self.selected.as_deref() == Some(t.name.as_str());
                        if ui.selectable_label(selected, egui::RichText::new(&t.name).monospace()).clicked() {
                            self.selected = Some(t.name.clone());
                        }
                        ui.label(&t.next_run);
                        let status_col = if t.status.eq_ignore_ascii_case("Ready") {
                            egui::Color32::GREEN
                        } else if t.status.eq_ignore_ascii_case("Disabled") {
                            egui::Color32::RED
                        } else {
                            egui::Color32::LIGHT_GRAY
                        };
                        ui.label(egui::RichText::new(&t.status).color(status_col));
                        ui.label(&t.schedule);
                        ui.end_row();
                    }
                });
                if self.tasks.is_empty() {
                    ui.label("Belum ada data — klik Segarkan.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("scheduled-tasks-gui — daftar & aktif/nonaktifkan tugas terjadwal (schtasks). --smoke untuk tes query.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match query_tasks() {
            Ok(v) => {
                println!("smoke: {} tugas terjadwal", v.len());
                for t in v.iter().take(5) {
                    println!("  {} [{}] next={}", t.name, t.status, t.next_run);
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = TasksApp {
        tasks: Vec::new(),
        search: String::new(),
        selected: None,
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1180.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Scheduled Tasks", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sample() {
        let sample = "TaskName: \\Backup\nNext Run Time: 1/1/2027 9:00 AM\nStatus: Ready\nSchedule Type: Daily\n\nTaskName: \\Update\nNext Run Time: N/A\nStatus: Disabled\nSchedule Type: Once";
        let v = parse_schtasks_list(sample);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].status, "Ready");
        assert_eq!(v[1].name, "\\Update");
    }
}
