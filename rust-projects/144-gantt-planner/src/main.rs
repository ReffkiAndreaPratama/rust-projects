//! Gantt Planner GUI — garis waktu proyek per tugas dengan progres.
//! Data JSON lokal. Contoh: gantt-planner [--smoke]

use std::fs;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, days_from_ymd, flag_value, parse_date, today_string, ymd_from_days};

#[derive(Clone)]
struct Task {
    name: String,
    start: String,
    end: String,
    progress: i32, // 0..100
}

fn load_tasks(file: &str) -> Vec<Task> {
    match fs::read_to_string(file) {
        Ok(text) => match parse(&text) {
            Ok(JsonValue::Arr(items)) => items
                .iter()
                .map(|it| Task {
                    name: it.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    start: it.get("start").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    end: it.get("end").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    progress: it.get("progress").and_then(|v| v.as_f64()).unwrap_or(0.0) as i32,
                })
                .collect(),
            _ => Vec::new(),
        },
        Err(_) => Vec::new(),
    }
}

fn save_tasks(file: &str, tasks: &[Task]) {
    let arr = JsonValue::Arr(
        tasks
            .iter()
            .map(|t| {
                JsonValue::Obj(vec![
                    ("name".into(), JsonValue::Str(t.name.clone())),
                    ("start".into(), JsonValue::Str(t.start.clone())),
                    ("end".into(), JsonValue::Str(t.end.clone())),
                    ("progress".into(), JsonValue::Num(t.progress as f64)),
                ])
            })
            .collect(),
    );
    let _ = fs::write(file, arr.to_pretty(0));
}

struct GanttApp {
    file: String,
    tasks: Vec<Task>,
    f_name: String,
    f_start: String,
    f_end: String,
    f_progress: String,
    status: String,
}

impl GanttApp {
    fn add_task(&mut self) {
        if self.f_name.trim().is_empty() {
            self.status = "Nama tugas wajib diisi.".into();
            return;
        }
        if parse_date(self.f_start.trim()).is_none() || parse_date(self.f_end.trim()).is_none() {
            self.status = "Tanggal harus format YYYY-MM-DD.".into();
            return;
        }
        let progress: i32 = self.f_progress.trim().parse().unwrap_or(0).clamp(0, 100);
        self.tasks.push(Task {
            name: self.f_name.trim().to_string(),
            start: self.f_start.trim().to_string(),
            end: self.f_end.trim().to_string(),
            progress,
        });
        save_tasks(&self.file, &self.tasks);
        self.status = format!("Tugas {} ditambahkan.", self.f_name.trim());
        self.f_name.clear();
    }
}

impl eframe::App for GanttApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Gantt Planner");
                ui.label(format!("{} tugas · file {}", self.tasks.len(), self.file));
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.f_name).desired_width(170.0).hint_text("nama tugas"));
                ui.add(egui::TextEdit::singleline(&mut self.f_start).desired_width(110.0).hint_text("2026-01-01"));
                ui.add(egui::TextEdit::singleline(&mut self.f_end).desired_width(110.0).hint_text("2026-02-01"));
                ui.add(egui::TextEdit::singleline(&mut self.f_progress).desired_width(60.0).hint_text("%"));
                if ui.button("＋ Tambah").clicked() {
                    self.add_task();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let parsed: Vec<(Task, i64, i64)> = self
                .tasks
                .iter()
                .filter_map(|t| {
                    let (s, e) = (parse_date(&t.start)?, parse_date(&t.end)?);
                    Some((t.clone(), s, e))
                })
                .collect();
            if parsed.is_empty() {
                ui.label("Tambah tugas dengan tanggal YYYY-MM-DD untuk melihat garis waktunya.");
                return;
            }
            let min_d = parsed.iter().map(|(_, s, _)| *s).min().unwrap_or(0);
            let max_d = parsed.iter().map(|(_, _, e)| *e).max().unwrap_or(min_d + 1);
            let span = (max_d - min_d).max(1) as f32;
            let today_d = parse_date(&today_string()).unwrap_or(min_d);
            let rows_height = (parsed.len() * 36) as f32 + 30.0;
            let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), rows_height), egui::Sense::hover());
            let painter = ui.painter_at(rect);
            let label_w = 180.0f32;
            let plot_x0 = rect.min.x + label_w;
            let plot_w = rect.width() - label_w - 60.0;
            let x_for = |d: i64| plot_x0 + (d - min_d) as f32 / span * plot_w;

            // garis bulan
            let (mut cy, cm0, _d0) = ymd_from_days(min_d);
            let mut cm = cm0 as i64;
            loop {
                let month_start = days_from_ymd(cy, cm, 1);
                if month_start > max_d {
                    break;
                }
                let x = x_for(month_start.max(min_d));
                painter.line_segment(
                    [egui::pos2(x, rect.min.y + 22.0), egui::pos2(x, rect.max.y)],
                    egui::Stroke::new(1.0, egui::Color32::from_rgb(70, 75, 85)),
                );
                painter.text(
                    egui::pos2(x + 2.0, rect.min.y + 10.0),
                    egui::Align2::LEFT_CENTER,
                    format!("{cy}-{:02}", cm),
                    egui::FontId::proportional(11.0),
                    egui::Color32::GRAY,
                );
                if cm == 12 {
                    cm = 1;
                    cy += 1;
                } else {
                    cm += 1;
                }
            }
            // hari ini
            if today_d >= min_d && today_d <= max_d {
                let x = x_for(today_d);
                painter.line_segment(
                    [egui::pos2(x, rect.min.y + 22.0), egui::pos2(x, rect.max.y)],
                    egui::Stroke::new(2.0, egui::Color32::from_rgb(240, 90, 90)),
                );
            }
            for (i, (task, s, e)) in parsed.iter().enumerate() {
                let y = rect.min.y + 30.0 + i as f32 * 36.0;
                painter.text(
                    egui::pos2(rect.min.x + 6.0, y + 10.0),
                    egui::Align2::LEFT_CENTER,
                    format!("{} ({}%)", task.name.chars().take(24).collect::<String>(), task.progress),
                    egui::FontId::proportional(13.0),
                    egui::Color32::WHITE,
                );
                let (x0, x1) = (x_for(*s), x_for(*e).max(x_for(*s) + 8.0));
                let bar = egui::Rect::from_min_size(egui::pos2(x0, y), egui::vec2(x1 - x0, 18.0));
                painter.rect_filled(bar, egui::Rounding::same(5.0), egui::Color32::from_rgb(60, 70, 90));
                let prog_w = (x1 - x0) * (task.progress.clamp(0, 100) as f32 / 100.0);
                if prog_w > 0.0 {
                    let fill = egui::Rect::from_min_size(egui::pos2(x0, y), egui::vec2(prog_w, 18.0));
                    painter.rect_filled(fill, egui::Rounding::same(5.0), egui::Color32::from_rgb(70, 180, 110));
                }
            }

            ui.separator();
            ui.heading("Daftar tugas");
            let mut delete_idx: Option<usize> = None;
            let snapshot = self.tasks.clone();
            for (i, t) in snapshot.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("{} · {} → {} · {}%", t.name, t.start, t.end, t.progress));
                    if ui.small_button("🗑").clicked() {
                        delete_idx = Some(i);
                    }
                });
            }
            if let Some(i) = delete_idx {
                if i < self.tasks.len() {
                    self.tasks.remove(i);
                    save_tasks(&self.file, &self.tasks);
                }
            }
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "gantt.json".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("gantt-planner — diagram Gantt proyek GUI (JSON). --smoke untuk tes.");
        return;
    }
    let tasks = load_tasks(&file);
    if a.iter().any(|x| x == "--smoke") {
        println!("smoke: {} tugas di {file}", tasks.len());
        return;
    }
    let today = today_string();
    let app = GanttApp {
        file,
        tasks,
        f_name: String::new(),
        f_start: today.clone(),
        f_end: today,
        f_progress: "0".into(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Gantt Planner",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
