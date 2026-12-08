//! System Dashboard GUI — grafik CPU & RAM real-time + proses terberat.
//! Terinspirasi btop/bottom. Data via crate `sysinfo`.
//! Contoh: system-dashboard [--smoke]

use std::time::{Duration, Instant};
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, ProcessRefreshKind, RefreshKind, System};
use tools_shared::{args, format_size};

struct DashApp {
    sys: System,
    cpu_hist: Vec<[f64; 2]>,
    mem_hist: Vec<[f64; 2]>,
    t: f64,
    last: Instant,
    procs: Vec<(String, u32, u64, f32)>,
    cpu_now: f32,
    mem_used: u64,
    mem_total: u64,
    show_top: usize,
}

impl DashApp {
    fn new() -> Self {
        let mut app = DashApp {
            sys: System::new_with_specifics(
                RefreshKind::new()
                    .with_memory(MemoryRefreshKind::everything())
                    .with_cpu(CpuRefreshKind::everything())
                    .with_processes(ProcessRefreshKind::everything()),
            ),
            cpu_hist: Vec::new(),
            mem_hist: Vec::new(),
            t: 0.0,
            last: Instant::now(),
            procs: Vec::new(),
            cpu_now: 0.0,
            mem_used: 0,
            mem_total: 0,
            show_top: 15,
        };
        app.snapshot();
        app
    }
    fn snapshot(&mut self) {
        self.sys.refresh_memory();
        self.sys.refresh_cpu();
        self.sys.refresh_processes();
        self.cpu_now = self.sys.global_cpu_info().cpu_usage();
        self.mem_used = self.sys.used_memory();
        self.mem_total = self.sys.total_memory();
        let mem_pct = if self.mem_total > 0 {
            self.mem_used as f64 / self.mem_total as f64 * 100.0
        } else {
            0.0
        };
        self.cpu_hist.push([self.t, self.cpu_now as f64]);
        self.mem_hist.push([self.t, mem_pct]);
        if self.cpu_hist.len() > 120 {
            self.cpu_hist.remove(0);
            self.mem_hist.remove(0);
        }
        self.t += 0.5;
        let mut v: Vec<(String, u32, u64, f32)> = self
            .sys
            .processes()
            .iter()
            .map(|(pid, p)| (p.name().to_string(), pid.as_u32(), p.memory(), p.cpu_usage()))
            .collect();
        v.sort_by_key(|(_, _, mem, _)| std::cmp::Reverse(*mem));
        self.procs = v;
    }
}

impl eframe::App for DashApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last.elapsed() >= Duration::from_millis(500) {
            self.snapshot();
            self.last = Instant::now();
        }
        ctx.request_repaint_after(Duration::from_millis(500));

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("System Dashboard");
            ui.horizontal(|ui| {
                ui.label(format!("CPU: {:.1}%", self.cpu_now));
                ui.add(
                    egui::ProgressBar::new(self.cpu_now / 100.0)
                        .desired_width(220.0)
                        .show_percentage(),
                );
                let mem_pct = if self.mem_total > 0 {
                    self.mem_used as f64 / self.mem_total as f64
                } else {
                    0.0
                };
                ui.label(format!(
                    "RAM: {} / {}",
                    format_size(self.mem_used),
                    format_size(self.mem_total)
                ));
                ui.add(egui::ProgressBar::new(mem_pct as f32).desired_width(220.0).show_percentage());
            });

            egui_plot::Plot::new("cpu")
                .height(130.0)
                .allow_scroll(false)
                .allow_drag(false)
                .show(ui, |plot_ui| {
                    plot_ui.line(egui_plot::Line::new(egui_plot::PlotPoints::from(
                        self.cpu_hist.clone(),
                    )));
                });
            egui_plot::Plot::new("mem")
                .height(130.0)
                .allow_scroll(false)
                .allow_drag(false)
                .show(ui, |plot_ui| {
                    plot_ui.line(egui_plot::Line::new(egui_plot::PlotPoints::from(
                        self.mem_hist.clone(),
                    )));
                });

            ui.heading("Proses teratas (memori)");
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("procs").striped(true).show(ui, |ui| {
                    ui.label(egui::RichText::new("Proses").strong());
                    ui.label(egui::RichText::new("PID").strong());
                    ui.label(egui::RichText::new("Memori").strong());
                    ui.label(egui::RichText::new("CPU %").strong());
                    ui.end_row();
                    for (name, pid, mem, cpu) in self.procs.iter().take(self.show_top) {
                        ui.label(name);
                        ui.label(pid.to_string());
                        ui.label(format_size(*mem));
                        ui.label(format!("{cpu:.1}"));
                        ui.end_row();
                    }
                });
            });
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("system-dashboard — GUI monitoring CPU/RAM/proses (inspirasi btop). --smoke untuk tes tanpa jendela.");
        return;
    }
    let mut app = DashApp::new();
    app.snapshot();
    if a.iter().any(|x| x == "--smoke") {
        println!(
            "smoke: CPU {:.1}%, RAM {}/{}, {} proses tercatat",
            app.cpu_now,
            format_size(app.mem_used),
            format_size(app.mem_total),
            app.procs.len()
        );
        return;
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([900.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "System Dashboard",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
