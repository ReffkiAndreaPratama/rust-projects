//! Subscription Tracker GUI — catat langganan berbayar (nama, harga, siklus),
//! total biaya bulanan/tahunan ternormalisasi, dan pengingat jatuh tempo.
//! Data di `subscriptions.txt` (nama \t harga \t siklus_hari \t tagihan_berikutnya_epoch_day \t catatan).
//! Contoh: subscription-tracker-gui [--smoke]

use std::fs;
use std::path::Path;
use tools_shared::{args, flag_value, has_flag, today_days, ymd_from_days};

#[derive(Clone)]
struct Sub {
    name: String,
    amount: f64,       // Rp per siklus
    cycle_days: i64,   // 7 mingguan, 30 bulanan, 365 tahunan, dst.
    next_days: i64,    // days-since-epoch tagihan berikutnya
    note: String,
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

fn monthly_cost(s: &Sub) -> f64 {
    if s.cycle_days <= 0 {
        return 0.0;
    }
    s.amount * 30.4375 / s.cycle_days as f64
}

fn yearly_cost(s: &Sub) -> f64 {
    if s.cycle_days <= 0 {
        return 0.0;
    }
    s.amount * 365.25 / s.cycle_days as f64
}

fn load_subs(path: &Path) -> Vec<Sub> {
    let mut out: Vec<Sub> = Vec::new();
    if let Ok(text) = fs::read_to_string(path) {
        for line in text.lines() {
            let p: Vec<&str> = line.split('\t').collect();
            if p.len() >= 4 {
                if let Ok(amount) = p[1].trim().parse::<f64>() {
                    out.push(Sub {
                        name: p[0].trim().to_string(),
                        amount,
                        cycle_days: p[2].trim().parse().unwrap_or(30),
                        next_days: p[3].trim().parse().unwrap_or(0),
                        note: p.get(4).map(|s| s.trim().to_string()).unwrap_or_default(),
                    });
                }
            }
        }
    }
    out
}

fn save_subs(path: &Path, subs: &[Sub]) -> Result<(), String> {
    let mut text = String::new();
    for s in subs {
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            s.name, s.amount as i64, s.cycle_days, s.next_days, s.note
        ));
    }
    fs::write(path, text).map_err(|e| format!("gagal menyimpan {}: {e}", path.display()))
}

fn advance_after_payment(s: &mut Sub, today: i64) {
    if s.cycle_days <= 0 {
        return;
    }
    while s.next_days <= today {
        s.next_days += s.cycle_days;
    }
}

struct SubsApp {
    file: String,
    subs: Vec<Sub>,
    selected: Option<usize>,
    form_name: String,
    form_amount: String,
    form_cycle: usize, // index presets
    form_note: String,
    status: String,
}

const CYCLES: [(&str, i64); 5] = [
    ("Mingguan (7h)", 7),
    ("Bulanan (30h)", 30),
    ("3 bulanan (90h)", 90),
    ("6 bulanan (180h)", 180),
    ("Tahunan (365h)", 365),
];

impl SubsApp {
    fn persist(&mut self) {
        match save_subs(Path::new(&self.file), &self.subs) {
            Ok(()) => {}
            Err(e) => self.status = e,
        }
    }
}

impl eframe::App for SubsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let today = today_days();
        let monthly_total: f64 = self.subs.iter().map(monthly_cost).sum();
        let yearly_total: f64 = self.subs.iter().map(yearly_cost).sum();
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🔁 Subscription Tracker");
                ui.label(format!(
                    "Total ≈ {} / bulan · {} / tahun",
                    fmt_rp(monthly_total),
                    fmt_rp(yearly_total)
                ));
            });
            ui.label(&self.status);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.form_name).desired_width(170.0).hint_text("Nama langganan"));
                ui.add(egui::TextEdit::singleline(&mut self.form_amount).desired_width(130.0).hint_text("Harga Rp"));
                egui::ComboBox::from_label("Siklus").selected_text(CYCLES[self.form_cycle].0).show_ui(ui, |ui| {
                    for (i, (name, _)) in CYCLES.iter().enumerate() {
                        ui.selectable_value(&mut self.form_cycle, i, *name);
                    }
                });
                ui.add(egui::TextEdit::singleline(&mut self.form_note).desired_width(160.0).hint_text("Catatan"));
                if ui.button("➕ Tambah").clicked() {
                    let amount: f64 = self.form_amount.trim().parse().unwrap_or(0.0);
                    if self.form_name.trim().is_empty() || amount <= 0.0 {
                        self.status = "Nama dan harga (>0) wajib diisi.".into();
                    } else {
                        self.subs.push(Sub {
                            name: self.form_name.trim().to_string(),
                            amount,
                            cycle_days: CYCLES[self.form_cycle].1,
                            next_days: today + CYCLES[self.form_cycle].1,
                            note: self.form_note.trim().to_string(),
                        });
                        self.form_name.clear();
                        self.form_amount.clear();
                        self.form_note.clear();
                        self.persist();
                        self.status = "Langganan ditambahkan (tagihan pertama = +1 siklus dari hari ini).".into();
                    }
                }
            });
            ui.horizontal(|ui| {
                if ui.button("✅ Tandai sudah dibayar").clicked() {
                    if let Some(i) = self.selected {
                        if let Some(s) = self.subs.get_mut(i) {
                            advance_after_payment(s, today);
                            let name = s.name.clone();
                            let next = s.next_days;
                            self.persist();
                            self.status = format!("{name} dibayar — tagihan berikut {}", fmt_day(next));
                        }
                    }
                }
                if ui.button("🗑 Hapus terpilih").clicked() {
                    if let Some(i) = self.selected {
                        if i < self.subs.len() {
                            let removed = self.subs.remove(i);
                            self.persist();
                            self.selected = None;
                            self.status = format!("{} dihapus.", removed.name);
                        }
                    }
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("subs").striped(true).show(ui, |ui| {
                    for h in ["Langganan", "Harga/siklus", "≈/bulan", "Tagihan berikut"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for (i, s) in self.subs.clone().iter().enumerate() {
                        let days_left = s.next_days - today;
                        let (due_label, col) = if days_left < 0 {
                            (format!("TERLAMBAT {} hari", -days_left), egui::Color32::RED)
                        } else if days_left <= 7 {
                            (format!("{} hari lagi", days_left), egui::Color32::from_rgb(240, 180, 80))
                        } else {
                            (format!("{} hari lagi", days_left), egui::Color32::LIGHT_GRAY)
                        };
                        let selected = self.selected == Some(i);
                        if ui.selectable_label(selected, egui::RichText::new(&s.name).strong()).clicked() {
                            self.selected = Some(i);
                        }
                        ui.label(format!("{} ({})", fmt_rp(s.amount), s.note));
                        ui.label(fmt_rp(monthly_cost(s)));
                        ui.label(egui::RichText::new(format!("{} — {}", fmt_day(s.next_days), due_label)).color(col));
                        ui.end_row();
                    }
                });
                if self.subs.is_empty() {
                    ui.label("Belum ada langganan tercatat. Tambah lewat formulir di atas.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "subscriptions.txt".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("subscription-tracker-gui [--file DATA] — pantau langganan + jatuh tempo. --smoke untuk tes hitung.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let today = today_days();
        let sample = Sub {
            name: "Musik".into(),
            amount: 55000.0,
            cycle_days: 30,
            next_days: today + 3,
            note: "uji".into(),
        };
        let tmp = std::env::temp_dir().join("batch9-subs-smoke.txt");
        let subs = vec![sample.clone()];
        match save_subs(&tmp, &subs) {
            Ok(()) => {
                let loaded = load_subs(&tmp);
                println!(
                    "smoke: {} langganan, ≈{}/bulan, tagihan {} ({} hari lagi)",
                    loaded.len(),
                    fmt_rp(monthly_cost(&loaded[0])),
                    fmt_day(loaded[0].next_days),
                    loaded[0].next_days - today
                );
                let _ = fs::remove_file(&tmp);
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let app = SubsApp {
        subs: load_subs(Path::new(&file)),
        file,
        selected: None,
        form_name: String::new(),
        form_amount: String::new(),
        form_cycle: 1,
        form_note: String::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1020.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Subscription Tracker", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn costs_and_advance() {
        let mut s = Sub {
            name: "X".into(),
            amount: 36500.0,
            cycle_days: 365,
            next_days: 100,
            note: String::new(),
        };
        assert!((monthly_cost(&s) - 3043.75).abs() < 1.0);
        advance_after_payment(&mut s, 200);
        assert!(s.next_days > 200);
    }
}
