//! File Manager TUI — penjelajah file terminal modern (inspirasi yazi/lf).
//! Navigasi: ↑↓/j/k pilih, Enter/→/l masuk folder, ←/h/Backspace naik,
//! r segarkan, q keluar. Panel kanan berisi info entri terpilih.
//! Contoh: file-manager-tui [folder]

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Frame,
};
use std::fs;
use std::path::{Path, PathBuf};
use tools_shared::{args, format_size, ymd_from_days};

#[derive(Clone)]
struct Entry {
    path: PathBuf,
    name: String,
    is_dir: bool,
    size: u64,
}

fn collect(dir: &Path) -> Vec<Entry> {
    let mut v: Vec<Entry> = Vec::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let is_dir = e.file_type().map(|f| f.is_dir()).unwrap_or(false);
            v.push(Entry {
                size: if is_dir { 0 } else { e.metadata().map(|m| m.len()).unwrap_or(0) },
                name: e.file_name().to_string_lossy().into_owned(),
                path: e.path(),
                is_dir,
            });
        }
    }
    v.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
    });
    v
}

fn icon(e: &Entry) -> &'static str {
    if e.is_dir {
        return "📁";
    }
    match e
        .path
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" => "🖼️",
        "mp3" | "wav" | "flac" => "🎵",
        "mp4" | "mkv" => "🎬",
        "zip" | "rar" | "7z" => "🗜️",
        "rs" | "py" | "js" | "ts" | "c" | "cpp" | "toml" | "md" => "📝",
        _ => "📄",
    }
}

struct App {
    current: PathBuf,
    entries: Vec<Entry>,
    selected: usize,
    status: String,
}

impl App {
    fn new(current: PathBuf) -> Self {
        let entries = collect(&current);
        App {
            current,
            entries,
            selected: 0,
            status: String::new(),
        }
    }
    fn refresh(&mut self) {
        self.entries = collect(&self.current);
        if self.selected >= self.entries.len() {
            self.selected = self.entries.len().saturating_sub(1);
        }
    }
    fn enter_selected(&mut self) {
        if let Some(e) = self.entries.get(self.selected).cloned() {
            if e.is_dir {
                self.current = e.path;
                self.selected = 0;
                self.refresh();
                self.status = format!("Masuk {}", self.current.display());
            } else {
                self.status = format!("File: {} ({})", e.path.display(), format_size(e.size));
            }
        }
    }
    fn go_parent(&mut self) {
        if let Some(parent) = self.current.parent().map(|p| p.to_path_buf()) {
            self.current = parent;
            self.selected = 0;
            self.refresh();
        }
    }
    fn info_text(&self) -> String {
        match self.entries.get(self.selected) {
            None => "Folder kosong.".to_string(),
            Some(e) => {
                let mut s = format!(
                    "{}\n\nTipe     : {}\nUkuran   : {}\nPath     : {}",
                    e.name,
                    if e.is_dir { "folder" } else { "file" },
                    if e.is_dir { "—".to_string() } else { format_size(e.size) },
                    e.path.display()
                );
                if e.is_dir {
                    let count = fs::read_dir(&e.path).map(|r| r.count()).unwrap_or(0);
                    s.push_str(&format!("\nIsi      : {count} entri"));
                }
                if let Ok(meta) = fs::metadata(&e.path) {
                    if let Ok(modified) = meta.modified() {
                        if let Ok(d) = modified.duration_since(std::time::UNIX_EPOCH) {
                            let secs = d.as_secs() as i64;
                            let (y, m, dd) = ymd_from_days(secs.div_euclid(86_400));
                            s.push_str(&format!("\nDiubah   : {y:04}-{m:02}-{dd:02}"));
                        }
                    }
                }
                s
            }
        }
    }
}

fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(area);
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(chunks[0]);

    let items: Vec<ListItem> = app
        .entries
        .iter()
        .map(|e| {
            let size = if e.is_dir {
                String::new()
            } else {
                format_size(e.size)
            };
            ListItem::new(Line::from(vec![
                Span::raw(format!("{} ", icon(e))),
                Span::raw(format!("{:<36}", e.name.chars().take(36).collect::<String>())),
                Span::styled(size, Style::default().fg(Color::DarkGray)),
            ]))
        })
        .collect();
    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" {} ", app.current.display())),
        )
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");
    let mut state = ListState::default();
    state.select(Some(app.selected.min(app.entries.len().saturating_sub(1))));
    frame.render_stateful_widget(list, cols[0], &mut state);

    let info = Paragraph::new(app.info_text())
        .block(Block::default().borders(Borders::ALL).title(" Info "));
    frame.render_widget(info, cols[1]);

    let keys = "↑↓/jk pilih · Enter/→ masuk · ←/Backspace naik · r segarkan · q keluar";
    let help = if app.status.is_empty() {
        keys.to_string()
    } else {
        format!("{}   |   {keys}", app.status)
    };
    frame.render_widget(Paragraph::new(help), chunks[1]);
}

fn main() -> std::io::Result<()> {
    let a = args();
    let start = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("file-manager-tui [folder] — penjelajah file TUI (inspirasi yazi/lf). --smoke untuk tes.");
        return Ok(());
    }
    if a.iter().any(|x| x == "--smoke") {
        let entries = collect(&start);
        println!("smoke: {} entri di {}", entries.len(), start.display());
        for e in entries.iter().take(5) {
            println!("  {} {}", icon(e), e.name);
        }
        return Ok(());
    }

    let mut app = App::new(start);
    let mut terminal = ratatui::init();
    let result = (|| -> std::io::Result<()> {
        loop {
            terminal.draw(|f| draw(f, &app))?;
            let Event::Key(key) = event::read()? else {
                continue;
            };
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => break,
                KeyCode::Down | KeyCode::Char('j') => {
                    if app.selected + 1 < app.entries.len() {
                        app.selected += 1;
                    }
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    app.selected = app.selected.saturating_sub(1);
                }
                KeyCode::Right | KeyCode::Char('l') | KeyCode::Enter => app.enter_selected(),
                KeyCode::Left | KeyCode::Char('h') | KeyCode::Backspace => app.go_parent(),
                KeyCode::Char('r') => app.refresh(),
                _ => {}
            }
        }
        Ok(())
    })();
    ratatui::restore();
    result
}
