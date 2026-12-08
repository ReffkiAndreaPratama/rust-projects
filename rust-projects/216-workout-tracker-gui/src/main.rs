//! Workout Tracker GUI — catat latihan (set × reps × beban),
//! statistik per gerakan: volume total, beban maksimum, sesi.
//! Data di `workouts.txt`: YYYY-MM-DD \t gerakan \t set \t reps \t kg.
//! Contoh: workout-tracker-gui [--smoke]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use tools_shared::{args, flag_value, has_flag, today_string, ymd_from_days};

#[derive(Clone)]
struct Entry {
    date_days: i64,
    exercise: String,
    sets: u32,
    reps: u32,
    weight: f64,
}

fn fmt_day(days: i64) -> String {
    let (y, m, d) = ymd_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn volume(e: &Entry) -> f64 {
    e.sets as f64 * e.reps as f64 * e.weight
}

fn load_entries(path: &Path) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    if let Ok(text) = fs::read_to_string(path) {
        for line in text.lines() {
            let p: Vec<&str> = line.split('\t').collect();
            if p.len() >= 5 {
                if let Some(days) = tools_shared::parse_date(p[0].trim()) {
                    out.push(Entry {
                        date_days: days,
                        exercise: p[1].trim().to_string(),
                        sets: p[2].trim().parse().unwrap_or(0),
                        reps: p[3].trim().parse().unwrap_or(0),
                        weight: p[4].trim().parse().unwrap_or(0.0),
                    });
                }
            }
        }
    }
    out.sort_by_key(|e| e.date_days);
    out
}

fn save_entries(path: &Path, entries: &[Entry]) -> Result<(), String> {
    let mut text = String::new();
    for e in entries {
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            fmt_day(e.date_days),
            e.exercise,
            e.sets,
            e.reps,
            e.weight as i64
        ));
    }
    fs::write(path, text).map_err(|e| format!("gagal menyimpan {}: {e}", path.display()))
}

#[derive(Clone)]
struct ExerciseStats {
    sessions: usize,
    total_sets: u32,
    total_volume: f64,
    max_weight: f64,
    last_days: i64,
}

fn stats_by_exercise(entries: &[Entry]) -> BTreeMap<String, ExerciseStats> {
    let mut map: BTreeMap<String, ExerciseStats> = BTreeMap::new();
    for e in entries {
        let s = map.entry(e.exercise.clone()).or_insert(ExerciseStats {
            sessions: 0,
            total_sets: 0,
            total_volume: 0.0,
            max_weight: 0.0,
            last_days: e.date_days,
        });
        s.sessions += 1;
        s.total_sets += e.sets;
        s.total_volume += volume(e);
        s.max_weight = s.max_weight.max(e.weight);
        s.last_days = s.last_days.max(e.date_days);
    }
    map
}

struct WorkoutApp {
    file: String,
    entries: Vec<Entry>,
    form_date: String,
    form_exercise: String,
    form_sets: String,
    form_reps: String,
    form_weight: String,
    status: String,
}

impl WorkoutApp {
    fn persist(&mut self) {
        if let Err(e) = save_entries(Path::new(&self.file), &self.entries) {
            self.status = e;
        }
    }
}

impl eframe::App for WorkoutApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let stats = stats_by_exercise(&self.entries);
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🏋️ Workout Tracker");
                ui.label(format!("{} sesi tercatat", self.entries.len()));
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.form_date).desired_width(110.0).hint_text("YYYY-MM-DD"));
                ui.add(egui::TextEdit::singleline(&mut self.form_exercise).desired_width(180.0).hint_text("Bench Press"));
                ui.add(egui::TextEdit::singleline(&mut self.form_sets).desired_width(60.0).hint_text("Set"));
                ui.add(egui::TextEdit::singleline(&mut self.form_reps).desired_width(60.0).hint_text("Reps"));
                ui.add(egui::TextEdit::singleline(&mut self.form_weight).desired_width(80.0).hint_text("Kg"));
                if ui.button("➕ Catat latihan").clicked() {
                    let days = tools_shared::parse_date(self.form_date.trim());
                    let sets: u32 = self.form_sets.trim().parse().unwrap_or(0);
                    let reps: u32 = self.form_reps.trim().parse().unwrap_or(0);
                    let weight: f64 = self.form_weight.trim().parse().unwrap_or(0.0);
                    match days {
                        Some(d) if sets > 0 && reps > 0 && !self.form_exercise.trim().is_empty() => {
                            self.entries.push(Entry {
                                date_days: d,
                                exercise: self.form_exercise.trim().to_string(),
                                sets,
                                reps,
                                weight,
                            });
                            self.entries.sort_by_key(|e| e.date_days);
                            self.persist();
                            self.status = "Latihan dicatat.".into();
                        }
                        _ => self.status = "Tanggal (YYYY-MM-DD), gerakan, set & reps wajib valid.".into(),
                    }
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.heading("Statistik per gerakan");
                    egui::Grid::new("wstats").striped(true).show(ui, |ui| {
                        for h in ["Gerakan", "Sesi", "Total set", "Volume (kg)", "Max (kg)", "Terakhir"] {
                            ui.label(egui::RichText::new(h).strong());
                        }
                        ui.end_row();
                        for (name, s) in &stats {
                            ui.label(egui::RichText::new(name).strong());
                            ui.label(s.sessions.to_string());
                            ui.label(s.total_sets.to_string());
                            ui.label(format!("{:.0}", s.total_volume));
                            ui.label(format!("{:.0}", s.max_weight));
                            ui.label(fmt_day(s.last_days));
                            ui.end_row();
                        }
                    });
                    if stats.is_empty() {
                        ui.label("Belum ada data.");
                    }
                });
                ui.separator();
                ui.vertical(|ui| {
                    ui.heading("Latihan terbaru");
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for e in self.entries.iter().rev().take(30) {
                            ui.label(format!(
                                "{} — {} {}x{} @ {}kg",
                                fmt_day(e.date_days),
                                e.exercise,
                                e.sets,
                                e.reps,
                                e.weight as i64
                            ));
                        }
                    });
                });
            });
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "workouts.txt".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("workout-tracker-gui [--file DATA] — log latihan + statistik volume/PR. --smoke tes hitung.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let today = tools_shared::today_days();
        let sample = vec![
            Entry { date_days: today - 7, exercise: "Squat".into(), sets: 4, reps: 8, weight: 60.0 },
            Entry { date_days: today, exercise: "Squat".into(), sets: 4, reps: 8, weight: 65.0 },
            Entry { date_days: today, exercise: "Bench Press".into(), sets: 3, reps: 10, weight: 40.0 },
        ];
        let tmp = std::env::temp_dir().join("batch10-workout-smoke.txt");
        match save_entries(&tmp, &sample) {
            Ok(()) => {
                let loaded = load_entries(&tmp);
                let stats = stats_by_exercise(&loaded);
                println!("smoke: {} entri dimuat ulang", loaded.len());
                for (name, s) in &stats {
                    println!(
                        "  {}: {} sesi, volume {:.0} kg, max {:.0} kg, terakhir {}",
                        name,
                        s.sessions,
                        s.total_volume,
                        s.max_weight,
                        fmt_day(s.last_days)
                    );
                }
                let _ = fs::remove_file(&tmp);
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let app = WorkoutApp {
        entries: load_entries(Path::new(&file)),
        file,
        form_date: today_string(),
        form_exercise: String::new(),
        form_sets: "4".into(),
        form_reps: "10".into(),
        form_weight: "20".into(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1120.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Workout Tracker", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_math() {
        let entries = vec![
            Entry { date_days: 100, exercise: "Squat".into(), sets: 2, reps: 5, weight: 50.0 },
            Entry { date_days: 101, exercise: "Squat".into(), sets: 1, reps: 5, weight: 60.0 },
        ];
        let stats = stats_by_exercise(&entries);
        let s = &stats["Squat"];
        assert_eq!(s.sessions, 2);
        assert!((s.total_volume - 800.0).abs() < 1e-9);
        assert_eq!(s.max_weight, 60.0);
    }
}
