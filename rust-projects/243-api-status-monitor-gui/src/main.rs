//! API Status Monitor GUI — pantau kesehatan banyak endpoint HTTP secara
//! berkala di thread latar: status kode, latensi ms, dan hitung uptime.
//! Daftar endpoint disimpan di `api-monitors.txt` (nama \t url).
//! Contoh: api-status-monitor-gui [--smoke]

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tools_shared::{args, flag_value, has_flag, http_status};

#[derive(Clone)]
struct Endpoint {
    name: String,
    url: String,
}

#[derive(Clone)]
struct CheckState {
    code: Option<u16>,
    ms: u64,
    error: String,
    checks: u64,
    successes: u64,
    updated_secs: u64,
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn check_url(url: &str) -> Result<(u16, u64), String> {
    http_status(url)
}

fn load_endpoints(path: &Path) -> Vec<Endpoint> {
    let mut out: Vec<Endpoint> = Vec::new();
    if let Ok(text) = fs::read_to_string(path) {
        for line in text.lines() {
            if let Some((name, url)) = line.split_once('\t') {
                out.push(Endpoint {
                    name: name.trim().to_string(),
                    url: url.trim().to_string(),
                });
            }
        }
    }
    if out.is_empty() {
        out = vec![
            Endpoint { name: "Example".into(), url: "https://example.com".into() },
            Endpoint { name: "Google".into(), url: "https://www.google.com".into() },
            Endpoint { name: "GitHub".into(), url: "https://github.com".into() },
            Endpoint { name: "Rust".into(), url: "https://www.rust-lang.org".into() },
        ];
    }
    out
}

fn save_endpoints(path: &Path, endpoints: &[Endpoint]) -> Result<(), String> {
    let mut text = String::new();
    for e in endpoints {
        text.push_str(&format!("{}\t{}\n", e.name, e.url));
    }
    fs::write(path, text).map_err(|e| format!("gagal menyimpan {}: {e}", path.display()))
}

struct MonitorApp {
    file: String,
    endpoints: Arc<Mutex<Vec<Endpoint>>>,
    results: Arc<Mutex<HashMap<String, CheckState>>>,
    stop: Option<Arc<AtomicBool>>,
    interval_secs: f64,
    form_name: String,
    form_url: String,
    status: String,
}

impl MonitorApp {
    fn toggle(&mut self) {
        if self.stop.is_some() {
            if let Some(s) = &self.stop {
                s.store(true, Ordering::Relaxed);
            }
            self.stop = None;
            self.status = "Monitor dihentikan.".into();
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let endpoints = Arc::clone(&self.endpoints);
        let results = Arc::clone(&self.results);
        let stop2 = Arc::clone(&stop);
        let interval = self.interval_secs.max(2.0);
        std::thread::spawn(move || {
            while !stop2.load(Ordering::Relaxed) {
                let list = endpoints.lock().map(|g| g.clone()).unwrap_or_default();
                for ep in &list {
                    if stop2.load(Ordering::Relaxed) {
                        break;
                    }
                    let outcome = check_url(&ep.url);
                    let mut map = results.lock().unwrap();
                    let st = map.entry(ep.name.clone()).or_insert(CheckState {
                        code: None,
                        ms: 0,
                        error: String::new(),
                        checks: 0,
                        successes: 0,
                        updated_secs: 0,
                    });
                    st.checks += 1;
                    st.updated_secs = now_secs();
                    match outcome {
                        Ok((code, ms)) => {
                            st.code = Some(code);
                            st.ms = ms;
                            st.error.clear();
                            if code < 400 {
                                st.successes += 1;
                            }
                        }
                        Err(e) => {
                            st.code = None;
                            st.error = e;
                        }
                    }
                }
                let mut waited = 0.0f32;
                while waited < interval as f32 && !stop2.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(200));
                    waited += 0.2;
                }
            }
        });
        self.stop = Some(stop);
        self.status = format!("Memantau tiap {interval:.0} detik…");
    }
    fn persist(&mut self) {
        let list = self.endpoints.lock().map(|g| g.clone()).unwrap_or_default();
        if let Err(e) = save_endpoints(Path::new(&self.file), &list) {
            self.status = e;
        }
    }
}

impl eframe::App for MonitorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.stop.is_some() {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
        let endpoints = self.endpoints.lock().map(|g| g.clone()).unwrap_or_default();
        let results = self.results.lock().map(|g| g.clone()).unwrap_or_default();
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("📡 API Status Monitor");
                if ui.button(if self.stop.is_some() { "⏹ Berhenti" } else { "▶ Mulai pantau" }).clicked() {
                    self.toggle();
                }
                ui.add(egui::Slider::new(&mut self.interval_secs, 5.0..=300.0).text("Interval (dtk)"));
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.form_name).desired_width(160.0).hint_text("Nama"));
                ui.add(egui::TextEdit::singleline(&mut self.form_url).desired_width(360.0).hint_text("https://api…"));
                if ui.button("➕ Tambah endpoint").clicked() {
                    if self.form_name.trim().is_empty() || self.form_url.trim().is_empty() {
                        self.status = "Nama dan URL wajib diisi.".into();
                    } else {
                        if let Ok(mut g) = self.endpoints.lock() {
                            g.push(Endpoint {
                                name: self.form_name.trim().to_string(),
                                url: self.form_url.trim().to_string(),
                            });
                        }
                        self.persist();
                        self.status = "Endpoint ditambahkan.".into();
                    }
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("monitors").striped(true).show(ui, |ui| {
                    for h in ["Endpoint", "Status", "Latensi", "Uptime", "Terakhir", ""] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for (idx, ep) in endpoints.iter().enumerate() {
                        let st = results.get(&ep.name);
                        let (status_text, col) = match st {
                            Some(s) if s.code.map(|c| c < 400).unwrap_or(false) => {
                                (format!("UP {}", s.code.unwrap()), egui::Color32::GREEN)
                            }
                            Some(s) if s.code.is_some() => {
                                (format!("HTTP {}", s.code.unwrap()), egui::Color32::from_rgb(240, 180, 80))
                            }
                            Some(s) if s.checks > 0 => ("DOWN".to_string(), egui::Color32::RED),
                            _ => ("—".to_string(), egui::Color32::GRAY),
                        };
                        ui.label(egui::RichText::new(format!("{} ({})", ep.name, ep.url)).strong());
                        ui.label(egui::RichText::new(status_text).color(col).strong());
                        ui.label(st.map(|s| format!("{} ms", s.ms)).unwrap_or_else(|| "-".into()));
                        ui.label(st.map(|s| {
                            if s.checks > 0 {
                                format!("{:.0}% ({}/{})", s.successes as f64 / s.checks as f64 * 100.0, s.successes, s.checks)
                            } else {
                                "-".into()
                            }
                        }).unwrap_or_else(|| "-".into()));
                        ui.label(st.map(|s| s.updated_secs.to_string()).unwrap_or_else(|| "-".into()));
                        if ui.small_button("🗑").clicked() {
                            if let Ok(mut g) = self.endpoints.lock() {
                                if idx < g.len() {
                                    g.remove(idx);
                                }
                            }
                            if let Ok(mut map) = self.results.lock() {
                                map.remove(&ep.name);
                            }
                            self.persist();
                        }
                        ui.end_row();
                        if let Some(s) = st {
                            if !s.error.is_empty() {
                                ui.label("");
                                ui.label(egui::RichText::new(&s.error).color(egui::Color32::RED));
                                ui.end_row();
                            }
                        }
                    }
                });
                if endpoints.is_empty() {
                    ui.label("Belum ada endpoint. Tambah lewat formulir di atas.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "api-monitors.txt".into());
    let test_url = flag_value(&a, "--url");
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("api-status-monitor-gui [--file DATA] — pantau uptime endpoint HTTP. --smoke [--url URL] tes satu endpoint.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let url = test_url.unwrap_or_else(|| "https://example.com".into());
        match check_url(&url) {
            Ok((code, ms)) => println!("smoke: {url} -> HTTP {code} dalam {ms} ms"),
            Err(e) => println!("smoke: {url} gagal: {e}"),
        }
        return;
    }
    let endpoints = load_endpoints(Path::new(&file));
    let app = MonitorApp {
        file,
        endpoints: Arc::new(Mutex::new(endpoints)),
        results: Arc::new(Mutex::new(HashMap::new())),
        stop: None,
        interval_secs: 30.0,
        form_name: String::new(),
        form_url: String::new(),
        status: "Klik Mulai pantau untuk memeriksa endpoint secara berkala.".into(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1080.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("API Status Monitor", options, Box::new(move |_cc| Ok(Box::new(app))));
}
