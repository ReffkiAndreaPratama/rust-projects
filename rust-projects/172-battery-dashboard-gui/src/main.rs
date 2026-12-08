//! Battery Dashboard GUI (Windows) — persen baterai, status daya, dan
//! estimasi waktu jalan via PowerShell `Get-CimInstance Win32_Battery`.
//! Di desktop tanpa baterai akan dilaporkan tidak ada baterai.
//! Contoh: battery-dashboard-gui [--smoke]

use std::process::Command;
use std::time::{Duration, Instant};
use tools_shared::{args, has_flag};

#[derive(Clone)]
struct BatteryInfo {
    percent: u32,
    status_code: u32,
    device_id: String,
    name: String,
    est_runtime_min: i64,
}

fn status_label(code: u32) -> &'static str {
    match code {
        1 => "Discharging (baterai)",
        2 => "AC / tercolok",
        3 => "Full charge",
        4 => "Low (lemah)",
        5 => "Critical (kritis)",
        6 => "Charging (mengisi)",
        7 => "Fully charged (penuh)",
        8 => "Passive (hemat)",
        9 => "Unknown",
        _ => "Lainnya",
    }
}

fn runtime_label(min: i64) -> String {
    if min <= 0 || min >= 99999 {
        "tidak diketahui".to_string()
    } else {
        format!("{} jam {:02} menit", min / 60, min % 60)
    }
}

fn query_batteries() -> Result<Vec<BatteryInfo>, String> {
    if !cfg!(windows) {
        return Err("query baterai ini memakai PowerShell/Win32_Battery (Windows saja)".into());
    }
    let script = "Get-CimInstance Win32_Battery | ForEach-Object { \"$($_.EstimatedChargeRemaining)|$($_.BatteryStatus)|$($_.DeviceId)|$($_.Name)|$($_.EstimatedRunTime)\" }";
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", script])
        .output()
        .map_err(|e| format!("gagal menjalankan PowerShell: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "query baterai gagal: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut result: Vec<BatteryInfo> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let p: Vec<&str> = line.split('|').collect();
        if p.len() < 5 {
            continue;
        }
        result.push(BatteryInfo {
            percent: p[0].trim().parse().unwrap_or(0),
            status_code: p[1].trim().parse().unwrap_or(9),
            device_id: p[2].trim().to_string(),
            name: p[3].trim().to_string(),
            est_runtime_min: p[4].trim().parse().unwrap_or(-1),
        });
    }
    Ok(result)
}

struct BatteryApp {
    batteries: Vec<BatteryInfo>,
    last_refresh: Instant,
    status: String,
}

impl BatteryApp {
    fn new() -> Self {
        let mut app = BatteryApp {
            batteries: Vec::new(),
            last_refresh: Instant::now(),
            status: String::new(),
        };
        app.refresh();
        app
    }
    fn refresh(&mut self) {
        match query_batteries() {
            Ok(v) => {
                if v.is_empty() {
                    self.status = "Tidak ada baterai terdeteksi (kemungkinan PC desktop / AC saja).".into();
                } else {
                    self.status = format!("{} baterai terbaca.", v.len());
                }
                self.batteries = v;
            }
            Err(e) => {
                self.batteries.clear();
                self.status = format!("Gagal membaca baterai: {e}");
            }
        }
        self.last_refresh = Instant::now();
    }
}

impl eframe::App for BatteryApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_refresh.elapsed() >= Duration::from_secs(15) {
            self.refresh();
        }
        ctx.request_repaint_after(Duration::from_secs(5));
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🔋 Battery Dashboard");
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
            });
            ui.label(&self.status);
            ui.separator();
            if self.batteries.is_empty() {
                ui.label("Tidak ada data baterai saat ini.");
                return;
            }
            for b in self.batteries.clone() {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("{}%", b.percent)).strong().size(28.0));
                        let frac = (b.percent as f32) / 100.0;
                        let col = if b.percent <= 20 {
                            egui::Color32::RED
                        } else if b.percent <= 50 {
                            egui::Color32::from_rgb(240, 180, 80)
                        } else {
                            egui::Color32::GREEN
                        };
                        ui.add(egui::ProgressBar::new(frac).desired_width(320.0).fill(col));
                        ui.label(status_label(b.status_code));
                    });
                    ui.label(format!("Perangkat: {} ({})", b.name, b.device_id));
                    ui.label(format!("Estimasi waktu jalan: {}", runtime_label(b.est_runtime_min)));
                    let warn = b.percent <= 20 && b.status_code == 1;
                    if warn {
                        ui.label(
                            egui::RichText::new("⚠ Baterai lemah — segera colok charger!")
                                .color(egui::Color32::RED)
                                .strong(),
                        );
                    }
                });
            }
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("battery-dashboard-gui — pantau baterai Windows (PowerShell Win32_Battery). --smoke untuk tes query.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match query_batteries() {
            Ok(v) => {
                println!("smoke: {} baterai terdeteksi", v.len());
                for b in &v {
                    println!(
                        "  {}% {} ({}) estimasi {}",
                        b.percent,
                        status_label(b.status_code),
                        b.name,
                        runtime_label(b.est_runtime_min)
                    );
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let app = BatteryApp::new();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([760.0, 480.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Battery Dashboard", options, Box::new(move |_cc| Ok(Box::new(app))));
}
