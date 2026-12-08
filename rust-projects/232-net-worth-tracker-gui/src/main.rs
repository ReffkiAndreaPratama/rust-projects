//! Net Worth Tracker GUI — catat aset & kewajiban per tanggal,
//! hitung kekayaan bersih per tanggal dan grafik trennya.
//! Data di `networth.txt`: epoch_day \t nama \t aset|kewajiban \t jumlah.
//! Contoh: net-worth-tracker-gui [--smoke]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use tools_shared::{args, flag_value, has_flag, parse_date, today_days, today_string, ymd_from_days};

#[derive(Clone)]
struct Entry {
    days: i64,
    name: String,
    is_asset: bool,
    amount: f64,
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

fn totals_by_date(entries: &[Entry]) -> Vec<(i64, f64, f64, f64)> {
    // (days, assets, liabilities, net)
    let mut map: BTreeMap<i64, (f64, f64)> = BTreeMap::new();
    for e in entries {
        let slot = map.entry(e.days).or_insert((0.0, 0.0));
        if e.is_asset {
            slot.0 += e.amount;
        } else {
            slot.1 += e.amount;
        }
    }
    map.iter().map(|(d, (a, l))| (*d, *a, *l, a - l)).collect()
}

fn load_entries(path: &Path) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    if let Ok(text) = fs::read_to_string(path) {
        for line in text.lines() {
            let p: Vec<&str> = line.split('\t').collect();
            if p.len() >= 4 {
                if let Ok(days) = p[0].trim().parse::<i64>() {
                    out.push(Entry {
                        days,
                        name: p[1].trim().to_string(),
                        is_asset: p[2].trim().eq_ignore_ascii_case("aset"),
                        amount: p[3].trim().parse().unwrap_or(0.0),
                    });
                }
            }
        }
    }
    out.sort_by_key(|e| e.days);
    out
}

fn save_entries(path: &Path, entries: &[Entry]) -> Result<(), String> {
    let mut text = String::new();
    for e in entries {
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            e.days,
            e.name,
            if e.is_asset { "aset" } else { "kewajiban" },
            e.amount as i64
        ));
    }
    fs::write(path, text).map_err(|e| format!("gagal menyimpan {}: {e}", path.display()))
}

struct NetWorthApp {
    file: String,
    entries: Vec<Entry>,
    selected: Option<usize>,
    form_date: String,
    form_name: String,
    form_asset: bool,
    form_amount: String,
    status: String,
}

impl NetWorthApp {
    fn persist(&mut self) {
        if let Err(e) = save_entries(Path::new(&self.file), &self.entries) {
            self.status = e;
        }
    }
}

impl eframe::App for NetWorthApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let totals = totals_by_date(&self.entries);
        let latest = totals.last().cloned();
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("💰 Net Worth Tracker");
                if let Some((days, assets, liabilities, net)) = latest {
                    let col = if net >= 0.0 { egui::Color32::GREEN } else { egui::Color32::RED };
                    ui.label(format!("Terbaru {}: ", fmt_day(days)));
                    ui.label(egui::RichText::new(fmt_rp(net)).color(col).strong().size(18.0));
                    ui.label(format!("(aset {} − kewajiban {})", fmt_rp(assets), fmt_rp(liabilities)));
                }
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.form_date).desired_width(110.0).hint_text("YYYY-MM-DD"));
                ui.add(egui::TextEdit::singleline(&mut self.form_name).desired_width(180.0).hint_text("Tabungan BCA / KPR"));
                if ui.selectable_label(self.form_asset, "Aset").clicked() {
                    self.form_asset = true;
                }
                if ui.selectable_label(!self.form_asset, "Kewajiban").clicked() {
                    self.form_asset = false;
                }
                ui.add(egui::TextEdit::singleline(&mut self.form_amount).desired_width(160.0).hint_text("Jumlah Rp"));
                if ui.button("➕ Catat").clicked() {
                    let days = parse_date(self.form_date.trim());
                    let amount: f64 = self.form_amount.trim().parse().unwrap_or(0.0);
                    match days {
                        Some(d) if amount > 0.0 && !self.form_name.trim().is_empty() => {
                            self.entries.push(Entry {
                                days: d,
                                name: self.form_name.trim().to_string(),
                                is_asset: self.form_asset,
                                amount,
                            });
                            self.entries.sort_by_key(|e| e.days);
                            self.persist();
                            self.status = "Entri dicatat.".into();
                        }
                        _ => self.status = "Tanggal, nama, dan jumlah (>0) wajib valid.".into(),
                    }
                }
                if ui.button("🗑 Hapus terpilih").clicked() {
                    if let Some(i) = self.selected {
                        if i < self.entries.len() {
                            let removed = self.entries.remove(i);
                            self.persist();
                            self.selected = None;
                            self.status = format!("{} dihapus.", removed.name);
                        }
                    }
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical(|ui| {
                egui::Grid::new("nw").striped(true).show(ui, |ui| {
                    for h in ["Tanggal", "Nama", "Jenis", "Jumlah"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for (i, e) in self.entries.clone().iter().enumerate() {
                        let selected = self.selected == Some(i);
                        if ui.selectable_label(selected, fmt_day(e.days)).clicked() {
                            self.selected = Some(i);
                        }
                        ui.label(&e.name);
                        ui.label(if e.is_asset { "aset" } else { "kewajiban" });
                        ui.label(fmt_rp(e.amount));
                        ui.end_row();
                    }
                });
                if self.entries.is_empty() {
                    ui.label("Belum ada entri. Catat aset/kewajiban pertamamu di formulir atas.");
                }
                ui.separator();
                ui.heading("Tren kekayaan bersih");
                let avail = ui.available_size();
                let (rect, _) = ui.allocate_exact_size(egui::vec2(avail.x, (avail.y * 0.55).max(180.0)), egui::Sense::hover());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(24, 26, 32));
                if totals.len() >= 2 {
                    let min_v = totals.iter().map(|t| t.3).fold(f64::INFINITY, f64::min);
                    let max_v = totals.iter().map(|t| t.3).fold(f64::NEG_INFINITY, f64::max);
                    let span = (max_v - min_v).max(1.0);
                    let x_of = |i: usize| -> f32 {
                        rect.left() + 24.0 + i as f32 / (totals.len() - 1) as f32 * (rect.width() - 48.0)
                    };
                    let y_of = |v: f64| -> f32 {
                        rect.bottom() - 24.0 - ((v - min_v) / span) as f32 * (rect.height() - 48.0)
                    };
                    // garis nol bila rentang melintasi 0
                    if min_v < 0.0 && max_v > 0.0 {
                        let zy = y_of(0.0);
                        painter.line_segment(
                            [egui::pos2(rect.left() + 16.0, zy), egui::pos2(rect.right() - 16.0, zy)],
                            egui::Stroke::new(1.0, egui::Color32::from_rgb(120, 90, 90)),
                        );
                    }
                    let pts: Vec<egui::Pos2> = totals.iter().enumerate().map(|(i, t)| egui::pos2(x_of(i), y_of(t.3))).collect();
                    for w in pts.windows(2) {
                        painter.line_segment([w[0], w[1]], egui::Stroke::new(2.5, egui::Color32::from_rgb(90, 210, 140)));
                    }
                    for (i, t) in totals.iter().enumerate() {
                        painter.circle_filled(egui::pos2(x_of(i), y_of(t.3)), 4.0, egui::Color32::WHITE);
                    }
                    if let (Some(first), Some(last)) = (totals.first(), totals.last()) {
                        let change = last.3 - first.3;
                        painter.text(
                            egui::pos2(rect.left() + 14.0, rect.top() + 16.0),
                            egui::Align2::LEFT_CENTER,
                            format!("{} -> {} ({})", fmt_day(first.0), fmt_day(last.0), fmt_rp(change)),
                            egui::FontId::monospace(12.0),
                            if change >= 0.0 { egui::Color32::GREEN } else { egui::Color32::RED },
                        );
                    }
                } else {
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "Catat minimal 2 tanggal snapshot untuk melihat tren.",
                        egui::FontId::default(),
                        egui::Color32::GRAY,
                    );
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "networth.txt".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("net-worth-tracker-gui [--file DATA] — aset/kewajiban per tanggal + tren net worth. --smoke tes hitung.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let today = today_days();
        let sample = vec![
            Entry { days: today - 30, name: "Tabungan".into(), is_asset: true, amount: 5_000_000.0 },
            Entry { days: today - 30, name: "Kartu kredit".into(), is_asset: false, amount: 1_000_000.0 },
            Entry { days: today, name: "Tabungan".into(), is_asset: true, amount: 7_500_000.0 },
            Entry { days: today, name: "Kartu kredit".into(), is_asset: false, amount: 500_000.0 },
        ];
        let tmp = std::env::temp_dir().join("batch11-networth-smoke.txt");
        match save_entries(&tmp, &sample) {
            Ok(()) => {
                let loaded = load_entries(&tmp);
                let totals = totals_by_date(&loaded);
                println!("smoke: {} entri, {} tanggal snapshot", loaded.len(), totals.len());
                for (d, a, l, net) in &totals {
                    println!("  {} aset {} kewajiban {} net {}", fmt_day(*d), fmt_rp(*a), fmt_rp(*l), fmt_rp(*net));
                }
                let _ = fs::remove_file(&tmp);
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let app = NetWorthApp {
        entries: load_entries(Path::new(&file)),
        file,
        selected: None,
        form_date: today_string(),
        form_name: String::new(),
        form_asset: true,
        form_amount: String::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1080.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Net Worth Tracker", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_math() {
        let entries = vec![
            Entry { days: 1, name: "a".into(), is_asset: true, amount: 100.0 },
            Entry { days: 1, name: "b".into(), is_asset: false, amount: 30.0 },
            Entry { days: 2, name: "a".into(), is_asset: true, amount: 120.0 },
        ];
        let totals = totals_by_date(&entries);
        assert_eq!(totals.len(), 2);
        assert_eq!(totals[0].3, 70.0);
        assert_eq!(totals[1].3, 120.0);
    }
}
