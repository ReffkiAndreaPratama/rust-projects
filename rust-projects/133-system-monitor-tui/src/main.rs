//! System Monitor TUI — dashboard terminal ala btop: grafik CPU/RAM + proses.
//! Contoh: system-monitor-tui [--smoke]   (q keluar, r segarkan)

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Axis, Block, Borders, Chart, Dataset, GraphType, List, ListItem, Paragraph},
    Frame,
};
use std::time::{Duration, Instant};
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, ProcessRefreshKind, RefreshKind, System};
use tools_shared::{args, format_size};

struct Monitor {
    sys: System,
    cpu_hist: Vec<f64>,
    mem_hist: Vec<f64>,
    procs: Vec<(String, u32, u64, f32)>,
    cpu_now: f32,
    mem_used: u64,
    mem_total: u64,
    last: Instant,
}

impl Monitor {
    fn new() -> Self {
        let mut m = Monitor {
            sys: System::new_with_specifics(
                RefreshKind::new()
                    .with_memory(MemoryRefreshKind::everything())
                    .with_cpu(CpuRefreshKind::everything())
                    .with_processes(ProcessRefreshKind::everything()),
            ),
            cpu_hist: Vec::new(),
            mem_hist: Vec::new(),
            procs: Vec::new(),
            cpu_now: 0.0,
            mem_used: 0,
            mem_total: 0,
            last: Instant::now(),
        };
        m.snapshot();
        m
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
        self.cpu_hist.push(self.cpu_now as f64);
        self.mem_hist.push(mem_pct);
        if self.cpu_hist.len() > 120 {
            self.cpu_hist.remove(0);
            self.mem_hist.remove(0);
        }
        let mut v: Vec<(String, u32, u64, f32)> = self
            .sys
            .processes()
            .iter()
            .map(|(pid, p)| (p.name().to_string(), pid.as_u32(), p.memory(), p.cpu_usage()))
            .collect();
        v.sort_by_key(|(_, _, mem, _)| std::cmp::Reverse(*mem));
        self.procs = v;
        self.last = Instant::now();
    }
}

fn series_data(hist: &[f64]) -> Vec<(f64, f64)> {
    hist.iter().enumerate().map(|(i, v)| (i as f64, *v)).collect()
}

fn draw(frame: &mut Frame, m: &Monitor) {
    let area = frame.area();
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Length(9), Constraint::Min(0), Constraint::Length(1)])
        .split(area);

    let mem_pct = if m.mem_total > 0 {
        m.mem_used as f64 / m.mem_total as f64 * 100.0
    } else {
        0.0
    };
    let header = Paragraph::new(Line::from(vec![
        Span::styled("SYSTEM MONITOR TUI", Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(format!(
            "   CPU {:.1}% · RAM {} / {} ({:.0}%)",
            m.cpu_now,
            format_size(m.mem_used),
            format_size(m.mem_total),
            mem_pct
        )),
    ]))
    .block(Block::default().borders(Borders::ALL).title(" ringkasan "));
    frame.render_widget(header, rows[0]);

    let chart_area = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(rows[1]);
    let cpu_data = series_data(&m.cpu_hist);
    let cpu_chart = Chart::new(vec![Dataset::default()
        .name("CPU %")
        .marker(ratatui::symbols::Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(Color::Green))
        .data(&cpu_data)])
        .block(Block::default().borders(Borders::ALL).title(" CPU "))
        .x_axis(Axis::default().bounds([0.0, 120.0]).labels(vec!["0", "60", "120"]))
        .y_axis(Axis::default().bounds([0.0, 100.0]).labels(vec!["0%", "50%", "100%"]));
    frame.render_widget(cpu_chart, chart_area[0]);
    let mem_data = series_data(&m.mem_hist);
    let mem_chart = Chart::new(vec![Dataset::default()
        .name("RAM %")
        .marker(ratatui::symbols::Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(Color::Cyan))
        .data(&mem_data)])
        .block(Block::default().borders(Borders::ALL).title(" Memori "))
        .x_axis(Axis::default().bounds([0.0, 120.0]).labels(vec!["0", "60", "120"]))
        .y_axis(Axis::default().bounds([0.0, 100.0]).labels(vec!["0%", "50%", "100%"]));
    frame.render_widget(mem_chart, chart_area[1]);

    let items: Vec<ListItem> = m
        .procs
        .iter()
        .take(40)
        .map(|(name, pid, mem, cpu)| {
            ListItem::new(format!(
                "{:<32} pid {:<7} {:>10}  cpu {:.1}%",
                name,
                pid,
                format_size(*mem),
                cpu
            ))
        })
        .collect();
    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Proses teratas (memori) "),
    );
    frame.render_widget(list, rows[2]);

    frame.render_widget(
        Paragraph::new("q keluar · r segarkan · grafik bergulir 0.5 dtk"),
        rows[3],
    );
}

fn main() -> std::io::Result<()> {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("system-monitor-tui — dashboard CPU/RAM/proses ala btop (ratatui). --smoke untuk tes snapshot.");
        return Ok(());
    }
    let mut monitor = Monitor::new();
    if a.iter().any(|x| x == "--smoke") {
        monitor.snapshot();
        println!(
            "smoke: CPU {:.1}%, RAM {}/{}, {} proses, riwayat {} titik",
            monitor.cpu_now,
            format_size(monitor.mem_used),
            format_size(monitor.mem_total),
            monitor.procs.len(),
            monitor.cpu_hist.len()
        );
        return Ok(());
    }

    let mut terminal = ratatui::init();
    let result = (|| -> std::io::Result<()> {
        loop {
            terminal.draw(|f| draw(f, &monitor))?;
            if event::poll(Duration::from_millis(500))? {
                let Event::Key(key) = event::read()? else {
                    continue;
                };
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Char('r') => monitor.snapshot(),
                    _ => {}
                }
            }
            if monitor.last.elapsed() >= Duration::from_millis(500) {
                monitor.snapshot();
            }
        }
        Ok(())
    })();
    ratatui::restore();
    result
}
