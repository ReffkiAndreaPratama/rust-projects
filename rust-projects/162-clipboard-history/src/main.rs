//! Clipboard History GUI (Windows) — riwayat clipboard teks yang dipantau,
//! klik entri untuk menyalinnya lagi. Data riwayat disimpan JSON lokal.
//! Contoh: clipboard-history [--smoke]

use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value, read_lines, today_string, write_lines};

#[cfg(windows)]
fn get_clipboard() -> Option<String> {
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", "Get-Clipboard -Raw"])
        .output()
        .ok()?;
    if out.status.success() {
        let s = String::from_utf8_lossy(&out.stdout).into_owned();
        let t = s.trim_end_matches(['\r', '\n']).to_string();
        if t.is_empty() { None } else { Some(t) }
    } else {
        None
    }
}

#[cfg(not(windows))]
fn get_clipboard() -> Option<String> {
    None
}

#[cfg(windows)]
fn set_clipboard(text: &str) -> bool {
    let child = Command::new("powershell")
        .args(["-NoProfile", "-Command", "Set-Clipboard -Value ([Console]::In.ReadToEnd())"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else { return false };
    if let Some(stdin) = child.stdin.as_mut() {
        let _ = stdin.write_all(text.as_bytes());
    }
    child.wait().map(|s| s.success()).unwrap_or(false)
}

#[cfg(not(windows))]
fn set_clipboard(_text: &str) -> bool {
    false
}

fn load_history(file: &str) -> Vec<String> {
    match fs::read_to_string(file) {
        Ok(text) => match parse(&text) {
            Ok(JsonValue::Arr(items)) => items
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect(),
            _ => Vec::new(),
        },
        Err(_) => Vec::new(),
    }
}

fn save_history(file: &str, history: &[String]) {
    let arr = JsonValue::Arr(
        history.iter().map(|s| JsonValue::Str(s.clone())).collect(),
    );
    let _ = write_lines(
        std::path::Path::new(file),
        &[arr.to_pretty(0)],
    );
    // write_lines menambah newline; format tetap JSON valid karena dibaca utuh oleh parser kita
    let _ = read_lines(std::path::Path::new(file));
}

struct ClipApp {
    file: String,
    history: Vec<String>,
    last_seen: Option<String>,
    last_poll: Instant,
    status: String,
}

impl ClipApp {
    fn poll(&mut self) {
        let Some(current) = get_clipboard() else { return };
        if self.last_seen.as_deref() == Some(current.as_str()) {
            return;
        }
        self.last_seen = Some(current.clone());
        if !self.history.contains(&current) {
            self.history.insert(0, current);
            self.history.truncate(100);
            save_history(&self.file, &self.history);
        }
    }
}

impl eframe::App for ClipApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_poll.elapsed() >= Duration::from_secs(1) {
            self.last_poll = Instant::now();
            self.poll();
        }
        ctx.request_repaint_after(Duration::from_millis(500));

        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Clipboard History");
                ui.label(format!("{} entri · diperbarui {}", self.history.len(), today_string()));
                if ui.button("🧹 Kosongkan").clicked() {
                    self.history.clear();
                    save_history(&self.file, &self.history);
                    self.status = "Riwayat dibersihkan.".into();
                }
            });
            ui.label(&self.status);
            ui.label("Salin teks apa pun — otomatis masuk riwayat. Klik entri untuk menyalinnya lagi.");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let snapshot = self.history.clone();
                for (i, entry) in snapshot.iter().enumerate() {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        let preview: String = entry.chars().take(140).collect();
                        ui.label(&preview);
                        ui.horizontal(|ui| {
                            if ui.small_button("📋 Salin lagi").clicked() {
                                if set_clipboard(entry) {
                                    self.last_seen = Some(entry.clone());
                                    self.status = format!("Entri #{i} disalin lagi ke clipboard.");
                                }
                            }
                            if ui.small_button("🗑").clicked() {
                                self.history.remove(i);
                                save_history(&self.file, &self.history);
                            }
                        });
                    });
                }
                if self.history.is_empty() {
                    ui.label("Riwayat kosong — salin teks apa pun untuk mulai merekam.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "clipboard-history.json".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("clipboard-history — riwayat clipboard teks GUI (Windows). --smoke untuk tes baca clipboard.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match get_clipboard() {
            Some(t) => println!("smoke: clipboard berisi {} karakter (awal: {:?})", t.chars().count(), t.chars().take(40).collect::<String>()),
            None => println!("smoke: clipboard kosong/tidak terbaca"),
        }
        return;
    }
    let mut app = ClipApp {
        file,
        history: Vec::new(),
        last_seen: None,
        last_poll: Instant::now(),
        status: String::new(),
    };
    app.history = load_history(&app.file.clone());
    app.poll();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([820.0, 620.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Clipboard History",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
