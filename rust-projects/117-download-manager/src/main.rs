//! Download Manager GUI — antrean unduhan dengan progress bar per berkas.
//! Download berjalan di thread terpisah (UI tidak beku), HTTP & HTTPS.
//! Contoh: download-manager [--smoke <url>]

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tools_shared::{args, format_size, unique_path};

#[derive(Clone)]
struct Job {
    url: String,
    path: PathBuf,
    status: String,
    done: u64,
    total: Option<u64>,
}

fn filename_from_url(url: &str) -> String {
    let tail = url.rsplit('/').next().unwrap_or("download.bin");
    let tail = tail.split('?').next().unwrap_or(tail);
    let clean: String = tail
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c })
        .collect();
    if clean.is_empty() { "download.bin".into() } else { clean }
}

fn download_to_file(
    url: &str,
    dest: &Path,
    jobs: &Arc<Mutex<Vec<Job>>>,
    idx: usize,
) -> Result<(), String> {
    let update = |status: &str, done: u64, total: Option<u64>| {
        if let Ok(mut list) = jobs.lock() {
            if let Some(j) = list.get_mut(idx) {
                j.status = status.to_string();
                j.done = done;
                j.total = total;
            }
        }
    };
    update("Menghubungi…", 0, None);
    let resp = ureq::get(url)
        .timeout(Duration::from_secs(300))
        .call()
        .map_err(|e| e.to_string())?;
    let total: Option<u64> = resp.header("content-length").and_then(|v| v.parse().ok());
    let mut file = fs::File::create(dest).map_err(|e| e.to_string())?;
    let mut reader = resp.into_reader();
    let mut buf = [0u8; 16384];
    let mut done: u64 = 0;
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        use std::io::Write;
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        done += n as u64;
        update("Mengunduh…", done, total);
    }
    update("Selesai", done, total);
    Ok(())
}

struct DlApp {
    url_input: String,
    jobs: Arc<Mutex<Vec<Job>>>,
    status: String,
}

impl DlApp {
    fn start_download(&mut self, url: String) {
        let filename = filename_from_url(&url);
        let dest = unique_path(&PathBuf::from(filename));
        let jobs = Arc::clone(&self.jobs);
        let idx = {
            let mut list = jobs.lock().unwrap();
            list.push(Job {
                url: url.clone(),
                path: dest.clone(),
                status: "Antre…".into(),
                done: 0,
                total: None,
            });
            list.len() - 1
        };
        std::thread::spawn(move || {
            if let Err(e) = download_to_file(&url, &dest, &jobs, idx) {
                if let Ok(mut list) = jobs.lock() {
                    if let Some(j) = list.get_mut(idx) {
                        j.status = format!("Gagal: {e}");
                    }
                }
            }
        });
    }
}

impl eframe::App for DlApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(250));
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.url_input).desired_width(520.0).hint_text("https://.../file.zip"));
                if ui.button("＋ Tambah & Unduh").clicked() {
                    let url = self.url_input.trim().to_string();
                    if !url.is_empty() {
                        self.start_download(url);
                        self.url_input.clear();
                    }
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Antrean unduhan");
            let jobs = self.jobs.lock().unwrap().clone();
            if jobs.is_empty() {
                ui.label("Belum ada unduhan. Tempel URL di atas lalu klik Tambah & Unduh.");
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                for job in &jobs {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.label(egui::RichText::new(&job.url).monospace());
                        ui.label(format!("→ {} · {}", job.path.display(), job.status));
                        match job.total {
                            Some(total) if total > 0 => {
                                let frac = (job.done as f32 / total as f32).clamp(0.0, 1.0);
                                ui.add(egui::ProgressBar::new(frac).desired_width(420.0).show_percentage());
                                ui.label(format!("{} / {}", format_size(job.done), format_size(total)));
                            }
                            _ => {
                                if job.status == "Selesai" {
                                    ui.label(format_size(job.done));
                                } else {
                                    ui.horizontal(|ui| {
                                        ui.spinner();
                                        ui.label(format_size(job.done));
                                    });
                                }
                            }
                        }
                    });
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("download-manager — antrean unduhan GUI dengan progress (HTTP/HTTPS).");
        println!("  download-manager            buka GUI");
        println!("  download-manager --smoke <url>  uji unduh satu URL ke file temp");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let url = a
            .iter()
            .find(|w| !w.starts_with('-'))
            .cloned()
            .unwrap_or_else(|| "https://example.com/".into());
        let dest = std::env::temp_dir().join("rust-dl-smoke.html");
        let jobs: Arc<Mutex<Vec<Job>>> = Arc::new(Mutex::new(vec![Job {
            url: url.clone(),
            path: dest.clone(),
            status: String::new(),
            done: 0,
            total: None,
        }]));
        match download_to_file(&url, &dest, &jobs, 0) {
            Ok(()) => {
                let size = fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
                println!("smoke: terunduh {size} byte dari {url}");
                let _ = fs::remove_file(&dest);
            }
            Err(e) => println!("smoke: unduhan gagal: {e}"),
        }
        return;
    }
    let app = DlApp {
        url_input: String::new(),
        jobs: Arc::new(Mutex::new(Vec::new())),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([860.0, 600.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Download Manager",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
