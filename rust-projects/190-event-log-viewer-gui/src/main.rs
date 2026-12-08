//! Event Log Viewer GUI (Windows) — baca log Application/System/Security
//! lewat `wevtutil qe ... /f:text`, pilih entri untuk detailnya.
//! Log Security umumnya butuh Administrator.
//! Contoh: event-log-viewer-gui [--smoke]

use std::process::Command;
use tools_shared::{args, flag_value, has_flag};

const LOGS: [&str; 3] = ["Application", "System", "Security"];
const COUNTS: [&str; 3] = ["50", "100", "200"];

#[derive(Clone)]
struct EventEntry {
    log: String,
    source: String,
    date: String,
    event_id: String,
    level: String,
    description: String,
}

fn parse_wevtutil_text(text: &str) -> Vec<EventEntry> {
    let mut out: Vec<EventEntry> = Vec::new();
    let mut cur = EventEntry {
        log: String::new(),
        source: String::new(),
        date: String::new(),
        event_id: String::new(),
        level: String::new(),
        description: String::new(),
    };
    let mut in_desc = false;
    let mut have = false;
    let mut flush = |cur: &mut EventEntry, have: &mut bool, out: &mut Vec<EventEntry>| {
        if *have {
            out.push(cur.clone());
        }
        *cur = EventEntry {
            log: String::new(),
            source: String::new(),
            date: String::new(),
            event_id: String::new(),
            level: String::new(),
            description: String::new(),
        };
        *have = false;
    };
    for raw in text.lines() {
        let line = raw.trim();
        if let Some(v) = line.strip_prefix("Log Name:") {
            flush(&mut cur, &mut have, &mut out);
            cur.log = v.trim().to_string();
            have = true;
            in_desc = false;
            continue;
        }
        if !have {
            continue;
        }
        if in_desc {
            if !cur.description.is_empty() {
                cur.description.push('\n');
            }
            cur.description.push_str(raw);
            continue;
        }
        if let Some(v) = line.strip_prefix("Source:") {
            cur.source = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("Date:") {
            cur.date = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("Event ID:") {
            cur.event_id = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("Level:") {
            cur.level = v.trim().to_string();
        } else if line.starts_with("Description:") {
            in_desc = true;
        }
    }
    flush(&mut cur, &mut have, &mut out);
    out
}

fn query_log(log: &str, count: &str) -> Result<Vec<EventEntry>, String> {
    if !cfg!(windows) {
        return Err("membaca event log memakai wevtutil (Windows saja)".into());
    }
    let out = Command::new("wevtutil")
        .args(["qe", log, &format!("/c:{count}"), "/rd:true", "/f:text"])
        .output()
        .map_err(|e| format!("gagal menjalankan wevtutil: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    if stdout.trim().is_empty() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(format!(
            "tidak ada output dari wevtutil untuk {log} (log Security butuh Administrator?): {stderr}"
        ));
    }
    Ok(parse_wevtutil_text(&stdout))
}

fn level_color(level: &str) -> egui::Color32 {
    let l = level.to_ascii_lowercase();
    if l.contains("error") || l.contains("critical") {
        egui::Color32::RED
    } else if l.contains("warning") {
        egui::Color32::from_rgb(240, 180, 80)
    } else {
        egui::Color32::GREEN
    }
}

struct EventLogApp {
    log_idx: usize,
    count_idx: usize,
    entries: Vec<EventEntry>,
    selected: Option<usize>,
    search: String,
    status: String,
}

impl EventLogApp {
    fn load(&mut self) {
        match query_log(LOGS[self.log_idx], COUNTS[self.count_idx]) {
            Ok(v) => {
                self.status = format!("{} entri dari log {}.", v.len(), LOGS[self.log_idx]);
                self.entries = v;
                self.selected = if self.entries.is_empty() { None } else { Some(0) };
            }
            Err(e) => {
                self.entries.clear();
                self.selected = None;
                self.status = format!("Gagal membaca log: {e}");
            }
        }
    }
}

impl eframe::App for EventLogApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("📜 Event Log");
                for (i, l) in LOGS.iter().enumerate() {
                    if ui.selectable_label(self.log_idx == i, *l).clicked() {
                        self.log_idx = i;
                        self.load();
                    }
                }
                ui.label("Jumlah:");
                egui::ComboBox::from_label("").selected_text(COUNTS[self.count_idx]).show_ui(ui, |ui| {
                    for (i, c) in COUNTS.iter().enumerate() {
                        ui.selectable_value(&mut self.count_idx, i, *c);
                    }
                });
                if ui.button("↻ Muat").clicked() {
                    self.load();
                }
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(180.0));
            });
            ui.label(&self.status);
        });
        egui::SidePanel::left("list").default_width(560.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let needle = self.search.to_ascii_lowercase();
                for (i, e) in self.entries.clone().iter().enumerate() {
                    if !needle.is_empty()
                        && !e.source.to_ascii_lowercase().contains(&needle)
                        && !e.description.to_ascii_lowercase().contains(&needle)
                        && !e.event_id.contains(&needle)
                    {
                        continue;
                    }
                    let selected = self.selected == Some(i);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("●").color(level_color(&e.level)));
                        if ui.selectable_label(
                            selected,
                            format!("{} [#{}] {}", e.date, e.event_id, e.source),
                        )
                        .clicked()
                        {
                            self.selected = Some(i);
                        }
                    });
                }
                if self.entries.is_empty() {
                    ui.label("Belum ada entri — klik Muat.");
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.selected.and_then(|i| self.entries.get(i)) {
                Some(e) => {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.heading(format!("{} #{}", e.source, e.event_id));
                        ui.label(format!("Log: {}", e.log));
                        ui.label(format!("Tanggal: {}", e.date));
                        ui.label(egui::RichText::new(format!("Level: {}", e.level)).color(level_color(&e.level)));
                        ui.separator();
                        ui.label(egui::RichText::new(&e.description).monospace());
                    });
                }
                None => {
                    ui.label("Pilih entri di daftar kiri untuk detailnya.");
                }
            }
        });
    }
}

fn main() {
    let a = args();
    let start_log = flag_value(&a, "--log")
        .and_then(|v| LOGS.iter().position(|l| l.eq_ignore_ascii_case(&v)))
        .unwrap_or(0);
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("event-log-viewer-gui [--log Application|System|Security] — baca event log via wevtutil. --smoke tes query.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match query_log(LOGS[start_log], "20") {
            Ok(v) => {
                println!("smoke: {} entri dari {}", v.len(), LOGS[start_log]);
                for e in v.iter().take(4) {
                    println!("  [{}] #{} {} {}", e.level, e.event_id, e.source, e.date);
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = EventLogApp {
        log_idx: start_log,
        count_idx: 1,
        entries: Vec::new(),
        selected: None,
        search: String::new(),
        status: String::new(),
    };
    app.load();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1180.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Event Log Viewer", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sample() {
        let sample = "Log Name: Application\nSource: TestSvc\nDate: 2026-01-01 10:00:00\nEvent ID: 42\nLevel: Error\nDescription:\nSesuatu gagal\nbaris kedua\n\nLog Name: System\nSource: Svc2\nDate: 2026-01-02 11:00:00\nEvent ID: 7\nLevel: Information\nDescription:\nBaik-baik saja";
        let v = parse_wevtutil_text(sample);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].event_id, "42");
        assert!(v[0].description.contains("Sesuatu gagal"));
    }
}
