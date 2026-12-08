//! Cron Builder GUI — susun ekspresi cron 5 field dan lihat 5 jadwal berikutnya.
//! Mendukung *, daftar, rentang, step, dan nama JAN-DEC / SUN-SAT.
//! Semantik DOM/DOW standar cron: bila keduanya dibatasi, salah satu cocok cukup.
//! Contoh: cron-builder-gui [--smoke]

use tools_shared::{args, has_flag, ymd_from_days};

fn field_values(expr: &str, min: i64, max: i64, names: &[(&str, i64)]) -> Result<Vec<i64>, String> {
    let mut values: Vec<i64> = Vec::new();
    for part in expr.split(',') {
        let part = part.trim();
        if part.is_empty() {
            return Err(format!("bagian kosong pada '{expr}'"));
        }
        let (range_part, step) = match part.split_once('/') {
            Some((r, s)) => (r, s.parse::<i64>().map_err(|_| format!("step tidak valid: {s}"))?),
            None => (part, 1),
        };
        if step <= 0 {
            return Err(format!("step harus > 0: {step}"));
        }
        let (lo, hi) = if range_part == "*" {
            (min, max)
        } else if let Some((a, b)) = range_part.split_once('-') {
            (
                parse_value(a, names, min, max)?,
                parse_value(b, names, min, max)?,
            )
        } else {
            let v = parse_value(range_part, names, min, max)?;
            (v, if part.contains('/') { max } else { v })
        };
        if lo > hi {
            return Err(format!("rentang terbalik: '{range_part}'"));
        }
        let mut v = lo;
        while v <= hi {
            if !values.contains(&v) {
                values.push(v);
            }
            v += step;
        }
    }
    values.sort();
    Ok(values)
}

fn parse_value(s: &str, names: &[(&str, i64)], min: i64, max: i64) -> Result<i64, String> {
    let t = s.trim().to_ascii_uppercase();
    for (name, val) in names {
        if t == *name {
            return Ok(*val);
        }
    }
    let v: i64 = t.parse().map_err(|_| format!("nilai tidak dikenal: '{s}'"))?;
    if v < min || v > max {
        return Err(format!("nilai {v} di luar rentang {min}-{max}"));
    }
    Ok(v)
}

#[derive(Clone)]
struct CronExpr {
    minute: String,
    hour: String,
    dom: String,
    month: String,
    dow: String,
}

fn next_runs(expr: &CronExpr, from_epoch: i64, count: usize) -> Result<Vec<i64>, String> {
    let months: [(&str, i64); 12] = [
        ("JAN", 1), ("FEB", 2), ("MAR", 3), ("APR", 4), ("MAY", 5), ("JUN", 6),
        ("JUL", 7), ("AUG", 8), ("SEP", 9), ("OCT", 10), ("NOV", 11), ("DEC", 12),
    ];
    let dows: [(&str, i64); 7] = [
        ("SUN", 0), ("MON", 1), ("TUE", 2), ("WED", 3), ("THU", 4), ("FRI", 5), ("SAT", 6),
    ];
    let minutes = field_values(&expr.minute, 0, 59, &[])?;
    let hours = field_values(&expr.hour, 0, 23, &[])?;
    let doms = field_values(&expr.dom, 1, 31, &[])?;
    let months_v = field_values(&expr.month, 1, 12, &months)?;
    let mut dow_values = field_values(&expr.dow, 0, 7, &dows)?;
    // 7 = Minggu juga
    for v in dow_values.iter_mut() {
        if *v == 7 {
            *v = 0;
        }
    }
    dow_values.sort();
    dow_values.dedup();
    let dom_restricted = expr.dom.trim() != "*";
    let dow_restricted = expr.dow.trim() != "*";

    let start_minute = (from_epoch.div_euclid(60) + 1) * 60;
    let mut out: Vec<i64> = Vec::new();
    let mut t = start_minute;
    let limit = start_minute + 366 * 24 * 3600;
    while t <= limit && out.len() < count {
        let days = t.div_euclid(86_400);
        let tod = t.rem_euclid(86_400);
        let hour = tod / 3600;
        let minute = (tod % 3600) / 60;
        let (y, m, d) = ymd_from_days(days);
        let _ = y;
        let dow = (((days + 4) % 7) + 7) % 7; // 1970-01-01 Kamis; Minggu=0
        if !minutes.contains(&minute) || !hours.contains(&hour) || !months_v.contains(&(m as i64)) {
            t += 60;
            continue;
        }
        let dom_ok = doms.contains(&(d as i64));
        let dow_ok = dow_values.contains(&dow);
        let day_ok = if dom_restricted && dow_restricted {
            dom_ok || dow_ok
        } else if dom_restricted {
            dom_ok
        } else if dow_restricted {
            dow_ok
        } else {
            true
        };
        if day_ok {
            out.push(t);
        }
        t += 60;
    }
    Ok(out)
}

fn label_epoch(ts: i64) -> String {
    let days = ts.div_euclid(86_400);
    let tod = ts.rem_euclid(86_400);
    let (y, m, d) = ymd_from_days(days);
    let dow_names = ["Min", "Sen", "Sel", "Rab", "Kam", "Jum", "Sab"];
    let dow = ((((days + 4) % 7) + 7) % 7) as usize;
    format!(
        "{} {y:04}-{m:02}-{d:02} {:02}:{:02}",
        dow_names[dow],
        tod / 3600,
        (tod % 3600) / 60
    )
}

fn now_epoch() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

struct CronApp {
    expr: CronExpr,
    status: String,
}

impl CronApp {
    fn expression(&self) -> String {
        format!(
            "{} {} {} {} {}",
            self.expr.minute, self.expr.hour, self.expr.dom, self.expr.month, self.expr.dow
        )
    }
}

impl eframe::App for CronApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("⏰ Cron Builder");
            let field = |ui: &mut egui::Ui, label: &str, value: &mut String, hint: &str| {
                ui.horizontal(|ui| {
                    ui.label(format!("{label:<12}"));
                    ui.add(egui::TextEdit::singleline(value).desired_width(180.0).hint_text(hint));
                });
            };
            field(ui, "Menit", &mut self.expr.minute, "0-59  (*, */15, 0,30)");
            field(ui, "Jam", &mut self.expr.hour, "0-23  (9-17)");
            field(ui, "Tanggal", &mut self.expr.dom, "1-31  (*, 1,15)");
            field(ui, "Bulan", &mut self.expr.month, "1-12 / JAN-DEC");
            field(ui, "Hari minggu", &mut self.expr.dow, "0-7 / SUN-SAT");
            ui.horizontal(|ui| {
                let presets: [(&str, CronExpr); 5] = [
                    ("Setiap hari 09:00", CronExpr { minute: "0".into(), hour: "9".into(), dom: "*".into(), month: "*".into(), dow: "*".into() }),
                    ("Tiap 15 menit", CronExpr { minute: "*/15".into(), hour: "*".into(), dom: "*".into(), month: "*".into(), dow: "*".into() }),
                    ("Senin-Jumat 17:30", CronExpr { minute: "30".into(), hour: "17".into(), dom: "*".into(), month: "*".into(), dow: "1-5".into() }),
                    ("Awal bulan", CronExpr { minute: "0".into(), hour: "0".into(), dom: "1".into(), month: "*".into(), dow: "*".into() }),
                    ("Minggu 20:00", CronExpr { minute: "0".into(), hour: "20".into(), dom: "*".into(), month: "*".into(), dow: "SUN".into() }),
                ];
                for (label, preset) in presets {
                    if ui.button(label).clicked() {
                        self.expr = preset;
                    }
                }
            });
            ui.separator();
            ui.label(egui::RichText::new(format!("Ekspresi: {}", self.expression())).strong().monospace());
            match next_runs(&self.expr, now_epoch(), 5) {
                Ok(times) => {
                    if times.is_empty() {
                        ui.label("Tidak ada jadwal dalam 366 hari ke depan untuk ekspresi ini.");
                    }
                    for (i, t) in times.iter().enumerate() {
                        ui.label(format!("{}. {}", i + 1, label_epoch(*t)));
                    }
                }
                Err(e) => {
                    ui.label(egui::RichText::new(format!("Ekspresi tidak valid: {e}")).color(egui::Color32::RED));
                }
            }
            ui.label(&self.status);
            ui.label("Waktu dihitung dari waktu lokal perangkat sebagai epoch (label UTC dari epoch). DOM/DOW: bila keduanya dibatasi, salah satu yang cocok berlaku (semantik cron standar).");
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("cron-builder-gui — susun cron 5 field + 5 jadwal berikutnya. --smoke tes parser.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let expr = CronExpr {
            minute: "*/15".into(),
            hour: "9-17".into(),
            dom: "*".into(),
            month: "*".into(),
            dow: "1-5".into(),
        };
        // Senin 2026-01-05 08:00 UTC = hitung dari days
        let start = tools_shared::days_from_ymd(2026, 1, 5) * 86_400 + 8 * 3600;
        match next_runs(&expr, start, 5) {
            Ok(times) => {
                println!("smoke: {} jadwal dari {}", times.len(), label_epoch(start));
                for t in &times {
                    println!("  {}", label_epoch(*t));
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let app = CronApp {
        expr: CronExpr {
            minute: "0".into(),
            hour: "9".into(),
            dom: "*".into(),
            month: "*".into(),
            dow: "1-5".into(),
        },
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([820.0, 560.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Cron Builder", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_weekday_morning() {
        let expr = CronExpr {
            minute: "0".into(),
            hour: "9".into(),
            dom: "*".into(),
            month: "*".into(),
            dow: "1-5".into(),
        };
        let friday = tools_shared::days_from_ymd(2026, 1, 2) * 86_400 + 10 * 3600;
        let next = next_runs(&expr, friday, 1).unwrap();
        let (y, m, d) = ymd_from_days(next[0].div_euclid(86_400));
        assert_eq!((y, m, d), (2026, 1, 5)); // Senin berikutnya
    }
}
