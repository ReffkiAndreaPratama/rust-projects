//! Bill Splitter GUI — bagi pengeluaran bersama secara adil dan hitung
//! siapa membayar siapa (settle) dengan transaksi sesedikit mungkin.
//! Contoh: bill-splitter-gui [--smoke]

use std::collections::BTreeMap;
use tools_shared::{args, has_flag};

#[derive(Clone)]
struct Expense {
    payer: String,
    amount: f64,
    desc: String,
}

fn balances(expenses: &[Expense], people: &[String]) -> BTreeMap<String, f64> {
    let mut bal: BTreeMap<String, f64> = BTreeMap::new();
    for p in people {
        bal.insert(p.clone(), 0.0);
    }
    if people.is_empty() {
        return bal;
    }
    let share = |amount: f64| amount / people.len() as f64;
    for e in expenses {
        // semua peserta menanggung bagian yang sama
        for p in people {
            *bal.entry(p.clone()).or_insert(0.0) -= share(e.amount);
        }
        // yang membayar kembali totalnya
        *bal.entry(e.payer.clone()).or_insert(0.0) += e.amount;
    }
    bal
}

fn settle(bal: &BTreeMap<String, f64>) -> Vec<(String, String, f64)> {
    let mut debtors: Vec<(String, f64)> = bal
        .iter()
        .filter(|(_, v)| **v < -0.005)
        .map(|(k, v)| (k.clone(), -*v))
        .collect();
    let mut creditors: Vec<(String, f64)> = bal
        .iter()
        .filter(|(_, v)| **v > 0.005)
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    debtors.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    creditors.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let mut out: Vec<(String, String, f64)> = Vec::new();
    let (mut di, mut ci) = (0usize, 0usize);
    while di < debtors.len() && ci < creditors.len() {
        let pay = debtors[di].1.min(creditors[ci].1);
        if pay > 0.005 {
            out.push((debtors[di].0.clone(), creditors[ci].0.clone(), pay));
        }
        debtors[di].1 -= pay;
        creditors[ci].1 -= pay;
        if debtors[di].1 <= 0.005 {
            di += 1;
        }
        if creditors[ci].1 <= 0.005 {
            ci += 1;
        }
    }
    out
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

struct SplitterApp {
    people_text: String,
    people: Vec<String>,
    expenses: Vec<Expense>,
    form_desc: String,
    form_payer: String,
    form_amount: String,
    status: String,
}

impl SplitterApp {
    fn apply_people(&mut self) {
        self.people = self
            .people_text
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if self.people.is_empty() {
            self.people = vec!["A".into(), "B".into(), "C".into()];
            self.people_text = "A, B, C".into();
        }
        if !self.people.contains(&self.form_payer) {
            self.form_payer = self.people[0].clone();
        }
        self.status = format!("{} peserta: {}", self.people.len(), self.people.join(", "));
    }
}

impl eframe::App for SplitterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let bal = balances(&self.expenses, &self.people);
        let txs = settle(&bal);
        let total: f64 = self.expenses.iter().map(|e| e.amount).sum();
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🧾 Bill Splitter");
                ui.label(format!("Total pengeluaran: {} dari {} transaksi", fmt_rp(total), self.expenses.len()));
            });
            ui.horizontal(|ui| {
                ui.label("Peserta (pisah koma):");
                ui.add(egui::TextEdit::singleline(&mut self.people_text).desired_width(340.0));
                if ui.button("Terapkan peserta").clicked() {
                    self.apply_people();
                }
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.form_desc).desired_width(200.0).hint_text("Keterangan"));
                egui::ComboBox::from_label("Pembayar").selected_text(self.form_payer.clone()).show_ui(ui, |ui| {
                    for p in self.people.clone() {
                        ui.selectable_value(&mut self.form_payer, p.clone(), p.clone());
                    }
                });
                ui.add(egui::TextEdit::singleline(&mut self.form_amount).desired_width(140.0).hint_text("Jumlah Rp"));
                if ui.button("➕ Tambah pengeluaran").clicked() {
                    let amount: f64 = self.form_amount.trim().parse().unwrap_or(0.0);
                    if amount <= 0.0 || self.form_payer.is_empty() {
                        self.status = "Pilih pembayar dan masukkan jumlah > 0.".into();
                    } else {
                        self.expenses.push(Expense {
                            payer: self.form_payer.clone(),
                            amount,
                            desc: self.form_desc.trim().to_string(),
                        });
                        self.form_desc.clear();
                        self.form_amount.clear();
                        self.status = "Pengeluaran ditambahkan — dibagi rata ke semua peserta.".into();
                    }
                }
                if ui.button("🧹 Reset semua").clicked() {
                    self.expenses.clear();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.heading("Saldo per orang");
                    ui.label("Positif = harus menerima · Negatif = harus membayar");
                    for (name, v) in &bal {
                        let col = if *v > 0.005 {
                            egui::Color32::GREEN
                        } else if *v < -0.005 {
                            egui::Color32::from_rgb(240, 140, 120)
                        } else {
                            egui::Color32::GRAY
                        };
                        ui.label(egui::RichText::new(format!("{name}: {}", fmt_rp(*v))).color(col).strong());
                    }
                    ui.separator();
                    ui.heading("Penyelesaian (settle)");
                    if txs.is_empty() {
                        ui.label("Tidak ada yang perlu dibayar — semua seimbang.");
                    }
                    for (from, to, amt) in &txs {
                        ui.label(format!("{from} → {to}: {}", fmt_rp(*amt)));
                    }
                });
                ui.separator();
                ui.vertical(|ui| {
                    ui.heading("Daftar pengeluaran");
                    for e in &self.expenses {
                        ui.label(format!("{} membayar {} — {}", e.payer, fmt_rp(e.amount), e.desc));
                    }
                    if self.expenses.is_empty() {
                        ui.label("(belum ada pengeluaran)");
                    }
                });
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("bill-splitter-gui — bagi pengeluaran bersama + hitung settle. --smoke tes perhitungan.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let people = vec!["A".to_string(), "B".to_string(), "C".to_string()];
        let expenses = vec![
            Expense { payer: "A".into(), amount: 300_000.0, desc: "Makan".into() },
            Expense { payer: "B".into(), amount: 90_000.0, desc: "Bensin".into() },
        ];
        let bal = balances(&expenses, &people);
        let txs = settle(&bal);
        println!("smoke: saldo {:?}", bal.iter().map(|(k, v)| format!("{k}={v:.0}")).collect::<Vec<_>>());
        for (from, to, amt) in &txs {
            println!("  {from} -> {to} {amt:.0}");
        }
        return;
    }
    let mut app = SplitterApp {
        people_text: "A, B, C".into(),
        people: Vec::new(),
        expenses: Vec::new(),
        form_desc: String::new(),
        form_payer: "A".into(),
        form_amount: String::new(),
        status: "Atur peserta, lalu tambahkan pengeluaran siapa membayar apa.".into(),
    };
    app.apply_people();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1040.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Bill Splitter", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settle_simple() {
        let people = vec!["A".to_string(), "B".to_string()];
        let expenses = vec![Expense { payer: "A".into(), amount: 100_000.0, desc: String::new() }];
        let bal = balances(&expenses, &people);
        let txs = settle(&bal);
        assert_eq!(txs.len(), 1);
        assert_eq!(txs[0].0, "B");
        assert_eq!(txs[0].1, "A");
        assert!((txs[0].2 - 50_000.0).abs() < 0.01);
    }
}
