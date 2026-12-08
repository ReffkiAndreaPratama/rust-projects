//! Savings Goal GUI — target tabungan dengan progres, setoran bulanan,
//! estimasi tercapai, dan kebutuhan setoran supaya tepat waktu.
//! Data di `savings-goals.txt`: nama \t target \t terkumpul \t setoran_bln \t target_epoch_day(0=tanpa).
//! Contoh: savings-goal-gui [--smoke]

use std::fs;
use std::path::Path;
use tools_shared::{args, flag_value, has_flag, parse_date, today_days, ymd_from_days};

#[derive(Clone)]
struct Goal {
    name: String,
    target: f64,
    current: f64,
    monthly: f64,
    target_days: i64, // 0 = tanpa target tanggal
}

fn fmt_day(days: i64) -> String {
    let (y, m, d) = ymd_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn fmt_rp(v: f64) -> String {
    let neg = v < 0.0;
    let mut digits = format!("{}", v.abs().round() as u64);
    let mut grouped = String::new();
    while digits.len() > 3 {
        let cut = digits.len() - 3;
        grouped = format!(".{}{}", &digits[cut..], grouped);
        digits.truncate(cut);
    }
    grouped = format!("{digits}{grouped}");
    if neg { format!("-Rp{grouped}") } else { format!("Rp{grouped}") }
}

fn progress(g: &Goal) -> f64 {
    if g.target <= 0.0 {
        0.0
    } else {
        (g.current / g.target).clamp(0.0, 1.0)
    }
}

fn eta_months(g: &Goal) -> Option<i64> {
    let remaining = g.target - g.current;
    if remaining <= 0.0 {
        return Some(0);
    }
    if g.monthly <= 0.0 {
        return None;
    }
    Some(((remaining / g.monthly).ceil()) as i64)
}

fn needed_monthly(g: &Goal, today: i64) -> Option<f64> {
    if g.target_days <= 0 || g.target_days <= today {
        return None;
    }
    let months = (((g.target_days - today) as f64) / 30.4375).ceil().max(1.0);
    Some(((g.target - g.current).max(0.0)) / months)
}

fn load_goals(path: &Path) -> Vec<Goal> {
    let mut out: Vec<Goal> = Vec::new();
    if let Ok(text) = fs::read_to_string(path) {
        for line in text.lines() {
            let p: Vec<&str> = line.split('\t').collect();
            if p.len() >= 4 {
                out.push(Goal {
                    name: p[0].trim().to_string(),
                    target: p[1].trim().parse().unwrap_or(0.0),
                    current: p[2].trim().parse().unwrap_or(0.0),
                    monthly: p[3].trim().parse().unwrap_or(0.0),
                    target_days: p.get(4).and_then(|s| s.trim().parse().ok()).unwrap_or(0),
                });
            }
        }
    }
    out
}

fn save_goals(path: &Path, goals: &[Goal]) -> Result<(), String> {
    let mut text = String::new();
    for g in goals {
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            g.name, g.target as i64, g.current as i64, g.monthly as i64, g.target_days
        ));
    }
    fs::write(path, text).map_err(|e| format!("gagal menyimpan {}: {e}", path.display()))
}

struct GoalsApp {
    file: String,
    goals: Vec<Goal>,
    selected: Option<usize>,
    deposit_text: String,
    form_name: String,
    form_target: String,
    form_monthly: String,
    form_date: String,
    status: String,
}

impl GoalsApp {
    fn persist(&mut self) {
        if let Err(e) = save_goals(Path::new(&self.file), &self.goals) {
            self.status = e;
        }
    }
}

impl eframe::App for GoalsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let today = today_days();
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.heading("🎯 Savings Goals");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.form_name).desired_width(160.0).hint_text("Nama target"));
                ui.add(egui::TextEdit::singleline(&mut self.form_target).desired_width(140.0).hint_text("Total Rp"));
                ui.add(egui::TextEdit::singleline(&mut self.form_monthly).desired_width(130.0).hint_text("Setoran/bln Rp"));
                ui.add(egui::TextEdit::singleline(&mut self.form_date).desired_width(120.0).hint_text("YYYY-MM-DD"));
                if ui.button("➕ Tambah target").clicked() {
                    let target: f64 = self.form_target.trim().parse().unwrap_or(0.0);
                    let monthly: f64 = self.form_monthly.trim().parse().unwrap_or(0.0);
                    if self.form_name.trim().is_empty() || target <= 0.0 {
                        self.status = "Nama dan total target (>0) wajib diisi.".into();
                    } else {
                        let target_days = if self.form_date.trim().is_empty() {
                            0
                        } else {
                            parse_date(self.form_date.trim()).unwrap_or(0)
                        };
                        self.goals.push(Goal {
                            name: self.form_name.trim().to_string(),
                            target,
                            current: 0.0,
                            monthly,
                            target_days,
                        });
                        self.form_name.clear();
                        self.form_target.clear();
                        self.form_monthly.clear();
                        self.form_date.clear();
                        self.persist();
                        self.status = "Target ditambahkan.".into();
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Setoran sekarang (Rp):");
                ui.add(egui::TextEdit::singleline(&mut self.deposit_text).desired_width(140.0));
                if ui.button("💰 Setor ke terpilih").clicked() {
                    if let Some(i) = self.selected {
                        if let Some(amount) = self.deposit_text.trim().parse::<f64>().ok().filter(|v| *v > 0.0) {
                            let deposit_result = self.goals.get_mut(i).map(|g| {
                                g.current = (g.current + amount).min(g.target.max(g.current + amount));
                                (g.name.clone(), g.current)
                            });
                            if let Some((name, current)) = deposit_result {
                                self.persist();
                                self.status = format!("{amount} disetor ke {name} -> terkumpul {}.", fmt_rp(current));
                                self.deposit_text.clear();
                            }
                        } else {
                            self.status = "Jumlah setoran tidak valid.".into();
                        }
                    } else {
                        self.status = "Pilih target dulu di daftar bawah.".into();
                    }
                }
                if ui.button("🗑 Hapus terpilih").clicked() {
                    if let Some(i) = self.selected {
                        if i < self.goals.len() {
                            let removed = self.goals.remove(i);
                            self.persist();
                            self.selected = None;
                            self.status = format!("Target {} dihapus.", removed.name);
                        }
                    }
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, g) in self.goals.clone().iter().enumerate() {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        let selected = self.selected == Some(i);
                        ui.horizontal(|ui| {
                            if ui.selectable_label(selected, egui::RichText::new(&g.name).strong().size(16.0)).clicked() {
                                self.selected = Some(i);
                            }
                            ui.label(format!("{} / {} ({:.1}%)", fmt_rp(g.current), fmt_rp(g.target), progress(g) * 100.0));
                        });
                        ui.add(egui::ProgressBar::new(progress(g) as f32).desired_width(ui.available_width() * 0.7));
                        ui.horizontal(|ui| {
                            match eta_months(g) {
                                Some(0) => ui.label(egui::RichText::new("✅ Tercapai!").color(egui::Color32::GREEN).strong()),
                                Some(m) => ui.label(format!("Estimasi tercapai dalam {m} bulan (setoran {}).", fmt_rp(g.monthly))),
                                None => ui.label("Setoran bulanan belum diatur."),
                            };
                            if let Some(need) = needed_monthly(g, today) {
                                ui.label(format!(
                                    "Perlu {}/bulan supaya {} tepat waktu.",
                                    fmt_rp(need),
                                    fmt_day(g.target_days)
                                ));
                            }
                        });
                    });
                }
                if self.goals.is_empty() {
                    ui.label("Belum ada target. Tambah lewat formulir di atas.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "savings-goals.txt".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("savings-goal-gui [--file DATA] — target tabungan, progres & ETA. --smoke untuk tes hitung.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let today = today_days();
        let sample = Goal {
            name: "Dana darurat".into(),
            target: 12_000_000.0,
            current: 3_000_000.0,
            monthly: 1_000_000.0,
            target_days: today + 365,
        };
        let tmp = std::env::temp_dir().join("batch9-goals-smoke.txt");
        match save_goals(&tmp, std::slice::from_ref(&sample)) {
            Ok(()) => {
                let loaded = load_goals(&tmp);
                let g = &loaded[0];
                println!(
                    "smoke: {} progres {:.0}%, ETA {:?} bulan, perlu {} supaya tepat waktu",
                    g.name,
                    progress(g) * 100.0,
                    eta_months(g),
                    needed_monthly(g, today).map(fmt_rp).unwrap_or_else(|| "-".into())
                );
                let _ = fs::remove_file(&tmp);
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let app = GoalsApp {
        goals: load_goals(Path::new(&file)),
        file,
        selected: None,
        deposit_text: String::new(),
        form_name: String::new(),
        form_target: String::new(),
        form_monthly: String::new(),
        form_date: String::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1040.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Savings Goals", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eta_and_needed() {
        let today = today_days();
        let g = Goal {
            name: "X".into(),
            target: 10_000_000.0,
            current: 2_000_000.0,
            monthly: 1_000_000.0,
            target_days: today + 243,
        };
        assert_eq!(eta_months(&g), Some(8));
        let need = needed_monthly(&g, today).unwrap();
        assert!((need - 1_000_000.0).abs() < 50_000.0);
    }
}
