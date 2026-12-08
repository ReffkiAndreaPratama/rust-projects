//! HTTP Load Tester GUI — tembak URL dengan banyak request paralel,
//! lapor throughput, latency rata-rata/min/maks, dan error.
//! Hanya untuk endpoint milikmu sendiri / yang kamu punya izin uji beban.
//! Contoh: http-load-tester [--smoke]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tools_shared::{args, has_flag};

#[derive(Clone)]
struct Stats {
    total: usize,
    ok: usize,
    failed: usize,
    avg_ms: f64,
    min_ms: u128,
    max_ms: u128,
    rps: f64,
}

fn load_test(url: &str, total: usize, threads: usize) -> Stats {
    let start = Instant::now();
    let counter = Arc::new(AtomicUsize::new(0));
    let ok = Arc::new(AtomicUsize::new(0));
    let fail = Arc::new(AtomicUsize::new(0));
    let sum_ms = Arc::new(std::sync::Mutex::new(0u128));
    let min_ms = Arc::new(std::sync::Mutex::new(u128::MAX));
    let max_ms = Arc::new(std::sync::Mutex::new(0u128));
    let threads = threads.max(1);
    let chunk = total.div_ceil(threads).max(1);

    std::thread::scope(|scope| {
        for _ in 0..threads {
            let counter = Arc::clone(&counter);
            let ok = Arc::clone(&ok);
            let fail = Arc::clone(&fail);
            let sum_ms = Arc::clone(&sum_ms);
            let min_ms = Arc::clone(&min_ms);
            let max_ms = Arc::clone(&max_ms);
            let url = url.to_string();
            scope.spawn(move || loop {
                let idx = counter.fetch_add(1, Ordering::Relaxed);
                if idx >= total {
                    break;
                }
                let t = Instant::now();
                let result = ureq::get(&url).timeout(Duration::from_secs(15)).call();
                let ms = t.elapsed().as_millis();
                {
                    let mut s = sum_ms.lock().unwrap();
                    *s += ms;
                }
                {
                    let mut mn = min_ms.lock().unwrap();
                    if ms < *mn {
                        *mn = ms;
                    }
                }
                {
                    let mut mx = max_ms.lock().unwrap();
                    if ms > *mx {
                        *mx = ms;
                    }
                }
                match result {
                    Ok(resp) if resp.status() < 400 => {
                        ok.fetch_add(1, Ordering::Relaxed);
                    }
                    _ => {
                        fail.fetch_add(1, Ordering::Relaxed);
                    }
                }
                let _ = chunk;
            });
        }
    });

    let elapsed = start.elapsed().as_secs_f64().max(0.001);
    let ok_n = ok.load(Ordering::Relaxed);
    let fail_n = fail.load(Ordering::Relaxed);
    let done = ok_n + fail_n;
    let sum = *sum_ms.lock().unwrap();
    let mn = *min_ms.lock().unwrap();
    let mx = *max_ms.lock().unwrap();
    Stats {
        total: done,
        ok: ok_n,
        failed: fail_n,
        avg_ms: if done > 0 { sum as f64 / done as f64 } else { 0.0 },
        min_ms: if mn == u128::MAX { 0 } else { mn },
        max_ms: mx,
        rps: done as f64 / elapsed,
    }
}

struct LoadApp {
    url: String,
    total: String,
    threads: String,
    running: bool,
    stats: Option<Stats>,
    shared: Arc<Mutex<Option<Stats>>>,
    status: String,
}

impl LoadApp {
    fn start(&mut self) {
        let url = self.url.trim().to_string();
        let total: usize = self.total.trim().parse().unwrap_or(50).clamp(1, 100_000);
        let threads: usize = self.threads.trim().parse().unwrap_or(5).clamp(1, 200);
        if url.is_empty() {
            self.status = "URL wajib diisi.".into();
            return;
        }
        self.running = true;
        self.stats = None;
        self.status = format!("Menguji {url} — {total} request, {threads} thread…");
        let shared = Arc::clone(&self.shared);
        std::thread::spawn(move || {
            let stats = load_test(&url, total, threads);
            if let Ok(mut slot) = shared.lock() {
                *slot = Some(stats);
            }
        });
    }
}

impl eframe::App for LoadApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.running {
            if let Ok(mut slot) = self.shared.lock() {
                if slot.is_some() {
                    self.stats = slot.take();
                    self.running = false;
                    self.status = "Tes selesai.".into();
                }
            }
            ctx.request_repaint_after(Duration::from_millis(200));
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("HTTP Load Tester");
            ui.label(
                egui::RichText::new("Hanya uji endpoint milikmu sendiri / yang kamu punya izin uji beban.")
                    .color(egui::Color32::from_rgb(240, 180, 80)),
            );
            ui.horizontal(|ui| {
                ui.label("URL:");
                ui.add(egui::TextEdit::singleline(&mut self.url).desired_width(480.0));
            });
            ui.horizontal(|ui| {
                ui.label("Total request:");
                ui.add(egui::TextEdit::singleline(&mut self.total).desired_width(80.0));
                ui.label("Thread:");
                ui.add(egui::TextEdit::singleline(&mut self.threads).desired_width(60.0));
                if ui.button("🚀 Mulai uji").clicked() && !self.running {
                    self.start();
                }
            });
            if self.running {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Menguji…");
                });
            }
            ui.label(&self.status);
            ui.separator();
            if let Some(s) = &self.stats {
                ui.label(format!("Selesai: {} sukses · {} gagal", s.ok, s.failed));
                ui.label(format!("Throughput: {:.1} req/detik", s.rps));
                ui.label(format!(
                    "Latency ms: rata-rata {:.1} · min {} · maks {}",
                    s.avg_ms, s.min_ms, s.max_ms
                ));
            } else {
                ui.label("Belum ada hasil tes.");
            }
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("http-load-tester — uji beban HTTP paralel (ureq). --smoke [url]: tes kecil 10 request.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let url = a
            .iter()
            .find(|w| !w.starts_with('-'))
            .cloned()
            .unwrap_or_else(|| "https://example.com".into());
        let stats = load_test(&url, 10, 2);
        println!(
            "smoke: {} sukses, {} gagal, {:.0} ms rata-rata, {:.1} req/dtk",
            stats.ok, stats.failed, stats.avg_ms, stats.rps
        );
        return;
    }
    let app = LoadApp {
        url: "https://example.com".into(),
        total: "50".into(),
        threads: "5".into(),
        running: false,
        stats: None,
        shared: Arc::new(std::sync::Mutex::new(None)),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([860.0, 520.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "HTTP Load Tester",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
