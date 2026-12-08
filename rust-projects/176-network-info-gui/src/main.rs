//! Network Info GUI — IP lokal & publik, gateway/DNS (dari ipconfig),
//! dan daftar antarmuka jaringan + total trafiknya (sysinfo).
//! Contoh: network-info-gui [--smoke]

use std::net::UdpSocket;
use std::process::Command;
use sysinfo::Networks;
use tools_shared::{args, format_size, has_flag, http_get};

#[derive(Clone)]
struct IfaceInfo {
    name: String,
    mac: String,
    rx_total: u64,
    tx_total: u64,
}

fn snapshot_interfaces() -> Vec<IfaceInfo> {
    let networks = Networks::new_with_refreshed_list();
    let mut v: Vec<IfaceInfo> = networks
        .iter()
        .map(|(name, data)| IfaceInfo {
            name: name.clone(),
            mac: format!("{}", data.mac_address()),
            rx_total: data.total_received(),
            tx_total: data.total_transmitted(),
        })
        .collect();
    v.sort_by(|a, b| b.rx_total.cmp(&a.rx_total));
    v
}

fn local_ip() -> Option<String> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("8.8.8.8:80").ok()?;
    sock.local_addr().ok().map(|a| a.ip().to_string())
}

fn public_ip() -> Option<String> {
    http_get("https://api.ipify.org?format=text")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s.len() < 64)
}

fn ipconfig_info() -> (String, Vec<String>) {
    // (gateway, dns servers) dari output ipconfig berbahasa Inggris/Indonesia:
    // kita cari baris yang mengandung "Gateway" / "DNS Server" lalu ambil teks setelah ':'.
    if !cfg!(windows) {
        return (String::new(), Vec::new());
    }
    let out = match Command::new("ipconfig").output() {
        Ok(o) => o,
        Err(_) => return (String::new(), Vec::new()),
    };
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut gateway = String::new();
    let mut dns: Vec<String> = Vec::new();
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        if let Some(pos) = line.find(':') {
            let value = line[pos + 1..].trim().to_string();
            if value.is_empty() {
                continue;
            }
            if lower.contains("default gateway") && gateway.is_empty() {
                gateway = value;
            } else if lower.contains("dns server") {
                if !dns.contains(&value) {
                    dns.push(value);
                }
            }
        }
    }
    (gateway, dns)
}

struct NetApp {
    interfaces: Vec<IfaceInfo>,
    local: String,
    public: String,
    gateway: String,
    dns: Vec<String>,
    status: String,
}

impl NetApp {
    fn refresh(&mut self) {
        self.interfaces = snapshot_interfaces();
        self.local = local_ip().unwrap_or_else(|| "(tidak terdeteksi)".into());
        self.public = public_ip().unwrap_or_else(|| "(gagal / offline)".into());
        let (gw, dns) = ipconfig_info();
        self.gateway = if gw.is_empty() { "(tidak terdeteksi)".into() } else { gw };
        self.dns = dns;
        self.status = format!("{} antarmuka terbaca.", self.interfaces.len());
    }
}

impl eframe::App for NetApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🌐 Network Info");
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let dns_text = if self.dns.is_empty() {
                "(tidak terdeteksi)".to_string()
            } else {
                self.dns.join(", ")
            };
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("net").striped(true).show(ui, |ui| {
                    let row = |ui: &mut egui::Ui, k: &str, v: &str| {
                        ui.label(egui::RichText::new(k).strong());
                        ui.label(egui::RichText::new(v).monospace());
                        ui.end_row();
                    };
                    row(ui, "IP lokal utama", &self.local);
                    row(ui, "IP publik", &self.public);
                    row(ui, "Default gateway", &self.gateway);
                    row(ui, "DNS server", &dns_text);
                });
                ui.separator();
                ui.heading("Antarmuka jaringan (total trafik sejak boot sesi)");
                egui::Grid::new("ifaces").striped(true).show(ui, |ui| {
                    for h in ["Antarmuka", "MAC", "Total diterima", "Total terkirim"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for it in self.interfaces.clone() {
                        ui.label(&it.name);
                        ui.label(egui::RichText::new(&it.mac).monospace());
                        ui.label(format_size(it.rx_total));
                        ui.label(format_size(it.tx_total));
                        ui.end_row();
                    }
                });
                if self.interfaces.is_empty() {
                    ui.label("Tidak ada antarmuka terbaca.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("network-info-gui — IP lokal/publik, gateway/DNS, antarmuka + trafik. --smoke untuk tes snapshot.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let ifaces = snapshot_interfaces();
        println!("smoke: {} antarmuka; IP lokal {}; IP publik {}", ifaces.len(), local_ip().unwrap_or_else(|| "?".into()), public_ip().unwrap_or_else(|| "?".into()));
        for it in ifaces.iter().take(4) {
            println!("  {} mac {} rx {} tx {}", it.name, it.mac, format_size(it.rx_total), format_size(it.tx_total));
        }
        let (gw, dns) = ipconfig_info();
        println!("smoke: gateway={gw} dns={dns:?}");
        return;
    }
    let mut app = NetApp {
        interfaces: Vec::new(),
        local: String::new(),
        public: String::new(),
        gateway: String::new(),
        dns: Vec::new(),
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Network Info", options, Box::new(move |_cc| Ok(Box::new(app))));
}
