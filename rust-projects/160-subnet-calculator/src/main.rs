//! Subnet Calculator GUI — hitung network/broadcast/host range dari IP + prefix.
//! Contoh: subnet-calculator [--smoke]

use tools_shared::args;

fn fmt_ip(v: u32) -> String {
    format!(
        "{}.{}.{}.{}",
        (v >> 24) & 0xff,
        (v >> 16) & 0xff,
        (v >> 8) & 0xff,
        v & 0xff
    )
}

fn parse_ip(s: &str) -> Option<u32> {
    let mut v: u32 = 0;
    let parts: Vec<&str> = s.trim().split('.').collect();
    if parts.len() != 4 {
        return None;
    }
    for p in parts {
        let n: u32 = p.parse().ok()?;
        if n > 255 || p.len() > 3 || p.is_empty() {
            return None;
        }
        v = (v << 8) | n;
    }
    Some(v)
}

#[derive(Clone, Debug, PartialEq)]
struct SubnetInfo {
    ip: String,
    prefix: u32,
    mask: String,
    network: String,
    broadcast: String,
    first_host: String,
    last_host: String,
    total_hosts: u64,
    usable_hosts: u64,
}

fn compute(ip_s: &str, prefix: u32) -> Option<SubnetInfo> {
    if prefix > 32 {
        return None;
    }
    let ip = parse_ip(ip_s)?;
    let mask: u32 = if prefix == 0 { 0 } else { u32::MAX << (32 - prefix) };
    let network = ip & mask;
    let broadcast = network | !mask;
    let total: u64 = 1u64 << (32 - prefix);
    let (first, last, usable) = if prefix == 32 {
        (ip, ip, 1)
    } else if prefix == 31 {
        (network, broadcast, 2)
    } else {
        (network + 1, broadcast - 1, total - 2)
    };
    Some(SubnetInfo {
        ip: fmt_ip(ip),
        prefix,
        mask: fmt_ip(mask),
        network: fmt_ip(network),
        broadcast: fmt_ip(broadcast),
        first_host: fmt_ip(first),
        last_host: fmt_ip(last),
        total_hosts: total,
        usable_hosts: usable,
    })
}

struct SubnetApp {
    ip: String,
    prefix: String,
    status: String,
}

impl eframe::App for SubnetApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Subnet Calculator");
            ui.horizontal(|ui| {
                ui.label("Alamat IP:");
                ui.add(egui::TextEdit::singleline(&mut self.ip).desired_width(180.0));
                ui.label("Prefix CIDR:");
                ui.add(egui::TextEdit::singleline(&mut self.prefix).desired_width(60.0));
            });
            ui.separator();
            match self.ip.trim().parse::<u32>().ok().map(|_| ()).and_then(|_| {
                let p: u32 = self.prefix.trim().parse().unwrap_or(u32::MAX);
                compute(self.ip.trim(), p)
            }) {
                Some(info) => {
                    egui::Grid::new("subnet").striped(true).show(ui, |ui| {
                        let row = |ui: &mut egui::Ui, k: &str, v: &str| {
                            ui.label(egui::RichText::new(k).strong());
                            ui.label(egui::RichText::new(v).monospace());
                            ui.end_row();
                        };
                        row(ui, "IP", &info.ip);
                        row(ui, "Prefix", &format!("/{}", info.prefix));
                        row(ui, "Netmask", &info.mask);
                        row(ui, "Network", &info.network);
                        row(ui, "Broadcast", &info.broadcast);
                        row(ui, "Host pertama", &info.first_host);
                        row(ui, "Host terakhir", &info.last_host);
                        row(ui, "Total alamat", &info.total_hosts.to_string());
                        row(ui, "Alamat terpakai (host)", &info.usable_hosts.to_string());
                    });
                }
                None => {
                    ui.label(
                        egui::RichText::new("IP atau prefix tidak valid (IP: 4 oktet 0–255, prefix 0–32).")
                            .color(egui::Color32::RED),
                    );
                }
            }
            ui.label(&self.status);
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("subnet-calculator — hitung subnet dari IP + CIDR. --smoke [ip] [prefix].");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let ip = a.iter().find(|w| !w.starts_with('-')).cloned().unwrap_or_else(|| "192.168.1.10".into());
        let prefix: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(24);
        match compute(&ip, prefix) {
            Some(info) => println!(
                "smoke: {}/{} netmask {} network {} broadcast {} host {}..{} ({} host)",
                info.ip, info.prefix, info.mask, info.network, info.broadcast, info.first_host, info.last_host, info.usable_hosts
            ),
            None => println!("smoke: input tidak valid"),
        }
        return;
    }
    let app = SubnetApp {
        ip: "192.168.1.10".into(),
        prefix: "24".into(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([620.0, 460.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Subnet Calculator",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subnet_math() {
        let info = compute("192.168.1.10", 24).unwrap();
        assert_eq!(info.network, "192.168.1.0");
        assert_eq!(info.broadcast, "192.168.1.255");
        assert_eq!(info.usable_hosts, 254);
        let s = compute("10.0.0.5", 30).unwrap();
        assert_eq!(s.network, "10.0.0.4");
        assert_eq!(s.usable_hosts, 2);
    }
}
