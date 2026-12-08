//! TCP Forwarder GUI — dengarkan di port lokal, teruskan semua koneksi
//! ke host:port target (dua arah), tampilkan statistik byte per arah.
//! Contoh: tcp-forwarder-gui [--smoke]  (smoke: echo server lokal lewat forwarder)

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tools_shared::{args, has_flag};

#[derive(Default)]
struct Stats {
    rx: Arc<AtomicU64>, // target -> client
    tx: Arc<AtomicU64>, // client -> target
    conns: AtomicU64,
}

fn copy_counted(mut src: TcpStream, mut dst: TcpStream, counter: Arc<AtomicU64>) -> io::Result<u64> {
    let _ = dst.set_nodelay(true);
    let mut buf = [0u8; 8192];
    let mut total = 0u64;
    loop {
        match src.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                dst.write_all(&buf[..n])?;
                total += n as u64;
                counter.fetch_add(n as u64, Ordering::Relaxed);
            }
            Err(_) => break,
        }
    }
    let _ = dst.shutdown(std::net::Shutdown::Write);
    Ok(total)
}

fn start_forwarder(
    listen_port: u16,
    target_host: &str,
    target_port: u16,
    stop: Arc<AtomicBool>,
    stats: Arc<Stats>,
) -> Result<std::thread::JoinHandle<()>, String> {
    let listener = TcpListener::bind(("0.0.0.0", listen_port))
        .map_err(|e| format!("gagal bind port {listen_port}: {e}"))?;
    listener.set_nonblocking(true).ok();
    let target = format!("{target_host}:{target_port}");
    let handle = std::thread::spawn(move || {
        while !stop.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((client, _)) => {
                    stats.conns.fetch_add(1, Ordering::Relaxed);
                    let stats_up = Arc::clone(&stats);
                    let stats_down = Arc::clone(&stats);
                    let target = target.clone();
                    std::thread::spawn(move || {
                        let upstream = match TcpStream::connect(&target) {
                            Ok(s) => s,
                            Err(_) => return,
                        };
                        let _ = upstream.set_nodelay(true);
                        let Ok(client_read) = client.try_clone() else { return };
                        let Ok(up_read) = upstream.try_clone() else { return };
                        let down_handle = std::thread::spawn(move || {
                            let _ = copy_counted(up_read, client, Arc::clone(&stats_down.rx));
                        });
                        let _ = copy_counted(client_read, upstream, Arc::clone(&stats_up.tx));
                        let _ = down_handle.join();
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(30));
                }
                Err(_) => break,
            }
        }
    });
    Ok(handle)
}

fn fmt_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.2} MB", bytes as f64 / 1024.0 / 1024.0)
    }
}

struct ForwarderApp {
    listen_port: String,
    target_host: String,
    target_port: String,
    running: bool,
    stop: Option<Arc<AtomicBool>>,
    stats: Arc<Stats>,
    handle: Option<std::thread::JoinHandle<()>>,
    status: String,
}

impl ForwarderApp {
    fn toggle(&mut self) {
        if self.running {
            if let Some(stop) = &self.stop {
                stop.store(true, Ordering::Relaxed);
            }
            self.running = false;
            self.status = "Forwarder dihentikan.".into();
            return;
        }
        let port: u16 = self.listen_port.trim().parse().unwrap_or(0);
        let tport: u16 = self.target_port.trim().parse().unwrap_or(0);
        if port == 0 || tport == 0 || self.target_host.trim().is_empty() {
            self.status = "Port dengar, host target, dan port target wajib valid.".into();
            return;
        }
        self.stats = Arc::new(Stats::default());
        let stop = Arc::new(AtomicBool::new(false));
        match start_forwarder(port, self.target_host.trim(), tport, Arc::clone(&stop), Arc::clone(&self.stats)) {
            Ok(handle) => {
                self.handle = Some(handle);
                self.stop = Some(stop);
                self.running = true;
                self.status = format!("Mendengarkan di 0.0.0.0:{port} -> {}:{tport}", self.target_host.trim());
            }
            Err(e) => self.status = e,
        }
    }
}

impl eframe::App for ForwarderApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.running {
            ctx.request_repaint_after(Duration::from_millis(400));
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🔀 TCP Forwarder");
            ui.horizontal(|ui| {
                ui.label("Port dengar lokal:");
                ui.add(egui::TextEdit::singleline(&mut self.listen_port).desired_width(80.0));
                ui.label("Target host:");
                ui.add(egui::TextEdit::singleline(&mut self.target_host).desired_width(200.0));
                ui.label("Target port:");
                ui.add(egui::TextEdit::singleline(&mut self.target_port).desired_width(80.0));
                if ui.button(if self.running { "⏹ Berhenti" } else { "▶ Mulai forwarder" }).clicked() {
                    self.toggle();
                }
            });
            ui.label(&self.status);
            ui.separator();
            ui.label(format!("Koneksi diterima: {}", self.stats.conns.load(Ordering::Relaxed)));
            ui.label(format!("Client -> target: {}", fmt_size(self.stats.tx.load(Ordering::Relaxed))));
            ui.label(format!("Target -> client: {}", fmt_size(self.stats.rx.load(Ordering::Relaxed))));
            ui.label("Contoh: dengar 8080 -> 127.0.0.1:3000 lalu aplikasi lain terhubung ke localhost:8080.");
        });
    }
}

fn smoke() -> Result<String, String> {
    use std::net::TcpListener;
    // echo server
    let echo_listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let echo_port = echo_listener.local_addr().map_err(|e| e.to_string())?.port();
    std::thread::spawn(move || {
        if let Ok((mut s, _)) = echo_listener.accept() {
            let mut buf = [0u8; 1024];
            if let Ok(n) = s.read(&mut buf) {
                let _ = s.write_all(&buf[..n]);
            }
            std::thread::sleep(Duration::from_millis(150));
        }
    });
    let stop = Arc::new(AtomicBool::new(false));
    let stats = Arc::new(Stats::default());
    let fwd_port = {
        // cari port bebas sesaat
        let l = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        l.local_addr().map_err(|e| e.to_string())?.port()
    };
    let _handle = start_forwarder(fwd_port, "127.0.0.1", echo_port, Arc::clone(&stop), Arc::clone(&stats))?;
    std::thread::sleep(Duration::from_millis(150));
    let mut client = TcpStream::connect(("127.0.0.1", fwd_port)).map_err(|e| format!("connect via forwarder gagal: {e}"))?;
    client.write_all(b"halo-forwarder").map_err(|e| e.to_string())?;
    let mut buf = [0u8; 64];
    client.set_read_timeout(Some(Duration::from_secs(3))).ok();
    let n = client.read(&mut buf).map_err(|e| format!("baca balasan gagal: {e}"))?;
    let echoed = String::from_utf8_lossy(&buf[..n]).into_owned();
    stop.store(true, Ordering::Relaxed);
    if echoed == "halo-forwarder" {
        Ok(format!(
            "echo lewat forwarder OK (\"{echoed}\"), statistik tx={} rx={} conn={}",
            stats.tx.load(Ordering::Relaxed),
            stats.rx.load(Ordering::Relaxed),
            stats.conns.load(Ordering::Relaxed)
        ))
    } else {
        Err(format!("balasan tak terduga: {echoed:?}"))
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("tcp-forwarder-gui — teruskan port lokal ke target (TCP dua arah). --smoke: tes echo lewat forwarder lokal.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match smoke() {
            Ok(m) => println!("smoke: {m}"),
            Err(e) => println!("smoke: gagal: {e}"),
        }
        return;
    }
    let app = ForwarderApp {
        listen_port: "18080".into(),
        target_host: "127.0.0.1".into(),
        target_port: "3000".into(),
        running: false,
        stop: None,
        stats: Arc::new(Stats::default()),
        handle: None,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([900.0, 520.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("TCP Forwarder", options, Box::new(move |_cc| Ok(Box::new(app))));
}
