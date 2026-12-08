//! World Clock Dashboard GUI — kartu kota + jam analog kota terpilih (DST-aware).
//! Contoh: world-clock-dashboard [--smoke]

use chrono::{DateTime, Offset, Timelike, Utc};
use chrono_tz::Tz;
use std::str::FromStr;
use std::time::Duration;
use tools_shared::args;

const CITIES: [(&str, &str); 12] = [
    ("Los Angeles", "America/Los_Angeles"),
    ("Honolulu", "Pacific/Honolulu"),
    ("New York", "America/New_York"),
    ("London", "Europe/London"),
    ("Berlin", "Europe/Berlin"),
    ("Moskow", "Europe/Moscow"),
    ("Dubai", "Asia/Dubai"),
    ("Jakarta", "Asia/Jakarta"),
    ("Singapura", "Asia/Singapore"),
    ("Tokyo", "Asia/Tokyo"),
    ("Sydney", "Australia/Sydney"),
    ("UTC", "UTC"),
];

fn local_time(tz_name: &str) -> Option<DateTime<Tz>> {
    let tz = Tz::from_str(tz_name).ok()?;
    Some(Utc::now().with_timezone(&tz))
}

struct ClockApp {
    selected: usize,
}

impl ClockApp {
    fn draw_analog(&self, ui: &mut egui::Ui, tz_name: &str, date: &DateTime<Tz>) {
        let size = 260.0f32;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
        let center = rect.center();
        let radius = size / 2.0 - 8.0;
        let painter = ui.painter();
        painter.circle_filled(center, radius, egui::Color32::from_rgb(24, 28, 36));
        painter.circle_stroke(center, radius, egui::Stroke::new(2.0, egui::Color32::GRAY));
        // tanda jam
        for i in 0..12 {
            let ang = (i as f64 / 12.0) * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
            let outer = center + egui::vec2(radius * (ang as f32).cos(), radius * (ang as f32).sin());
            let inner = center + egui::vec2(radius * 0.86 * (ang as f32).cos(), radius * 0.86 * (ang as f32).sin());
            painter.line_segment([inner, outer], egui::Stroke::new(2.0, egui::Color32::LIGHT_GRAY));
            let label_pos = center + egui::vec2(radius * 0.72 * (ang as f32).cos(), radius * 0.72 * (ang as f32).sin());
            painter.text(
                label_pos,
                egui::Align2::CENTER_CENTER,
                format!("{}", if i == 0 { 12 } else { i }),
                egui::FontId::proportional(15.0),
                egui::Color32::WHITE,
            );
        }
        let (h, m, s) = (
            date.hour() as f64 + date.minute() as f64 / 60.0,
            date.minute() as f64 + date.second() as f64 / 60.0,
            date.second() as f64,
        );
        let hand = |angle_hours: f64, len: f32, width: f32, color: egui::Color32| {
            let ang = (angle_hours / 12.0) * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
            let end = center + egui::vec2(len * (ang as f32).cos(), len * (ang as f32).sin());
            painter.line_segment([center, end], egui::Stroke::new(width, color));
        };
        hand(h, radius * 0.5, 5.0, egui::Color32::WHITE);
        hand(m / 5.0, radius * 0.72, 3.5, egui::Color32::LIGHT_GRAY);
        hand(s / 5.0, radius * 0.82, 1.8, egui::Color32::RED);
        painter.circle_filled(center, 5.0, egui::Color32::WHITE);
        let _ = tz_name;
    }
}

impl eframe::App for ClockApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_secs(1));
        let now = Utc::now();
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("World Clock Dashboard");
            ui.label("Klik kartu kota untuk jam analognya. Zona IANA — DST diperhitungkan.");
            ui.separator();

            let mut clicked: Option<usize> = None;
            for chunk in CITIES.chunks(4) {
                ui.horizontal(|ui| {
                    for (ci, (name, tz_name)) in chunk.iter().enumerate() {
                        let global_idx = CITIES.iter().position(|c| c.1 == *tz_name).unwrap_or(0);
                        let Some(local) = Tz::from_str(tz_name).ok().map(|tz| now.with_timezone(&tz)) else {
                            continue;
                        };
                        let offset = local.offset().fix().local_minus_utc();
                        let sign = if offset < 0 { "-" } else { "+" };
                        let oh = offset.abs() / 3600;
                        let om = (offset.abs() % 3600) / 60;
                        let btn_label = format!(
                            "{name}\n{} UTC{sign}{oh}:{om:02}\n{}",
                            local.format("%H:%M:%S"),
                            local.format("%Y-%m-%d")
                        );
                        let selected = self.selected == global_idx;
                        let mut btn = egui::Button::new(egui::RichText::new(btn_label).monospace());
                        if selected {
                            btn = btn.fill(egui::Color32::from_rgb(45, 70, 110));
                        }
                        if ui.add(btn).clicked() {
                            clicked = Some(global_idx);
                        }
                        let _ = ci;
                    }
                });
            }
            if let Some(i) = clicked {
                self.selected = i;
            }

            ui.separator();
            if let Some((name, tz_name)) = CITIES.get(self.selected) {
                if let Ok(tz) = Tz::from_str(tz_name) {
                    let local = now.with_timezone(&tz);
                    ui.label(egui::RichText::new(format!("{name} — {}", local.format("%H:%M:%S"))).size(20.0).strong());
                    self.draw_analog(ui, tz_name, &local);
                }
            }
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("world-clock-dashboard — kartu kota + jam analog (chrono-tz). --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        for (name, tz_name) in [&CITIES[9], &CITIES[3], &CITIES[7]] {
            match local_time(tz_name) {
                Some(t) => println!("smoke: {name} {}", t.format("%Y-%m-%d %H:%M:%S %Z")),
                None => println!("smoke: {name} GAGAL"),
            }
        }
        let _ = &a;
        return;
    }
    let app = ClockApp { selected: 7 }; // Jakarta
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([920.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "World Clock Dashboard",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
