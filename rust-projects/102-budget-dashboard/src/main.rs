//! Budget Dashboard GUI — ringkasan keuangan per kategori + tambah transaksi.
//! Format data sama dengan expense-tracker: tanggal|tipe|jumlah|kategori|catatan
//! Contoh: budget-dashboard [expenses.txt]

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use tools_shared::{append_line, args, bar, today_string};

#[derive(Clone)]
struct Entry {
    date: String,
    kind: String,
    amount: i64,
    category: String,
    note: String,
}

fn rupiah(n: i64) -> String {
    let sign = if n < 0 { "-" } else { "" };
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    format!("Rp{sign}{out}")
}

fn load_entries(file: &str) -> Vec<Entry> {
    match fs::read_to_string(file) {
        Ok(text) => text
            .lines()
            .filter_map(|l| {
                let p: Vec<&str> = l.splitn(5, '|').collect();
                if p.len() < 5 {
                    return None;
                }
                Some(Entry {
                    date: p[0].into(),
                    kind: p[1].into(),
                    amount: p[2].parse().ok()?,
                    category: p[3].into(),
                    note: p[4].into(),
                })
            })
            .collect(),
        Err(_) => Vec::new(),
    }
}

struct BudgetApp {
    file: String,
    entries: Vec<Entry>,
    amount: String,
    category: String,
    note: String,
    status: String,
}

impl BudgetApp {
    fn reload(&mut self) {
        self.entries = load_entries(&self.file);
    }
    fn month_prefix(&self) -> String {
        today_string()[..7].to_string()
    }
    fn add_entry(&mut self, kind: &str) {
        let Some(amount) = self
            .amount
            .trim()
            .replace('.', "")
            .replace(',', "")
            .parse::<i64>()
            .ok()
            .filter(|v| *v > 0)
        else {
            self.status = "Jumlah tidak valid (angka > 0).".into();
            return;
        };
        let category = if self.category.trim().is_empty() {
            "Lainnya".to_string()
        } else {
            self.category.trim().to_string()
        };
        let line = format!(
            "{}|{kind}|{amount}|{category}|{}",
            today_string(),
            self.note.trim()
        );
        match append_line(Path::new(&self.file), &line) {
            Ok(()) => {
                self.status = format!("Tercatat {} {}", rupiah(amount), category);
                self.amount.clear();
                self.note.clear();
                self.reload();
            }
            Err(e) => self.status = format!("Gagal menyimpan: {e}"),
        }
    }
}

impl eframe::App for BudgetApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let month = self.month_prefix();
        let month_entries: Vec<Entry> = self
            .entries
            .iter()
            .filter(|e| e.date.starts_with(&month))
            .cloned()
            .collect();
        let total_in: i64 = month_entries.iter().filter(|e| e.kind == "in").map(|e| e.amount).sum();
        let total_out: i64 = month_entries.iter().filter(|e| e.kind == "out").map(|e| e.amount).sum();
        let mut per_cat: HashMap<String, i64> = HashMap::new();
        for e in &month_entries {
            let v = per_cat.entry(e.category.clone()).or_insert(0);
            *v += if e.kind == "in" { e.amount } else { -e.amount };
        }
        let mut cats: Vec<(&String, &i64)> = per_cat.iter().collect();
        cats.sort_by_key(|(_, v)| std::cmp::Reverse(v.unsigned_abs()));
        let max_abs = cats.first().map(|(_, v)| v.unsigned_abs()).unwrap_or(1) as f64;

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Budget Dashboard");
            ui.label(format!("Bulan {month} — data: {}", self.file));
            ui.label(egui::RichText::new(format!(
                "Masuk {} · Keluar {} · Saldo {}",
                rupiah(total_in),
                rupiah(total_out),
                rupiah(total_in - total_out)
            ))
            .size(18.0).strong());
            ui.separator();

            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.amount).desired_width(110.0).hint_text("jumlah (Rp)"));
                ui.add(egui::TextEdit::singleline(&mut self.category).desired_width(130.0).hint_text("kategori"));
                ui.add(egui::TextEdit::singleline(&mut self.note).desired_width(180.0).hint_text("catatan"));
                if ui.button("＋ Keluar").clicked() {
                    self.add_entry("out");
                }
                if ui.button("＋ Masuk").clicked() {
                    self.add_entry("in");
                }
            });
            ui.label(&self.status);
            ui.separator();

            ui.heading("Per kategori (bulan ini)");
            for (cat, v) in cats.iter().take(12) {
                ui.horizontal(|ui| {
                    ui.label(format!("{cat:<16}"));
                    ui.add(
                        egui::ProgressBar::new((v.unsigned_abs() as f64 / max_abs) as f32)
                            .desired_width(240.0),
                    );
                    ui.label(rupiah(**v));
                });
            }
            if cats.is_empty() {
                ui.label("Belum ada transaksi bulan ini.");
            }

            ui.separator();
            ui.heading("Transaksi terakhir");
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("recent").striped(true).show(ui, |ui| {
                    for e in month_entries.iter().rev().take(20) {
                        ui.label(&e.date);
                        ui.label(if e.kind == "in" { "+" } else { "-" });
                        ui.label(rupiah(e.amount));
                        ui.label(&e.category);
                        ui.label(&e.note);
                        ui.end_row();
                    }
                });
            });
            let _ = bar(0.0, 1.0, 1);
        });
    }
}

fn main() {
    let a = args();
    let file = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| "expenses.txt".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("budget-dashboard [expenses.txt] — dashboard keuangan GUI (format sama dgn expense-tracker). --smoke untuk tes.");
        return;
    }
    let entries = load_entries(&file);
    if a.iter().any(|x| x == "--smoke") {
        let month = today_string()[..7].to_string();
        let total: i64 = entries
            .iter()
            .filter(|e| e.date.starts_with(&month))
            .map(|e| if e.kind == "in" { e.amount } else { -e.amount })
            .sum();
        println!("smoke: {} entri di {file}, saldo bulan ini {}", entries.len(), rupiah(total));
        return;
    }
    let app = BudgetApp {
        file: file.clone(),
        entries,
        amount: String::new(),
        category: String::new(),
        note: String::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([920.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Budget Dashboard",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
