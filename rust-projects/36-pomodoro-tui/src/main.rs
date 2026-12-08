//! Pomodoro TUI — timer fokus dengan tampilan panel terminal penuh.
//!
//! Ini versi terminal (TUI) dari ide "Pomodoro GUI": gambar panel memakai
//! ANSI escape codes (`ESC[2J` clear, `ESC[H` home) yang tersedia di
//! terminal modern. Versi GUI desktop sesungguhnya bisa memakai egui —
//! lihat README project ini untuk roadmap-nya.
//!
//! Contoh: pomodoro-tui --minutes 25 --break 5
//!         pomodoro-tui --seconds 12   (demo cepat)

use std::io::{self, Write};
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;
use tools_shared::{append_line, args, bar, flag_value, has_flag, read_lines, today_string};

const LOG: &str = "pomodoro-log.txt";

fn draw(label: &str, remaining: u64, total: u64, cycle: usize, cycles: usize) {
    let done = if total == 0 { 1.0 } else { (total - remaining) as f64 / total as f64 };
    let m = remaining / 60;
    let s = remaining % 60;
    print!(
        "\x1b[2J\x1b[H\
         \r\n  ╔══════════════════════════════════════╗\r\n\
         \r\n  ║   POMODORO TUI                       ║\r\n\
         \r\n  ║   Siklus {cycle}/{cycles}\r\n\
         \r\n  ║   {label:<32} ║\r\n\
         \r\n  ║   Waktu: {m:02}:{s:02}\r\n\
         \r\n  ║   [{:<36}] {:>3.0}%\r\n\
         \r\n  ║   Fokus hari ini: {} sesi\r\n\
         \r\n  ╚══════════════════════════════════════╝\r\n",
        bar(done, 1.0, 36),
        done * 100.0,
        sesi_hari_ini()
    );
    let _ = io::stdout().flush();
}

fn run_phase(label: &str, secs: u64, cycle: usize, cycles: usize) {
    for remaining in (0..=secs).rev() {
        draw(label, remaining, secs.max(1), cycle, cycles);
        if remaining > 0 {
            sleep(Duration::from_secs(1));
        }
    }
}

fn sesi_hari_ini() -> usize {
    let today = today_string();
    read_lines(Path::new(LOG))
        .iter()
        .filter(|l| l.starts_with(&today))
        .count()
}

// ---------------------------------------------------------------- GUI (egui)

struct GuiApp {
    focus_mins: f64,
    break_mins: f64,
    remaining: f64,
    running: bool,
    on_break: bool,
    last: std::time::Instant,
    sessions_today: usize,
}

impl GuiApp {
    fn new() -> Self {
        GuiApp {
            focus_mins: 25.0,
            break_mins: 5.0,
            remaining: 25.0 * 60.0,
            running: false,
            on_break: false,
            last: std::time::Instant::now(),
            sessions_today: sesi_hari_ini(),
        }
    }
    fn total_for_phase(&self) -> f64 {
        if self.on_break {
            self.break_mins * 60.0
        } else {
            self.focus_mins * 60.0
        }
    }
}

impl eframe::App for GuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.running {
            let now = std::time::Instant::now();
            let dt = now.duration_since(self.last).as_secs_f64();
            self.last = now;
            self.remaining = (self.remaining - dt).max(0.0);
            if self.remaining <= 0.0 {
                if self.on_break {
                    self.on_break = false;
                    self.remaining = self.focus_mins * 60.0;
                } else {
                    self.sessions_today += 1;
                    let _ = append_line(
                        std::path::Path::new(LOG),
                        &format!("{}|{}|gui", today_string(), (self.focus_mins * 60.0) as u64),
                    );
                    self.on_break = true;
                    self.remaining = self.break_mins * 60.0;
                }
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Pomodoro");
            let phase = if self.on_break { "ISTIRAHAT" } else { "FOKUS" };
            ui.label(egui::RichText::new(phase).size(20.0));
            let total = self.total_for_phase().max(1.0);
            let frac = (1.0 - self.remaining / total).clamp(0.0, 1.0) as f32;
            ui.add(egui::ProgressBar::new(frac).show_percentage());
            let secs = self.remaining.ceil() as u64;
            ui.heading(format!("{:02}:{:02}", secs / 60, secs % 60));
            ui.label(format!("Sesi fokus selesai hari ini: {}", self.sessions_today));
            ui.separator();
            if !self.running {
                if ui
                    .add(egui::Slider::new(&mut self.focus_mins, 1.0..=120.0).text("Fokus (menit)"))
                    .changed()
                    && !self.on_break
                {
                    self.remaining = self.focus_mins * 60.0;
                }
                if ui
                    .add(egui::Slider::new(&mut self.break_mins, 1.0..=60.0).text("Istirahat (menit)"))
                    .changed()
                    && self.on_break
                {
                    self.remaining = self.break_mins * 60.0;
                }
            }
            ui.horizontal(|ui| {
                if ui.button(if self.running { "Jeda" } else { "Mulai" }).clicked() {
                    self.running = !self.running;
                    self.last = std::time::Instant::now();
                }
                if ui.button("Reset").clicked() {
                    self.running = false;
                    self.on_break = false;
                    self.remaining = self.focus_mins * 60.0;
                }
            });
            ui.label("Mode terminal tetap tersedia tanpa --gui.");
        });
    }
}

fn run_gui() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([420.0, 320.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Pomodoro GUI",
        options,
        Box::new(|_cc| Ok(Box::new(GuiApp::new()))),
    );
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("pomodoro-tui — Pomodoro bergaya panel terminal");
        println!("  --minutes N        fokus (default 25)");
        println!("  --break N          istirahat (default 5)");
        println!("  --cycles N         jumlah siklus (default 1)");
        println!("  --seconds N        override fokus dalam detik (demo/tes)");
        println!("  --break-seconds N  override istirahat dalam detik");
        return;
    }
    if has_flag(&a, "--gui") {
        run_gui();
        return;
    }
    let parse = |name: &str, default: u64| -> u64 {
        flag_value(&a, name)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };
    let focus = flag_value(&a, "--seconds")
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| parse("--minutes", 25) * 60);
    let brk = flag_value(&a, "--break-seconds")
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| parse("--break", 5) * 60);
    let cycles = parse("--cycles", 1).max(1) as usize;

    for cycle in 1..=cycles {
        run_phase("FOKUS", focus, cycle, cycles);
        let line = format!("{}|{}|fokus", today_string(), focus);
        let _ = append_line(Path::new(LOG), &line);
        if brk > 0 {
            run_phase("ISTIRAHAT", brk, cycle, cycles);
        }
    }
    println!("\n\x1b[2J\x1b[H🎉 Semua siklus selesai! Sesi fokus hari ini: {}", sesi_hari_ini());
}
