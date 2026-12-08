//! SSE Client GUI — hubungkan ke endpoint Server-Sent Events,
//! tampilkan event masuk secara live (event type + data).
//! Contoh: sse-client-gui [url] [--smoke]  (smoke: server event lokal sendiri)

use std::io::{BufRead, BufReader, Read};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;
use tools_shared::{args, flag_value, has_flag};

fn collect_sse(url: &str, stop: Arc<AtomicBool>, max_events: usize, tx: Sender<String>) {
    let resp = match ureq::get(url).timeout(Duration::from_secs(20)).call() {
        Ok(r) => r,
        Err(e) => {
            let _ = tx.send(format!("[error] koneksi gagal: {e}"));
            return;
        }
    };
    let _ = tx.send(format!("[terhubung] HTTP {}", resp.status()));
    let reader = BufReader::new(resp.into_reader());
    let mut event_name = String::from("message");
    let mut data_buf = String::new();
    let mut sent = 0usize;
    for line in reader.lines() {
        if stop.load(Ordering::Relaxed) || sent >= max_events {
            break;
        }
        let Ok(line) = line else { break };
        let line = line.trim_end_matches(['\r', '\n']).to_string();
        if line.is_empty() {
            if !data_buf.is_empty() {
                let _ = tx.send(format!("[{event_name}] {data_buf}"));
                sent += 1;
                data_buf.clear();
                event_name = "message".into();
                if sent >= max_events {
                    break;
                }
            }
            continue;
        }
        if let Some(v) = line.strip_prefix("event:") {
            event_name = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("data:") {
            if !data_buf.is_empty() {
                data_buf.push('\n');
            }
            data_buf.push_str(v.trim());
        } else if let Some(v) = line.strip_prefix(':') {
            let _ = tx.send(format!("[komentar] {}", v.trim()));
        }
        // baris id:/retry: diabaikan
    }
    if !data_buf.is_empty() && sent < max_events {
        let _ = tx.send(format!("[{event_name}] {data_buf}"));
    }
    let _ = tx.send("[selesai] koneksi ditutup".to_string());
}

struct SseApp {
    url: String,
    rx: Option<Receiver<String>>,
    stop: Option<Arc<AtomicBool>>,
    log: Vec<String>,
    status: String,
}

impl SseApp {
    fn connect(&mut self) {
        self.stop();
        let (tx, rx) = channel::<String>();
        let stop = Arc::new(AtomicBool::new(false));
        let stop2 = Arc::clone(&stop);
        let url = self.url.trim().to_string();
        std::thread::spawn(move || collect_sse(&url, stop2, usize::MAX, tx));
        self.rx = Some(rx);
        self.stop = Some(stop);
        self.status = "Menghubungkan…".into();
    }
    fn stop(&mut self) {
        if let Some(stop) = &self.stop {
            stop.store(true, Ordering::Relaxed);
        }
        self.stop = None;
        self.rx = None;
    }
    fn drain(&mut self) {
        let Some(rx) = &self.rx else { return };
        loop {
            match rx.try_recv() {
                Ok(msg) => {
                    self.log.push(msg);
                    if self.log.len() > 1000 {
                        let cut = self.log.len() - 500;
                        self.log.drain(..cut);
                    }
                    self.status = "Terhubung — menunggu event…".into();
                }
                Err(_) => break,
            }
        }
    }
}

impl eframe::App for SseApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain();
        if self.rx.is_some() {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("📡 SSE Client");
                ui.add(egui::TextEdit::singleline(&mut self.url).desired_width(520.0).hint_text("https://…/events"));
                if ui.button("🔌 Hubungkan").clicked() {
                    self.connect();
                }
                if ui.button("⏹ Putuskan").clicked() {
                    self.stop();
                    self.status = "Diputus pengguna.".into();
                }
                if ui.button("🧹 Bersihkan log").clicked() {
                    self.log.clear();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                for line in &self.log {
                    ui.label(egui::RichText::new(line).monospace());
                }
                if self.log.is_empty() {
                    ui.label("Belum ada event. Hubungkan ke endpoint SSE untuk melihat event masuk di sini.");
                }
            });
        });
    }
}

fn smoke_local_sse() -> Result<Vec<String>, String> {
    use std::io::Write;
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            let resp = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\n\r\n\
                        event: pesan\r\ndata: halo-sse-satu\r\n\r\n\
                        data: halo-sse-dua\r\n\r\n\
                        event: selesai\r\ndata: tuntas\r\n\r\n";
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
            std::thread::sleep(Duration::from_millis(100));
        }
    });
    let url = format!("http://127.0.0.1:{port}/events");
    let (tx, rx) = channel::<String>();
    let stop = Arc::new(AtomicBool::new(false));
    let h = std::thread::spawn(move || collect_sse(&url, stop, 10, tx));
    let mut got: Vec<String> = Vec::new();
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    while std::time::Instant::now() < deadline {
        match rx.recv_timeout(Duration::from_millis(300)) {
            Ok(m) => got.push(m),
            Err(_) => {
                if got.iter().filter(|m| m.starts_with("[pesan]") || m.starts_with("[message]") || m.starts_with("[selesai]")).count() >= 2 {
                    break;
                }
            }
        }
    }
    let _ = h.join();
    Ok(got)
}

fn main() {
    let a = args();
    let url = flag_value(&a, "--url")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "https://stream.wikimedia.org/v2/stream/recentchange".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("sse-client-gui [url] — dengarkan event Server-Sent Events live. --smoke: server SSE lokal.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match smoke_local_sse() {
            Ok(got) => {
                println!("smoke: {} pesan diterima dari server lokal", got.len());
                for m in got.iter().take(6) {
                    println!("  {m}");
                }
            }
            Err(e) => println!("smoke: gagal: {e}"),
        }
        return;
    }
    let app = SseApp {
        url,
        rx: None,
        stop: None,
        log: Vec::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1020.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("SSE Client", options, Box::new(move |_cc| Ok(Box::new(app))));
}
