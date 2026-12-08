//! USB Devices GUI (Windows) — daftar perangkat terpasang via PowerShell
//! `Get-PnpDevice` (kelas USB/HID/Bluetooth/audio), cari/filter.
//! Contoh: usb-devices-gui [--smoke]

use std::process::Command;
use tools_shared::{args, has_flag, parse_csv};

#[derive(Clone)]
struct Device {
    class: String,
    name: String,
    status: String,
    instance_id: String,
}

fn query_devices() -> Result<Vec<Device>, String> {
    if !cfg!(windows) {
        return Err("daftar perangkat memakai PowerShell Get-PnpDevice (Windows saja)".into());
    }
    let script = "Get-PnpDevice -PresentOnly | Where-Object { $_.Class -in 'USB','HIDClass','Bluetooth','AudioEndpoint','MEDIA','Ports','Mouse','Keyboard' } | Sort-Object Class,FriendlyName | Select-Object Class,FriendlyName,Status,InstanceId | ConvertTo-Csv -NoTypeInformation";
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", script])
        .output()
        .map_err(|e| format!("gagal menjalankan PowerShell: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "Get-PnpDevice gagal: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let rows = parse_csv(&text);
    let mut result: Vec<Device> = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        if i == 0 || r.len() < 4 {
            continue;
        }
        result.push(Device {
            class: r[0].trim().to_string(),
            name: r[1].trim().to_string(),
            status: r[2].trim().to_string(),
            instance_id: r[3].trim().to_string(),
        });
    }
    Ok(result)
}

struct UsbApp {
    devices: Vec<Device>,
    search: String,
    status: String,
}

impl UsbApp {
    fn refresh(&mut self) {
        match query_devices() {
            Ok(v) => {
                self.status = format!("{} perangkat (USB/HID/Bluetooth/audio/dll) terbaca.", v.len());
                self.devices = v;
            }
            Err(e) => self.status = format!("Gagal membaca perangkat: {e}"),
        }
    }
}

impl eframe::App for UsbApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🔌 USB & Devices");
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(240.0));
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let needle = self.search.to_ascii_lowercase();
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("devices").striped(true).show(ui, |ui| {
                    for h in ["Perangkat", "Kelas", "Status", "Instance ID"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for d in self.devices.clone() {
                        if !needle.is_empty()
                            && !d.name.to_ascii_lowercase().contains(&needle)
                            && !d.class.to_ascii_lowercase().contains(&needle)
                            && !d.instance_id.to_ascii_lowercase().contains(&needle)
                        {
                            continue;
                        }
                        let ok = d.status.eq_ignore_ascii_case("OK");
                        ui.label(egui::RichText::new(&d.name).strong());
                        ui.label(&d.class);
                        ui.label(egui::RichText::new(&d.status).color(if ok { egui::Color32::GREEN } else { egui::Color32::from_rgb(240, 180, 80) }));
                        let mut iid = d.instance_id.clone();
                        if iid.chars().count() > 70 {
                            iid = format!("{}…", iid.chars().take(70).collect::<String>());
                        }
                        ui.label(egui::RichText::new(iid).monospace());
                        ui.end_row();
                    }
                });
                if self.devices.is_empty() {
                    ui.label("Belum ada data — klik Segarkan.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("usb-devices-gui — daftar perangkat USB/HID/Bluetooth via Get-PnpDevice. --smoke untuk tes query.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match query_devices() {
            Ok(v) => {
                println!("smoke: {} perangkat terpasang", v.len());
                for d in v.iter().take(6) {
                    println!("  [{}] {} ({})", d.status, d.name, d.class);
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = UsbApp {
        devices: Vec::new(),
        search: String::new(),
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1180.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("USB Devices", options, Box::new(move |_cc| Ok(Box::new(app))));
}
