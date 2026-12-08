//! Calendar Planner GUI — kalender bulanan dengan acara per tanggal (JSON).
//! Contoh: calendar-planner [--smoke]

use std::collections::BTreeMap;
use std::fs;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value, days_from_ymd, today_string};

const MONTH_NAMES: [&str; 12] = [
    "Januari", "Februari", "Maret", "April", "Mei", "Juni", "Juli", "Agustus", "September",
    "Oktober", "November", "Desember",
];

fn load_events(file: &str) -> BTreeMap<String, Vec<String>> {
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    if let Ok(text) = fs::read_to_string(file) {
        if let Ok(JsonValue::Obj(pairs)) = parse(&text) {
            for (date, vals) in pairs {
                if let JsonValue::Arr(items) = vals {
                    map.insert(
                        date,
                        items.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect(),
                    );
                }
            }
        }
    }
    map
}

fn save_events(file: &str, events: &BTreeMap<String, Vec<String>>) {
    let pairs: Vec<(String, JsonValue)> = events
        .iter()
        .map(|(d, items)| {
            (
                d.clone(),
                JsonValue::Arr(items.iter().map(|s| JsonValue::Str(s.clone())).collect()),
            )
        })
        .collect();
    let _ = fs::write(file, JsonValue::Obj(pairs).to_pretty(0));
}

fn dim(y: i64, m: i64) -> i64 {
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    days_from_ymd(ny, nm, 1) - days_from_ymd(y, m, 1)
}

struct PlannerApp {
    file: String,
    events: BTreeMap<String, Vec<String>>,
    view_y: i64,
    view_m: i64,
    selected: String,
    new_event: String,
    status: String,
}

impl PlannerApp {
    fn date_str(&self, day: i64) -> String {
        format!("{:04}-{:02}-{:02}", self.view_y, self.view_m, day)
    }
}

impl eframe::App for PlannerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Calendar Planner");
                if ui.button("◀").clicked() {
                    if self.view_m == 1 {
                        self.view_m = 12;
                        self.view_y -= 1;
                    } else {
                        self.view_m -= 1;
                    }
                }
                ui.label(egui::RichText::new(format!(
                    "{} {}",
                    MONTH_NAMES[(self.view_m - 1) as usize],
                    self.view_y
                ))
                .size(18.0)
                .strong());
                if ui.button("▶").clicked() {
                    if self.view_m == 12 {
                        self.view_m = 1;
                        self.view_y += 1;
                    } else {
                        self.view_m += 1;
                    }
                }
                ui.label(&self.status);
            });
        });
        egui::SidePanel::right("events").default_width(320.0).show(ctx, |ui| {
            ui.heading(format!("Acara: {}", self.selected));
            let day_events = self.events.get(&self.selected).cloned().unwrap_or_default();
            let mut delete_idx: Option<usize> = None;
            for (i, ev) in day_events.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("• {ev}"));
                    if ui.small_button("🗑").clicked() {
                        delete_idx = Some(i);
                    }
                });
            }
            if day_events.is_empty() {
                ui.label("Tidak ada acara di tanggal ini.");
            }
            if let Some(i) = delete_idx {
                if let Some(list) = self.events.get_mut(&self.selected) {
                    if i < list.len() {
                        list.remove(i);
                    }
                    if list.is_empty() {
                        self.events.remove(&self.selected.clone());
                    }
                }
                save_events(&self.file, &self.events);
            }
            ui.separator();
            ui.add(
                egui::TextEdit::singleline(&mut self.new_event)
                    .desired_width(240.0)
                    .hint_text("Acara baru..."),
            );
            if ui.button("＋ Tambah acara").clicked() {
                let text = self.new_event.trim().to_string();
                if !text.is_empty() {
                    self.events.entry(self.selected.clone()).or_default().push(text);
                    self.new_event.clear();
                    save_events(&self.file, &self.events);
                    self.status = "Acara disimpan.".into();
                }
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            for name in ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"] {
                ui.label(egui::RichText::new(name).strong());
                ui.label("  ");
            }
            ui.end_row();
            let first = days_from_ymd(self.view_y, self.view_m, 1);
            let lead = (first + 3).rem_euclid(7) as usize;
            for _ in 0..lead {
                ui.label("     ");
            }
            let today_s = today_string();
            let dimv = dim(self.view_y, self.view_m);
            for day in 1..=dimv {
                let ds = self.date_str(day);
                let has_event = self.events.get(&ds).map(|v| !v.is_empty()).unwrap_or(false);
                let label = if ds == today_s {
                    format!("*{day}")
                } else if has_event {
                    format!("{day} ●")
                } else {
                    day.to_string()
                };
                let mut btn = egui::Button::new(label).min_size(egui::vec2(44.0, 36.0));
                if ds == self.selected {
                    btn = btn.fill(egui::Color32::from_rgb(45, 80, 140));
                }
                if ui.add(btn).clicked() {
                    self.selected = ds;
                }
                if (lead as i64 + day) % 7 == 0 {
                    ui.end_row();
                }
            }
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "planner.json".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("calendar-planner — planner bulanan GUI (acara per tanggal, JSON). --smoke untuk tes.");
        return;
    }
    let events = load_events(&file);
    if a.iter().any(|x| x == "--smoke") {
        let total: usize = events.values().map(|v| v.len()).sum();
        println!("smoke: {total} acara di {} tanggal ({file})", events.len());
        return;
    }
    let today_s = today_string();
    let tp: Vec<i64> = today_s.split('-').filter_map(|s| s.parse().ok()).collect();
    let (vy, vm) = if tp.len() == 3 { (tp[0], tp[1]) } else { (2026, 12) };
    let app = PlannerApp {
        file,
        events,
        view_y: vy,
        view_m: vm,
        selected: today_s,
        new_event: String::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Calendar Planner",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
