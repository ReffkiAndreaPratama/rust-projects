//! Habit Tracker GUI — kalender bulanan per kebiasaan, klik tanggal untuk centang.
//! Format data sama dengan habit-tracker CLI: nama|target|tanggal,...
//! Contoh: habit-tracker-gui [habits.txt]

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use tools_shared::{args, days_from_ymd, days_since_epoch, parse_date, today_string, write_lines, ymd_from_days};

#[derive(Clone)]
struct Habit {
    name: String,
    target: usize,
    dates: Vec<i64>,
}

fn load_habits(file: &str) -> Vec<Habit> {
    match fs::read_to_string(file) {
        Ok(text) => text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .filter_map(|l| {
                let p: Vec<&str> = l.split('|').collect();
                match p.len() {
                    1 => Some(Habit { name: p[0].into(), target: 7, dates: vec![] }),
                    2 => Some(Habit {
                        name: p[0].into(),
                        target: 7,
                        dates: p[1].split(',').filter_map(parse_date).collect(),
                    }),
                    _ => Some(Habit {
                        name: p[0].into(),
                        target: p[1].parse().unwrap_or(7),
                        dates: p[2].split(',').filter_map(parse_date).collect(),
                    }),
                }
            })
            .collect(),
        Err(_) => Vec::new(),
    }
}

fn save_habits(file: &str, habits: &[Habit]) {
    let lines: Vec<String> = habits
        .iter()
        .map(|h| {
            let dates: Vec<String> = h
                .dates
                .iter()
                .map(|&d| {
                    let (y, m, dd) = ymd_from_days(d);
                    format!("{y:04}-{m:02}-{dd:02}")
                })
                .collect();
            format!("{}|{}|{}", h.name, h.target, dates.join(","))
        })
        .collect();
    let _ = write_lines(Path::new(file), &lines);
}

fn current_streak(dates: &[i64]) -> usize {
    let set: HashSet<i64> = dates.iter().copied().collect();
    let today = days_since_epoch();
    let mut day = if set.contains(&today) {
        today
    } else if set.contains(&(today - 1)) {
        today - 1
    } else {
        return 0;
    };
    let mut n = 0;
    while set.contains(&day) {
        n += 1;
        day -= 1;
    }
    n
}

const MONTH_NAMES: [&str; 12] = [
    "Januari", "Februari", "Maret", "April", "Mei", "Juni", "Juli", "Agustus", "September",
    "Oktober", "November", "Desember",
];

struct HabitApp {
    file: String,
    habits: Vec<Habit>,
    selected: usize,
    view_y: i64,
    view_m: i64,
    status: String,
}

impl HabitApp {
    fn dim(y: i64, m: i64) -> i64 {
        let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
        days_from_ymd(ny, nm, 1) - days_from_ymd(y, m, 1)
    }
}

impl eframe::App for HabitApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("◀ Bulan lalu").clicked() {
                    if self.view_m == 1 {
                        self.view_m = 12;
                        self.view_y -= 1;
                    } else {
                        self.view_m -= 1;
                    }
                }
                ui.heading(format!("{} {}", MONTH_NAMES[(self.view_m - 1) as usize], self.view_y));
                if ui.button("Bulan depan ▶").clicked() {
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
        egui::SidePanel::left("habits").default_width(230.0).show(ctx, |ui| {
            ui.heading("Kebiasaan");
            if self.habits.is_empty() {
                ui.label("Belum ada kebiasaan di file data.");
            }
            for (i, h) in self.habits.clone().iter().enumerate() {
                let label = format!("{} (streak {})", h.name, current_streak(&h.dates));
                if ui.selectable_label(self.selected == i, label).clicked() {
                    self.selected = i;
                }
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.habits.is_empty() {
                ui.label("Tambahkan kebiasaan lewat CLI habit-tracker, atau file habits.txt.");
                return;
            }
            ui.label(egui::RichText::new(format!(
                "Klik tanggal untuk centang/batalkan: {}",
                self.habits[self.selected.min(self.habits.len() - 1)].name
            )).strong());
            let habit = self.habits[self.selected.min(self.habits.len() - 1)].clone();
            for name in ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"] {
                ui.label(egui::RichText::new(name).strong());
                ui.label(" ");
            }
            ui.end_row();
            let first_days = days_from_ymd(self.view_y, self.view_m, 1);
            let lead = (first_days + 3).rem_euclid(7) as usize; // 0=Senin
            let dim = HabitApp::dim(self.view_y, self.view_m);
            let today_days = days_since_epoch();
            let checked: HashSet<i64> = habit.dates.iter().copied().collect();
            for _ in 0..lead {
                ui.label("    ");
            }
            for day in 1..=dim {
                let date_days = days_from_ymd(self.view_y, self.view_m, day);
                let is_checked = checked.contains(&date_days);
                let is_today = date_days == today_days;
                let text = if is_today { format!("*{day}") } else { day.to_string() };
                let mut btn = egui::Button::new(text);
                if is_checked {
                    btn = btn.fill(egui::Color32::from_rgb(70, 160, 80));
                }
                if ui.add(btn).clicked() {
                    if let Some(h) = self.habits.get_mut(self.selected) {
                        if h.dates.contains(&date_days) {
                            h.dates.retain(|&d| d != date_days);
                        } else {
                            h.dates.push(date_days);
                            h.dates.sort_unstable();
                        }
                    }
                    save_habits(&self.file, &self.habits);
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
    let file = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| "habits.txt".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("habit-tracker-gui [habits.txt] — kalender kebiasaan GUI. --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let habits = load_habits(&file);
        println!("smoke: {} kebiasaan di {file}", habits.len());
        for h in &habits {
            println!("  {} streak {} ({} centang)", h.name, current_streak(&h.dates), h.dates.len());
        }
        return;
    }
    let (vy, vm) = {
        let t = today_string();
        let p: Vec<i64> = t.split('-').filter_map(|s| s.parse().ok()).collect();
        if p.len() == 3 { (p[0], p[1]) } else { (2026, 12) }
    };
    let app = HabitApp {
        file: file.clone(),
        habits: load_habits(&file),
        selected: 0,
        view_y: vy,
        view_m: vm,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([880.0, 620.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Habit Tracker",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
