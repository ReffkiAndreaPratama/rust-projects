//! CPU/Info GUI — inventaris perangkat dari sysinfo: sistem operasi,
//! CPU (merek, core, frekuensi, penggunaan), memori, dan daftar disk.
//! Contoh: cpu-info-gui [--smoke]

use std::time::{Duration, Instant};
use sysinfo::{Disks, System};
use tools_shared::{args, format_size, has_flag};

#[derive(Clone)]
struct CpuRow {
    name: String,
    freq_mhz: u64,
    usage: f32,
}

#[derive(Clone)]
struct DiskRow {
    name: String,
    mount: String,
    total: u64,
    free: u64,
    kind: String,
}

#[derive(Clone)]
struct Snapshot {
    os_name: String,
    kernel: String,
    os_version: String,
    host: String,
    arch: String,
    brand: String,
    physical_cores: usize,
    logical_cores: usize,
    cpus: Vec<CpuRow>,
    total_mem: u64,
    used_mem: u64,
    total_swap: u64,
    used_swap: u64,
    uptime_sec: u64,
    disks: Vec<DiskRow>,
}

fn snapshot(sys: &mut System) -> Snapshot {
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    let disks = Disks::new_with_refreshed_list()
        .iter()
        .map(|d| DiskRow {
            name: d.name().to_string_lossy().into_owned(),
            mount: d.mount_point().display().to_string(),
            total: d.total_space(),
            free: d.available_space(),
            kind: format!("{:?}", d.kind()),
        })
        .collect();
    Snapshot {
        os_name: System::name().unwrap_or_else(|| "tidak diketahui".into()),
        kernel: System::kernel_version().unwrap_or_else(|| "-".into()),
        os_version: System::os_version().unwrap_or_else(|| "-".into()),
        host: System::host_name().unwrap_or_else(|| "-".into()),
        arch: System::cpu_arch().unwrap_or_else(|| "-".into()),
        brand: sys
            .cpus()
            .first()
            .map(|c| c.brand().to_string())
            .unwrap_or_else(|| "-".into()),
        physical_cores: sys.physical_core_count().unwrap_or(0),
        logical_cores: sys.cpus().len(),
        cpus: sys
            .cpus()
            .iter()
            .map(|c| CpuRow {
                name: c.brand().to_string(),
                freq_mhz: c.frequency(),
                usage: c.cpu_usage(),
            })
            .collect(),
        total_mem: sys.total_memory(),
        used_mem: sys.used_memory(),
        total_swap: sys.total_swap(),
        used_swap: sys.used_swap(),
        uptime_sec: System::uptime(),
        disks,
    }
}

fn uptime_label(sec: u64) -> String {
    format!("{} hari {} jam {} menit", sec / 86400, (sec % 86400) / 3600, (sec % 3600) / 60)
}

struct CpuInfoApp {
    sys: System,
    snap: Option<Snapshot>,
    last_refresh: Instant,
    status: String,
}

impl CpuInfoApp {
    fn new() -> Self {
        let mut app = CpuInfoApp {
            sys: System::new_all(),
            snap: None,
            last_refresh: Instant::now(),
            status: String::new(),
        };
        app.refresh();
        app
    }
    fn refresh(&mut self) {
        self.snap = Some(snapshot(&mut self.sys));
        self.last_refresh = Instant::now();
        self.status = "Data inventaris diperbarui.".into();
    }
}

impl eframe::App for CpuInfoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_refresh.elapsed() >= Duration::from_secs(3) {
            self.refresh();
        }
        ctx.request_repaint_after(Duration::from_secs(2));
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🖥️ System Info");
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            match &self.snap {
                None => {
                    ui.label("Memuat…");
                }
                Some(s) => {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        egui::Grid::new("sys").striped(true).show(ui, |ui| {
                            let row = |ui: &mut egui::Ui, k: &str, v: &str| {
                                ui.label(egui::RichText::new(k).strong());
                                ui.label(v);
                                ui.end_row();
                            };
                            row(ui, "Sistem operasi", &format!("{} {}", s.os_name, s.os_version));
                            row(ui, "Kernel", &s.kernel);
                            row(ui, "Hostname", &s.host);
                            row(ui, "Arsitektur CPU", &s.arch);
                            row(ui, "Merek CPU", &s.brand);
                            row(ui, "Core fisik / logis", &format!("{} / {}", s.physical_cores, s.logical_cores));
                            row(
                                ui,
                                "Memori terpakai",
                                &format!(
                                    "{} dari {} ({:.0}%)",
                                    format_size(s.used_mem),
                                    format_size(s.total_mem),
                                    if s.total_mem > 0 { s.used_mem as f64 / s.total_mem as f64 * 100.0 } else { 0.0 }
                                ),
                            );
                            row(
                                ui,
                                "Swap terpakai",
                                &format!("{} dari {}", format_size(s.used_swap), format_size(s.total_swap)),
                            );
                            row(ui, "Uptime", &uptime_label(s.uptime_sec));
                        });
                        ui.add(egui::ProgressBar::new(if s.total_mem > 0 {
                            s.used_mem as f32 / s.total_mem as f32
                        } else {
                            0.0
                        }));
                        ui.separator();
                        ui.heading("Per-core (penggunaan terakhir)");
                        egui::Grid::new("cpus").striped(true).show(ui, |ui| {
                            for h in ["Core", "Merek", "Frekuensi", "Penggunaan"] {
                                ui.label(egui::RichText::new(h).strong());
                            }
                            ui.end_row();
                            for (i, c) in s.cpus.iter().enumerate() {
                                ui.label(format!("#{i}"));
                                ui.label(c.name.clone());
                                ui.label(format!("{} MHz", c.freq_mhz));
                                ui.label(format!("{:.1}%", c.usage));
                                ui.end_row();
                            }
                        });
                        ui.separator();
                        ui.heading("Disk terpasang");
                        egui::Grid::new("disks").striped(true).show(ui, |ui| {
                            for h in ["Disk", "Mount", "Jenis", "Ruang kosong / total"] {
                                ui.label(egui::RichText::new(h).strong());
                            }
                            ui.end_row();
                            for d in s.disks.clone() {
                                ui.label(d.name);
                                ui.label(egui::RichText::new(d.mount).monospace());
                                ui.label(d.kind);
                                ui.label(format!("{} / {}", format_size(d.free), format_size(d.total)));
                                ui.end_row();
                            }
                        });
                    });
                }
            }
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("cpu-info-gui — inventaris OS/CPU/RAM/disk via sysinfo. --smoke untuk tes snapshot.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let mut sys = System::new_all();
        let s = snapshot(&mut sys);
        println!("smoke: {} {} kernel {} @ {}", s.os_name, s.os_version, s.kernel, s.host);
        println!(
            "  CPU {} (fisik {} / logis {}), memori {}/{}",
            s.brand,
            s.physical_cores,
            s.logical_cores,
            format_size(s.used_mem),
            format_size(s.total_mem)
        );
        println!("  disk terpasang: {}", s.disks.len());
        if let Some(d) = s.disks.first() {
            println!("  pertama: {} {} bebas {} dari {}", d.name, d.mount, format_size(d.free), format_size(d.total));
        }
        return;
    }
    let app = CpuInfoApp::new();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1020.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("System Info", options, Box::new(move |_cc| Ok(Box::new(app))));
}
