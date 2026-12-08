//! Printers GUI (Windows) — daftar printer dari PowerShell `Get-Printer`
//! (nama, driver, port, status) plus printer default sistem.
//! Contoh: printers-gui [--smoke]

use std::process::Command;
use tools_shared::{args, has_flag, parse_csv};

#[derive(Clone)]
struct Printer {
    name: String,
    driver: String,
    port: String,
    status: String,
    is_default: bool,
}

fn status_label(code: &str) -> String {
    match code.trim() {
        "2" => "Siaga (idle)".to_string(),
        "3" => "Mencetak".to_string(),
        "4" => "Pemanasan".to_string(),
        "5" => "Berhenti mencetak".to_string(),
        "6" => "Offline".to_string(),
        "7" => "Antrian penuh".to_string(),
        "8" => "Error".to_string(),
        "9" => "Menghapus".to_string(),
        other => other.to_string(),
    }
}

fn query_printers() -> Result<Vec<Printer>, String> {
    if !cfg!(windows) {
        return Err("daftar printer memakai PowerShell Get-Printer (Windows saja)".into());
    }
    let script = "$d = (Get-CimInstance Win32_Printer | Where-Object { $_.Default }).Name; \"DEFAULT_PRINTER=$d\"; Get-Printer | Select-Object Name,DriverName,PortName,PrinterStatus | ConvertTo-Csv -NoTypeInformation";
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", script])
        .output()
        .map_err(|e| format!("gagal menjalankan PowerShell: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "Get-Printer gagal: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut default_name = String::new();
    let mut csv_text = String::new();
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("DEFAULT_PRINTER=") {
            default_name = v.trim().to_string();
        } else {
            csv_text.push_str(line);
            csv_text.push('\n');
        }
    }
    let rows = parse_csv(&csv_text);
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let header = &rows[0];
    let col = |name: &str| header.iter().position(|h| h.eq_ignore_ascii_case(name)).unwrap_or(usize::MAX);
    let (ci_name, ci_driver, ci_port, ci_status) = (col("Name"), col("DriverName"), col("PortName"), col("PrinterStatus"));
    let get = |r: &Vec<String>, idx: usize| -> String {
        if idx == usize::MAX {
            String::new()
        } else {
            r.get(idx).cloned().unwrap_or_default()
        }
    };
    let mut result: Vec<Printer> = Vec::new();
    for r in rows.iter().skip(1) {
        let name = get(r, ci_name);
        if name.is_empty() {
            continue;
        }
        let is_default = !default_name.is_empty() && name.eq_ignore_ascii_case(&default_name);
        result.push(Printer {
            is_default,
            name,
            driver: get(r, ci_driver),
            port: get(r, ci_port),
            status: status_label(&get(r, ci_status)),
        });
    }
    result.sort_by_key(|p| if p.is_default { 0 } else { 1 });
    Ok(result)
}

struct PrintersApp {
    printers: Vec<Printer>,
    status: String,
}

impl PrintersApp {
    fn refresh(&mut self) {
        match query_printers() {
            Ok(v) => {
                let def = v.iter().find(|p| p.is_default).map(|p| p.name.clone());
                self.status = format!(
                    "{} printer terbaca{}",
                    v.len(),
                    def.map(|d| format!(" · default: {d}")).unwrap_or_default()
                );
                self.printers = v;
            }
            Err(e) => self.status = format!("Gagal membaca printer: {e}"),
        }
    }
}

impl eframe::App for PrintersApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🖨️ Printers");
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("printers").striped(true).show(ui, |ui| {
                    for h in ["Printer", "Status", "Driver", "Port"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for p in self.printers.clone() {
                        let label = if p.is_default { format!("⭐ {}", p.name) } else { p.name.clone() };
                        ui.label(egui::RichText::new(label).strong());
                        ui.label(&p.status);
                        ui.label(&p.driver);
                        ui.label(egui::RichText::new(p.port).monospace());
                        ui.end_row();
                    }
                });
                if self.printers.is_empty() {
                    ui.label("Belum ada data — klik Segarkan.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("printers-gui — daftar printer Windows via Get-Printer. --smoke untuk tes query.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match query_printers() {
            Ok(v) => {
                println!("smoke: {} printer", v.len());
                for p in v.iter().take(5) {
                    println!(
                        "  {}{} [{}] driver={} port={}",
                        if p.is_default { "⭐ " } else { "" },
                        p.name,
                        p.status,
                        p.driver,
                        p.port
                    );
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = PrintersApp {
        printers: Vec::new(),
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1020.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Printers", options, Box::new(move |_cc| Ok(Box::new(app))));
}
