//! Process Manager GUI — daftar proses sistem, cari, dan akhiri proses.
//! Contoh: process-manager [--smoke]

use std::time::{Duration, Instant};
use sysinfo::{Pid, ProcessRefreshKind, RefreshKind, System};
use tools_shared::{args, format_size};

#[derive(Clone)]
struct ProcInfo {
    pid: u32,
    name: String,
    mem: u64,
    cpu: f32,
}

fn snapshot(sys: &mut System) -> Vec<ProcInfo> {
    sys.refresh_processes_specifics(ProcessRefreshKind::everything());
    let mut v: Vec<ProcInfo> = sys
        .processes()
        .iter()
        .map(|(pid, p)| ProcInfo {
            pid: pid.as_u32(),
            name: p.name().to_string(),
            mem: p.memory(),
            cpu: p.cpu_usage(),
        })
        .collect();
    v.sort_by_key(|p| std::cmp::Reverse(p.mem));
    v
}

struct ProcApp {
    sys: System,
    procs: Vec<ProcInfo>,
    search: String,
    selected: Option<u32>,
    confirm_kill: bool,
    last_refresh: Instant,
    status: String,
}

impl ProcApp {
    fn new() -> Self {
        let mut sys = System::new_with_specifics(
            RefreshKind::new().with_processes(ProcessRefreshKind::everything()),
        );
        let procs = snapshot(&mut sys);
        ProcApp {
            sys,
            procs,
            search: String::new(),
            selected: None,
            confirm_kill: false,
            last_refresh: Instant::now(),
            status: String::new(),
        }
    }
    fn refresh(&mut self) {
        self.procs = snapshot(&mut self.sys);
        self.last_refresh = Instant::now();
    }
}

impl eframe::App for ProcApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_refresh.elapsed() >= Duration::from_secs(2) {
            self.refresh();
            ctx.request_repaint_after(Duration::from_secs(2));
        }
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Process Manager");
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(200.0));
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
                ui.checkbox(&mut self.confirm_kill, "Izinkan akhiri proses");
                let can_kill = self.confirm_kill && self.selected.is_some();
                if ui.add_enabled(can_kill, egui::Button::new("⏹ Akhiri proses terpilih")).clicked() {
                    if let Some(pid_u) = self.selected {
                        let pid = Pid::from_u32(pid_u);
                        let ok = self
                            .sys
                            .process(pid)
                            .map(|p| p.kill())
                            .unwrap_or(false);
                        self.status = format!(
                            "Proses {pid_u} {}",
                            if ok { "diakhiri." } else { "gagal diakhiri (izin/proses sudah mati)." }
                        );
                        self.refresh();
                    }
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let needle = self.search.to_ascii_lowercase();
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("procs").striped(true).show(ui, |ui| {
                    for h in ["Proses", "PID", "Memori", "CPU %"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for p in self.procs.clone() {
                        if !needle.is_empty()
                            && !p.name.to_ascii_lowercase().contains(&needle)
                            && !p.pid.to_string().contains(&needle)
                        {
                            continue;
                        }
                        let selected = self.selected == Some(p.pid);
                        if ui.selectable_label(selected, &p.name).clicked() {
                            self.selected = Some(p.pid);
                        }
                        ui.label(p.pid.to_string());
                        ui.label(format_size(p.mem));
                        ui.label(format!("{:.1}", p.cpu));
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
        println!("process-manager — kelola proses sistem GUI (akhiri proses butuh checkbox konfirmasi). --smoke untuk tes snapshot.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut sys = System::new_with_specifics(
            RefreshKind::new().with_processes(ProcessRefreshKind::everything()),
        );
        let procs = snapshot(&mut sys);
        println!("smoke: {} proses tercatat", procs.len());
        if let Some(top) = procs.first() {
            println!("  teratas: {} (pid {}, {})", top.name, top.pid, format_size(top.mem));
        }
        return;
    }
    let app = ProcApp::new();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([940.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Process Manager",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
