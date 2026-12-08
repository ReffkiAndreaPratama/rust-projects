//! Tax Calculator GUI (Indonesia) — hitung PPh orang pribadi setahun
//! (Pasal 17 UU HPP) dengan PTKP. Ini estimasi edukasi, bukan nasihat pajak resmi.
//! Contoh: tax-calculator-gui [--smoke]

use tools_shared::{args, has_flag};

#[derive(Clone)]
struct TaxResult {
    gross: f64,
    job_cost: f64,
    net: f64,
    ptkp: f64,
    pkp: f64,
    tax: f64,
}

fn bracket_tax(pkp: f64) -> f64 {
    // Bracket Pasal 17 (setelah UU HPP): 5% s.d. 60jt, 15% s.d. 250jt,
    // 25% s.d. 500jt, 30% s.d. 5M, 35% di atasnya.
    const BRACKETS: [(f64, f64); 5] = [
        (60_000_000.0, 0.05),
        (250_000_000.0, 0.15),
        (500_000_000.0, 0.25),
        (5_000_000_000.0, 0.30),
        (f64::INFINITY, 0.35),
    ];
    let mut tax = 0.0;
    let mut prev = 0.0;
    for (limit, rate) in BRACKETS {
        if pkp <= prev {
            break;
        }
        let taxable = pkp.min(limit) - prev;
        tax += taxable * rate;
        prev = limit;
    }
    tax
}

fn compute(gross: f64, employee: bool, married: bool, dependents: usize) -> TaxResult {
    let job_cost = if employee {
        (gross * 0.05).min(6_000_000.0)
    } else {
        0.0
    };
    let net = (gross - job_cost).max(0.0);
    let mut ptkp = 54_000_000.0;
    if married {
        ptkp += 4_500_000.0;
    }
    ptkp += 4_500_000.0 * dependents.min(3) as f64;
    let raw_pkp = (net - ptkp).max(0.0);
    // PKP dibulatkan ke bawah ke ribuan penuh (aturan perpajakan)
    let pkp = (raw_pkp / 1000.0).floor() * 1000.0;
    let tax = bracket_tax(pkp);
    TaxResult {
        gross,
        job_cost,
        net,
        ptkp,
        pkp,
        tax,
    }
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

struct TaxApp {
    gross_text: String,
    employee: bool,
    married: bool,
    dependents: usize,
}

impl TaxApp {
    fn result(&self) -> Option<TaxResult> {
        let gross: f64 = self.gross_text.trim().replace('.', "").replace(',', "").parse().ok()?;
        if gross < 0.0 {
            return None;
        }
        Some(compute(gross, self.employee, self.married, self.dependents))
    }
}

impl eframe::App for TaxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🧮 Kalkulator PPh (Indonesia)");
            ui.label("Estimasi PPh orang pribadi setahun (Pasal 17 UU HPP). Bukan pengganti konsultasi pajak resmi.");
            ui.horizontal(|ui| {
                ui.label("Penghasilan bruto setahun (Rp):");
                ui.add(egui::TextEdit::singleline(&mut self.gross_text).desired_width(240.0).hint_text("240000000"));
            });
            ui.horizontal(|ui| {
                ui.label("Jenis penghasilan:");
                if ui.selectable_label(self.employee, "Karyawan (biaya jabatan 5%, maks 6jt)").clicked() {
                    self.employee = true;
                }
                if ui.selectable_label(!self.employee, "Wiraswasta/lainnya").clicked() {
                    self.employee = false;
                }
            });
            ui.horizontal(|ui| {
                ui.label("Status:");
                if ui.selectable_label(!self.married, "TK (tidak kawin)").clicked() {
                    self.married = false;
                }
                if ui.selectable_label(self.married, "Kawin (K)").clicked() {
                    self.married = true;
                }
                ui.label("Tanggungan:");
                for d in 0..=3usize {
                    if ui.selectable_label(self.dependents == d, d.to_string()).clicked() {
                        self.dependents = d;
                    }
                }
            });
            ui.separator();
            match self.result() {
                Some(r) => {
                    egui::Grid::new("tax").striped(true).show(ui, |ui| {
                        let row = |ui: &mut egui::Ui, k: &str, v: &str| {
                            ui.label(egui::RichText::new(k).strong());
                            ui.label(egui::RichText::new(v).monospace());
                            ui.end_row();
                        };
                        row(ui, "Penghasilan bruto", &fmt_rp(r.gross));
                        row(ui, "Biaya jabatan", &fmt_rp(r.job_cost));
                        row(ui, "Penghasilan neto", &fmt_rp(r.net));
                        row(ui, "PTKP", &fmt_rp(r.ptkp));
                        row(ui, "PKP (dibulatkan ke bawah)", &fmt_rp(r.pkp));
                        row(ui, "PPh setahun", &fmt_rp(r.tax));
                        row(ui, "Rata-rata per bulan", &fmt_rp(r.tax / 12.0));
                        let eff = if r.gross > 0.0 { r.tax / r.gross * 100.0 } else { 0.0 };
                        row(ui, "Tarif efektif dari bruto", &format!("{eff:.2}%"));
                    });
                    if r.tax <= 0.0 {
                        ui.label(egui::RichText::new("Penghasilan neto berada di bawah/di batas PTKP — tidak ada PPh terutang.").color(egui::Color32::GREEN));
                    }
                }
                None => {
                    ui.label(egui::RichText::new("Masukkan penghasilan bruto setahun yang valid (angka rupiah, boleh tanpa pemisah ribuan).").color(egui::Color32::from_rgb(240, 180, 80)));
                }
            }
            ui.label("Tarif progresif: 5% s.d. Rp60jt · 15% s.d. Rp250jt · 25% s.d. Rp500jt · 30% s.d. Rp5M · 35% di atasnya.");
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("tax-calculator-gui — estimasi PPh pribadi Indonesia (Pasal 17 + PTKP). --smoke untuk tes hitung.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let r = compute(240_000_000.0, true, true, 2);
        println!(
            "smoke: bruto {} biaya {} neto {} ptkp {} pkp {} pph {}",
            fmt_rp(r.gross),
            fmt_rp(r.job_cost),
            fmt_rp(r.net),
            fmt_rp(r.ptkp),
            fmt_rp(r.pkp),
            fmt_rp(r.tax)
        );
        return;
    }
    let app = TaxApp {
        gross_text: "240000000".into(),
        employee: true,
        married: true,
        dependents: 2,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([760.0, 560.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Tax Calculator", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_case() {
        let r = compute(240_000_000.0, true, true, 2);
        assert_eq!(r.job_cost, 6_000_000.0);
        assert_eq!(r.ptkp, 67_500_000.0);
        assert_eq!(r.pkp, 166_500_000.0);
        // 60jt*5% + 106.5jt*15% = 3jt + 15.975jt
        assert!((r.tax - 18_975_000.0).abs() < 1.0);
        assert_eq!(compute(50_000_000.0, false, false, 0).tax, 0.0);
    }
}
