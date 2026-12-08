//! Retirement Planner GUI — proyeksi dana pensiun deterministik + Monte Carlo.
//! Return tahunan diasumsikan menyebar normal (mean = target riil setelah inflasi,
//! volatilitas bisa diatur); hasilnya: peluang mencapai target saat pensiun,
//! garis deterministik, dan pita persentil P10–P90.
//! Contoh: retirement-planner-gui [--smoke]

use tools_shared::{args, has_flag, Rng};

#[derive(Clone)]
struct Params {
    current_age: f64,
    retire_age: f64,
    life_age: f64,
    current_savings: f64,
    monthly: f64,
    annual_return_pct: f64,
    inflation_pct: f64,
    volatility_pct: f64,
    target: f64,
}

fn real_return(p: &Params) -> f64 {
    (1.0 + p.annual_return_pct / 100.0) / (1.0 + p.inflation_pct / 100.0) - 1.0
}

fn rand_unit(rng: &mut Rng) -> f64 {
    ((rng.next_u64() >> 11) as f64) / ((1u64 << 53) as f64)
}

fn rand_normal(rng: &mut Rng) -> f64 {
    // Box-Muller
    let u1 = rand_unit(rng).max(1e-12);
    let u2 = rand_unit(rng);
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

struct Projection {
    years: Vec<f64>,              // daftar usia (awal .. akhir)
    deterministic: Vec<f64>,      // saldo per tahun (riil)
    bands: Vec<(f64, f64, f64)>,  // per tahun: (P10, median, P90)
    success_pct: f64,             // peluang saldo saat pensiun >= target
    retire_balance_det: f64,
    retire_balance_med: f64,
}

fn simulate(p: &Params, seed: u64, mc_paths: usize) -> Projection {
    let years_total = ((p.life_age - p.current_age).floor() as i64).max(1);
    let retire_year = ((p.retire_age - p.current_age).floor() as i64).clamp(0, years_total);
    let rr = real_return(p);
    let vol = p.volatility_pct / 100.0;
    let mut years: Vec<f64> = Vec::new();
    let mut deterministic: Vec<f64> = Vec::new();
    let mut bal = p.current_savings;
    for y in 0..=years_total {
        years.push(p.current_age + y as f64);
        deterministic.push(bal);
        let contrib = if y < retire_year { p.monthly * 12.0 } else { 0.0 };
        bal = bal * (1.0 + rr) + contrib;
    }
    let retire_balance_det = deterministic[retire_year as usize];
    let mut rng = Rng::new(seed);
    let mut paths: Vec<Vec<f64>> = Vec::with_capacity(mc_paths);
    let mut success = 0usize;
    for _ in 0..mc_paths.max(1) {
        let mut b = p.current_savings;
        let mut row: Vec<f64> = Vec::with_capacity((years_total + 1) as usize);
        for y in 0..=years_total {
            row.push(b);
            let contrib = if y < retire_year { p.monthly * 12.0 } else { 0.0 };
            let r = rr + vol * rand_normal(&mut rng);
            b = (b * (1.0 + r) + contrib).max(0.0);
        }
        if row[retire_year as usize] >= p.target {
            success += 1;
        }
        paths.push(row);
    }
    let mut bands: Vec<(f64, f64, f64)> = Vec::new();
    for y in 0..=(years_total as usize) {
        let mut col: Vec<f64> = paths.iter().map(|r| r[y]).collect();
        col.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let pick = |frac: f64| -> f64 {
            let idx = ((frac * (col.len() as f64 - 1.0)).round() as usize).min(col.len() - 1);
            col[idx]
        };
        bands.push((pick(0.10), pick(0.50), pick(0.90)));
    }
    Projection {
        retire_balance_med: bands[retire_year as usize].1,
        success_pct: success as f64 / paths.len().max(1) as f64 * 100.0,
        years,
        deterministic,
        bands,
        retire_balance_det,
    }
}

fn fmt_money(v: f64) -> String {
    let neg = v < 0.0;
    let mut digits = format!("{}", v.abs().round() as u64);
    let mut grouped = String::new();
    while digits.len() > 3 {
        let cut = digits.len() - 3;
        grouped = format!(".{}{}", &digits[cut..], grouped);
        digits.truncate(cut);
    }
    grouped = format!("{digits}{grouped}");
    if neg {
        format!("-Rp{grouped}")
    } else {
        format!("Rp{grouped}")
    }
}

struct PlannerApp {
    p: Params,
    seed: u64,
    result: Option<Projection>,
    status: String,
}

impl PlannerApp {
    fn run(&mut self) {
        self.result = Some(simulate(&self.p, self.seed, 300));
        self.status = "Monte Carlo 300 jalur selesai (return riil setelah inflasi).".into();
    }
}

impl eframe::App for PlannerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("params").default_width(330.0).show(ctx, |ui| {
            ui.heading("Parameter");
            let slider = |ui: &mut egui::Ui, label: &str, v: &mut f64, range: std::ops::RangeInclusive<f64>, suffix: &str| {
                ui.horizontal(|ui| {
                    ui.label(label);
                    ui.add(egui::Slider::new(v, range).suffix(suffix));
                });
            };
            slider(ui, "Umur sekarang", &mut self.p.current_age, 18.0..=70.0, " th");
            slider(ui, "Umur pensiun", &mut self.p.retire_age, 30.0..=85.0, " th");
            slider(ui, "Harapan umur", &mut self.p.life_age, 60.0..=100.0, " th");
            slider(ui, "Tabungan sekarang (jt Rp)", &mut self.p.current_savings, 0.0..=5000.0, "");
            slider(ui, "Setoran / bulan (jt Rp)", &mut self.p.monthly, 0.0..=50.0, "");
            slider(ui, "Return nominal / thn", &mut self.p.annual_return_pct, 0.0..=20.0, "%");
            slider(ui, "Inflasi / thn", &mut self.p.inflation_pct, 0.0..=15.0, "%");
            slider(ui, "Volatilitas (sd)", &mut self.p.volatility_pct, 1.0..=40.0, "%");
            slider(ui, "Target saat pensiun (jt Rp)", &mut self.p.target, 0.0..=10000.0, "");
            ui.label(format!("Return riil: {:.2}% / tahun", real_return(&self.p) * 100.0));
            if ui.button("🎲 Jalankan Monte Carlo").clicked() {
                self.seed = self.seed.wrapping_add(1).max(7);
                self.run();
            }
            ui.label(&self.status);
            ui.label("Angka dalam jutaan rupiah; nilai slider tabungan/setoran/target dikalikan itu saat tampil.");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            match &self.result {
                None => ui.label("Klik Jalankan Monte Carlo untuk melihat proyeksi."),
                Some(r) => {
                    let p = &self.p;
                    ui.horizontal(|ui| {
                        ui.label(format!(
                            "Deterministik saat pensiun: {}",
                            fmt_money(r.retire_balance_det * 1_000_000.0)
                        ));
                        ui.label(format!(
                            "Median MC: {}",
                            fmt_money(r.retire_balance_med * 1_000_000.0)
                        ));
                        let col = if r.success_pct >= 70.0 {
                            egui::Color32::GREEN
                        } else if r.success_pct >= 40.0 {
                            egui::Color32::from_rgb(240, 180, 80)
                        } else {
                            egui::Color32::RED
                        };
                        ui.label(
                            egui::RichText::new(format!(
                                "Peluang capai target {}: {:.0}%",
                                fmt_money(p.target * 1_000_000.0),
                                r.success_pct
                            ))
                            .color(col)
                            .strong(),
                        );
                    });
                    let avail = ui.available_size();
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(avail.x, (avail.y * 0.82).max(220.0)),
                        egui::Sense::hover(),
                    );
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(24, 26, 32));
                    let max_v = r
                        .bands
                        .iter()
                        .map(|b| b.2)
                        .fold(0.0f64, f64::max)
                        .max(r.deterministic.iter().cloned().fold(0.0f64, f64::max))
                        .max(1.0);
                    let x_of = |i: usize| -> f32 {
                        rect.left() + 70.0 + i as f32 / ((r.years.len().saturating_sub(1)).max(1) as f32) * (rect.width() - 90.0)
                    };
                    let y_of = |v: f64| -> f32 {
                        rect.bottom() - 36.0 - (v / max_v) as f32 * (rect.height() - 56.0)
                    };
                    for g in 0..=4 {
                        let v = max_v * g as f64 / 4.0;
                        let y = y_of(v);
                        painter.line_segment(
                            [egui::pos2(rect.left() + 64.0, y), egui::pos2(rect.right() - 16.0, y)],
                            egui::Stroke::new(1.0, egui::Color32::from_rgb(55, 60, 72)),
                        );
                        painter.text(
                            egui::pos2(rect.left() + 4.0, y),
                            egui::Align2::LEFT_CENTER,
                            format!("{:.0}jt", v),
                            egui::FontId::monospace(11.0),
                            egui::Color32::LIGHT_GRAY,
                        );
                    }
                    // pita P10-P90
                    let mut upper: Vec<egui::Pos2> = Vec::new();
                    let mut lower: Vec<egui::Pos2> = Vec::new();
                    for (i, b) in r.bands.iter().enumerate() {
                        upper.push(egui::pos2(x_of(i), y_of(b.2)));
                        lower.push(egui::pos2(x_of(i), y_of(b.0)));
                    }
                    if upper.len() > 2 {
                        let mut poly = upper.clone();
                        poly.extend(lower.iter().rev().copied());
                        painter.add(egui::Shape::convex_polygon(
                            poly,
                            egui::Color32::from_rgba_unmultiplied(90, 150, 255, 55),
                            egui::Stroke::NONE,
                        ));
                    }
                    let path = |vals: &[f64]| -> Vec<egui::Pos2> {
                        vals.iter().enumerate().map(|(i, v)| egui::pos2(x_of(i), y_of(*v))).collect()
                    };
                    for w in path(&r.deterministic).windows(2) {
                        painter.line_segment([w[0], w[1]], egui::Stroke::new(2.0, egui::Color32::from_rgb(80, 220, 140)));
                    }
                    let medians: Vec<f64> = r.bands.iter().map(|b| b.1).collect();
                    for w in path(&medians).windows(2) {
                        painter.line_segment([w[0], w[1]], egui::Stroke::new(1.5, egui::Color32::from_rgb(150, 190, 255)));
                    }
                    // garis umur pensiun
                    let retire_idx = ((p.retire_age - p.current_age).floor() as i64).clamp(0, r.years.len() as i64 - 1) as usize;
                    let rx = x_of(retire_idx);
                    painter.line_segment(
                        [egui::pos2(rx, rect.top() + 10.0), egui::pos2(rx, rect.bottom() - 32.0)],
                        egui::Stroke::new(1.5, egui::Color32::from_rgb(240, 180, 80)),
                    );
                    painter.text(
                        egui::pos2(rx, rect.top() + 16.0),
                        egui::Align2::CENTER_CENTER,
                        "pensiun",
                        egui::FontId::default(),
                        egui::Color32::from_rgb(240, 180, 80),
                    );
                    if let (Some(f), Some(l)) = (r.years.first(), r.years.last()) {
                        painter.text(egui::pos2(rect.left() + 70.0, rect.bottom() - 14.0), egui::Align2::LEFT_CENTER, format!("umur {f:.0}"), egui::FontId::monospace(11.0), egui::Color32::GRAY);
                        painter.text(egui::pos2(rect.right() - 16.0, rect.bottom() - 14.0), egui::Align2::RIGHT_CENTER, format!("umur {l:.0}"), egui::FontId::monospace(11.0), egui::Color32::GRAY);
                    }
                    ui.label(egui::RichText::new("Hijau = deterministik · Biru muda = median MC · Pita biru = P10–P90 (semua dalam Rp riil, jutaan).").color(egui::Color32::GRAY))
                }
            }
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("retirement-planner-gui — proyeksi pensiun deterministik + Monte Carlo. --smoke untuk tes simulasi.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let p = Params {
            current_age: 30.0,
            retire_age: 60.0,
            life_age: 85.0,
            current_savings: 100.0,
            monthly: 5.0,
            annual_return_pct: 8.0,
            inflation_pct: 3.0,
            volatility_pct: 15.0,
            target: 2000.0,
        };
        let r = simulate(&p, 42, 200);
        println!(
            "smoke: pensiun deterministik {} (Rp{:.0} jt), median MC {:.0} jt, peluang capai target {:.0}%",
            fmt_money(r.retire_balance_det * 1_000_000.0),
            r.retire_balance_det,
            r.retire_balance_med,
            r.success_pct
        );
        return;
    }
    let mut app = PlannerApp {
        p: Params {
            current_age: 30.0,
            retire_age: 60.0,
            life_age: 85.0,
            current_savings: 100.0,
            monthly: 5.0,
            annual_return_pct: 8.0,
            inflation_pct: 3.0,
            volatility_pct: 15.0,
            target: 2000.0,
        },
        seed: 42,
        result: None,
        status: String::new(),
    };
    app.run();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1120.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Retirement Planner", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_grows() {
        let p = Params {
            current_age: 30.0,
            retire_age: 40.0,
            life_age: 50.0,
            current_savings: 100.0,
            monthly: 1.0,
            annual_return_pct: 10.0,
            inflation_pct: 0.0,
            volatility_pct: 0.0,
            target: 100.0,
        };
        let r = simulate(&p, 1, 10);
        assert!(r.retire_balance_det > 100.0);
        assert!(r.success_pct >= 99.0);
    }
}
