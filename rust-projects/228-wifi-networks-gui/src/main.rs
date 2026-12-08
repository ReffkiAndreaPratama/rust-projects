//! Wi-Fi Networks GUI (Windows) — pindai jaringan via `netsh wlan show networks`,
//! tampilkan SSID, sinyal persen, autentikasi, kanal/radio bila tersedia.
//! Contoh: wifi-networks-gui [--smoke]

use std::process::Command;
use tools_shared::{args, has_flag};

#[derive(Clone)]
struct WifiNet {
    ssid: String,
    signal: String, // mis. "85%"
    auth: String,
    channel: String,
    radio: String,
}

fn parse_netsh_wlan(text: &str) -> Vec<WifiNet> {
    let mut out: Vec<WifiNet> = Vec::new();
    let mut cur = WifiNet {
        ssid: String::new(),
        signal: String::new(),
        auth: String::new(),
        channel: String::new(),
        radio: String::new(),
    };
    let mut have_ssid = false;
    let mut seen_bssid = false;
    let mut flush = |cur: &mut WifiNet, have: &mut bool, seen_bssid: &mut bool, out: &mut Vec<WifiNet>| {
        if *have && !cur.ssid.is_empty() {
            out.push(cur.clone());
        }
        *cur = WifiNet {
            ssid: String::new(),
            signal: String::new(),
            auth: String::new(),
            channel: String::new(),
            radio: String::new(),
        };
        *have = false;
        *seen_bssid = false;
    };
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with("SSID ") && line.contains(':') {
            flush(&mut cur, &mut have_ssid, &mut seen_bssid, &mut out);
            cur.ssid = line.split_once(':').map(|(_, v)| v.trim().to_string()).unwrap_or_default();
            have_ssid = true;
            continue;
        }
        if !have_ssid {
            continue;
        }
        if line.starts_with("BSSID ") {
            seen_bssid = true;
            continue;
        }
        let _ = seen_bssid;
        // netsh memakai format "Kunci : nilai" (spasi sebelum titik dua)
        if let Some((key, v)) = line.split_once(':') {
            let key = key.trim();
            let v = v.trim();
            if key.eq_ignore_ascii_case("Signal") && cur.signal.is_empty() {
                cur.signal = v.to_string();
            } else if key.eq_ignore_ascii_case("Authentication") && cur.auth.is_empty() {
                cur.auth = v.to_string();
            } else if key.eq_ignore_ascii_case("Channel") && cur.channel.is_empty() {
                cur.channel = v.to_string();
            } else if key.eq_ignore_ascii_case("Radio type") && cur.radio.is_empty() {
                cur.radio = v.to_string();
            }
        }
    }
    flush(&mut cur, &mut have_ssid, &mut seen_bssid, &mut out);
    out
}

fn scan_wifi() -> Result<Vec<WifiNet>, String> {
    if !cfg!(windows) {
        return Err("pindai Wi-Fi memakai netsh wlan (Windows saja)".into());
    }
    let out = Command::new("netsh")
        .args(["wlan", "show", "networks", "mode=bssid"])
        .output()
        .map_err(|e| format!("gagal menjalankan netsh: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if text.trim().is_empty() {
        return Err(format!(
            "netsh tidak menghasilkan output (Wi-Fi mati/tidak ada adapter?): {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(parse_netsh_wlan(&text))
}

fn signal_pct(s: &str) -> Option<f32> {
    s.trim().trim_end_matches('%').parse::<f32>().ok()
}

struct WifiApp {
    networks: Vec<WifiNet>,
    search: String,
    status: String,
}

impl WifiApp {
    fn refresh(&mut self) {
        match scan_wifi() {
            Ok(v) => {
                self.status = format!("{} jaringan terdeteksi.", v.len());
                self.networks = v;
            }
            Err(e) => self.status = format!("Gagal memindai: {e}"),
        }
    }
}

impl eframe::App for WifiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("📶 Wi-Fi Networks");
                ui.label("Cari SSID:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(200.0));
                if ui.button("🔍 Pindai ulang").clicked() {
                    self.refresh();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let needle = self.search.to_ascii_lowercase();
            egui::ScrollArea::vertical().show(ui, |ui| {
                for n in self.networks.clone() {
                    if !needle.is_empty() && !n.ssid.to_ascii_lowercase().contains(&needle) {
                        continue;
                    }
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&n.ssid).strong().size(16.0));
                            if let Some(pct) = signal_pct(&n.signal) {
                                let col = if pct >= 70.0 {
                                    egui::Color32::GREEN
                                } else if pct >= 40.0 {
                                    egui::Color32::from_rgb(140, 210, 90)
                                } else {
                                    egui::Color32::from_rgb(240, 180, 80)
                                };
                                ui.label(egui::RichText::new(n.signal.clone()).color(col).strong());
                            } else {
                                ui.label(&n.signal);
                            }
                        });
                        ui.horizontal(|ui| {
                            if !n.auth.is_empty() {
                                ui.label(format!("🔒 {}", n.auth));
                            }
                            if !n.channel.is_empty() {
                                ui.label(format!("· kanal {}", n.channel));
                            }
                            if !n.radio.is_empty() {
                                ui.label(format!("· {}", n.radio));
                            }
                        });
                        if let Some(pct) = signal_pct(&n.signal) {
                            ui.add(egui::ProgressBar::new((pct / 100.0).clamp(0.0, 1.0)).desired_width(260.0));
                        }
                    });
                }
                if self.networks.is_empty() {
                    ui.label("Belum ada hasil pindai — klik Pindai ulang.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("wifi-networks-gui — pindai jaringan Wi-Fi via netsh. --smoke untuk tes pindai.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match scan_wifi() {
            Ok(v) => {
                println!("smoke: {} jaringan terdeteksi", v.len());
                for n in v.iter().take(6) {
                    println!("  {} signal={} auth={} channel={}", n.ssid, n.signal, n.auth, n.channel);
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = WifiApp {
        networks: Vec::new(),
        search: String::new(),
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([900.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Wi-Fi Networks", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sample() {
        let sample = "SSID 1 : Rumah\n    Authentication : WPA2-Personal\n    Signal : 85%\n    Channel : 6\nSSID 2 : Tetangga\n    Authentication : WPA3-Personal\n    Signal : 40%";
        let v = parse_netsh_wlan(sample);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].signal, "85%");
        assert_eq!(v[1].ssid, "Tetangga");
    }
}
