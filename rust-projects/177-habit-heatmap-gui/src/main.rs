//! Habit Heatmap GUI — peta konsistensi ala GitHub (26 minggu terakhir).
//! Klik kotak tanggal untuk menambah/mengurangi hitungan hari itu.
//! Data tersimpan di file teks `habit-heatmap-data.txt` (format: YYYY-MM-DD<TAB>hitung).
//! Contoh: habit-heatmap-gui [--smoke]

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use tools_shared::{args, days_from_ymd, has_flag, today_days, ymd_from_days};

const DATA_FILE: &str = "habit-heatmap-data.txt";
const WEEKS: i64 = 26;

#[derive(Clone, Default)]
struct Store {
    counts: HashMap<i64, u32>, // days-since-epoch -> count
}

fn fmt_day(days: i64) -> String {
    let (y, m, d) = ymd_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn load_store(path: &Path) -> Store {
    let mut store = Store::default();
    if let Ok(text) = fs::read_to_string(path) {
        for line in text.lines() {
            if let Some((date_s, count_s)) = line.split_once('\t') {
                if let Some(days) = tools_shared::parse_date(date_s.trim()) {
                    if let Ok(c) = count_s.trim().parse::<u32>() {
                        if c > 0 {
                            store.counts.insert(days, c);
                        }
                    }
                }
            }
        }
    }
    store
}

fn save_store(path: &Path, store: &Store) -> Result<(), String> {
    let mut rows: Vec<(&i64, &u32)> = store.counts.iter().collect();
    rows.sort();
    let mut text = String::new();
    for (days, count) in rows {
        text.push_str(&format!("{}\t{count}\n", fmt_day(*days)));
    }
    fs::write(path, text).map_err(|e| format!("gagal menyimpan {}: {e}", path.display()))
}

fn weekday_sun0(days: i64) -> usize {
    // 1970-01-01 = Kamis; (days + 4) % 7 dengan Minggu=0
    (((days + 4) % 7) + 7) as usize % 7
}

fn heat_color(count: u32) -> egui::Color32 {
    match count {
        0 => egui::Color32::from_rgb(32, 34, 40),
        1 => egui::Color32::from_rgb(14, 68, 41),
        2 => egui::Color32::from_rgb(0, 109, 50),
        3 => egui::Color32::from_rgb(33, 186, 69),
        _ => egui::Color32::from_rgb(85, 230, 125),
    }
}

fn current_streak(store: &Store, today: i64) -> u32 {
    let mut end = today;
    if store.counts.get(&end).copied().unwrap_or(0) == 0 {
        end -= 1; // hari ini boleh belum diisi; streak dihitung sampai kemarin
    }
    let mut streak = 0u32;
    let mut day = end;
    while store.counts.get(&day).copied().unwrap_or(0) > 0 {
        streak += 1;
        day -= 1;
    }
    streak
}

fn best_day(store: &Store) -> (i64, u32) {
    store
        .counts
        .iter()
        .max_by_key(|(_, c)| **c)
        .map(|(d, c)| (*d, *c))
        .unwrap_or((0, 0))
}

struct HeatmapApp {
    file: String,
    store: Store,
    selected: i64,
    status: String,
}

impl HeatmapApp {
    fn new(file: String) -> Self {
        let today = today_days();
        HeatmapApp {
            store: load_store(Path::new(&file)),
            file,
            selected: today,
            status: String::new(),
        }
    }
    fn bump(&mut self, day: i64, delta: i32) {
        let cur = self.store.counts.get(&day).copied().unwrap_or(0) as i32;
        let next = (cur + delta).max(0);
        if next == 0 {
            self.store.counts.remove(&day);
        } else {
            self.store.counts.insert(day, next as u32);
        }
        self.selected = day;
        match save_store(Path::new(&self.file), &self.store) {
            Ok(()) => self.status = format!("{} -> {} kali", fmt_day(day), next),
            Err(e) => self.status = e,
        }
    }
}

impl eframe::App for HeatmapApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let _ = ctx;
        let today = today_days();
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Habit Heatmap");
                ui.label(format!(
                    "Streak kini: {} hari · total tercatat: {} hari aktif",
                    current_streak(&self.store, today),
                    self.store.counts.len()
                ));
                let (bd, bc) = best_day(&self.store);
                if bc > 0 {
                    ui.label(format!("Hari terbaik: {} ({}x)", fmt_day(bd), bc));
                }
            });
            ui.horizontal(|ui| {
                ui.label(format!("Terpilih: {} ({}x)", fmt_day(self.selected), self.store.counts.get(&self.selected).copied().unwrap_or(0)));
                if ui.button("➕ Tambah 1").clicked() {
                    self.bump(self.selected, 1);
                }
                if ui.button("➖ Kurang 1").clicked() {
                    self.bump(self.selected, -1);
                }
                if ui.button("📍 Hari ini").clicked() {
                    self.selected = today;
                }
            });
            ui.label(&self.status);
            ui.label("Klik kotak tanggal untuk memilih; warna lebih terang = hitungan lebih besar.");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.vertical(|ui| {
                    let start = today - ((WEEKS - 1) * 7 + weekday_sun0(today) as i64);
                    for row in 0..7usize {
                        ui.horizontal(|ui| {
                            let label = ["Min", "Sen", "Sel", "Rab", "Kam", "Jum", "Sab"][row];
                            ui.label(format!("{label:<4}"));
                            for week in 0..(WEEKS as usize) {
                                let day = start + week as i64 * 7 + row as i64;
                                let future = day > today;
                                let count = self.store.counts.get(&day).copied().unwrap_or(0);
                                let mut fill = heat_color(count);
                                if future {
                                    fill = egui::Color32::from_rgb(18, 19, 24);
                                }
                                let is_sel = self.selected == day;
                                let mut btn = egui::Button::new("").fill(fill).min_size(egui::vec2(16.0, 16.0));
                                if is_sel && !future {
                                    btn = btn.stroke(egui::Stroke::new(1.5, egui::Color32::WHITE));
                                }
                                let resp = if future { ui.add_enabled(false, btn) } else { ui.add(btn) };
                                if resp.clicked() && !future {
                                    self.selected = day;
                                }
                                if resp.hovered() && !future {
                                    resp.on_hover_text(format!("{} — {}x", fmt_day(day), count));
                                }
                            }
                        });
                    }
                });
            });
            ui.separator();
            ui.label("Data tersimpan di habit-heatmap-data.txt (tanggal<TAB>hitung, satu baris per hari).");
        });
    }
}

fn main() {
    let a = args();
    let file = tools_shared::flag_value(&a, "--file").unwrap_or_else(|| DATA_FILE.into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("habit-heatmap-gui [--file DATA] — peta konsistensi 26 minggu ala GitHub. --smoke untuk tes hitung streak.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let today = today_days();
        let mut store = Store::default();
        for offset in 0..5 {
            store.counts.insert(today - offset, 2);
        }
        store.counts.insert(today - 10, 4);
        let tmp = std::env::temp_dir().join("batch8-heatmap-smoke.txt");
        match save_store(&tmp, &store) {
            Ok(()) => {
                let loaded = load_store(&tmp);
                println!(
                    "smoke: {} hari aktif, streak {}, terbaik {}x di {}",
                    loaded.counts.len(),
                    current_streak(&loaded, today),
                    best_day(&loaded).1,
                    fmt_day(best_day(&loaded).0)
                );
                let _ = fs::remove_file(&tmp);
            }
            Err(e) => println!("smoke: gagal tulis file uji: {e}"),
        }
        return;
    }
    let app = HeatmapApp::new(file);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1120.0, 520.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Habit Heatmap", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streak_logic() {
        let today = 20_000;
        let mut store = Store::default();
        for offset in 0..3 {
            store.counts.insert(today - offset, 1);
        }
        assert_eq!(current_streak(&store, today), 3);
        assert_eq!(weekday_sun0(days_from_ymd(1970, 1, 1)), 4);
    }
}
