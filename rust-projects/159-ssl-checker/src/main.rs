//! SSL Checker GUI — periksa sertifikat TLS host: handshake asli (native-tls),
//! tampilkan subject/issuer/tanggal berlaku/fingerprint SHA-256.
//! Contoh: ssl-checker [host] [--smoke]

use sha2::{Digest, Sha256};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;
use tools_shared::{args, flag_value};

fn check_cert(host: &str, port: u16) -> Result<String, String> {
    let addr = (host, port)
        .to_socket_addrs()
        .map_err(|e| format!("resolve gagal: {e}"))?
        .next()
        .ok_or("tidak ada alamat untuk host")?;
    let stream = TcpStream::connect_timeout(&addr, Duration::from_secs(10))
        .map_err(|e| format!("connect gagal: {e}"))?;
    let connector =
        native_tls::TlsConnector::new().map_err(|e| format!("connector TLS gagal: {e}"))?;
    let tls = connector
        .connect(host, stream)
        .map_err(|e| format!("handshake TLS gagal: {e}"))?;
    let cert = tls
        .peer_certificate()
        .map_err(|e| format!("tidak bisa membaca sertifikat: {e}"))?
        .ok_or("server tidak mengirim sertifikat")?;
    let der = cert.to_der().map_err(|e| format!("to_der gagal: {e}"))?;
    let parsed = x509_parser::parse_x509_certificate(&der)
        .map_err(|e| format!("parse sertifikat gagal: {e}"))?
        .1;
    let fingerprint = format!("{:x}", Sha256::digest(&der));
    let mut fp_grouped = String::new();
    for (i, chunk) in fingerprint.as_bytes().chunks(4).enumerate() {
        if i > 0 {
            fp_grouped.push(':');
        }
        fp_grouped.push_str(std::str::from_utf8(chunk).unwrap_or(""));
    }
    Ok(format!(
        "Host      : {host}:{port}\nSubject   : {}\nIssuer    : {}\nBerlaku dari : {}\nBerlaku sampai : {}\nSHA-256   : {fp_grouped}",
        parsed.subject(),
        parsed.issuer(),
        parsed.validity().not_before,
        parsed.validity().not_after
    ))
}

struct SslApp {
    host: String,
    port: String,
    result: String,
    status: String,
}

impl SslApp {
    fn check(&mut self) {
        let port: u16 = self.port.trim().parse().unwrap_or(443);
        match check_cert(self.host.trim(), port) {
            Ok(info) => {
                self.result = info;
                self.status = "Sertifikat berhasil dibaca.".into();
            }
            Err(e) => {
                self.result.clear();
                self.status = format!("Gagal: {e}");
            }
        }
    }
}

impl eframe::App for SslApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🔒 SSL Checker");
            ui.horizontal(|ui| {
                ui.label("Host:");
                ui.add(egui::TextEdit::singleline(&mut self.host).desired_width(320.0).hint_text("example.com"));
                ui.label("Port:");
                ui.add(egui::TextEdit::singleline(&mut self.port).desired_width(70.0));
                if ui.button("Periksa sertifikat").clicked() {
                    self.check();
                }
            });
            ui.label(&self.status);
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(egui::RichText::new(&self.result).monospace());
                if self.result.is_empty() {
                    ui.label("Hasil pemeriksaan sertifikat akan tampil di sini.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let host = flag_value(&a, "--host")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "example.com".into());
    let port: u16 = flag_value(&a, "--port")
        .and_then(|v| v.parse().ok())
        .unwrap_or(443);
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("ssl-checker [host] [--port N] — periksa sertifikat TLS asli. --smoke untuk tes handshake.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match check_cert(&host, port) {
            Ok(info) => println!("smoke:\n{info}"),
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = SslApp {
        host: host.clone(),
        port: port.to_string(),
        result: String::new(),
        status: String::new(),
    };
    app.check();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([860.0, 560.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "SSL Checker",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
