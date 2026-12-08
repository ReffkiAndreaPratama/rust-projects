//! Terminal GUI — shell interaktif (cmd.exe di Windows, sh di Unix) lewat pipe
//! di dalam jendela egui. Input baris per baris di bawah, output tampil di atas.
//! Catatan: ini shell via pipe, bukan PTY layar-penuh (program interaktif
//! layar-penuh seperti editor terminal tidak didukung).
//! Contoh: terminal-gui [--smoke]   (smoke: jalankan echo lewat shell sungguhan)

use std::io::{Read, Write};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;
use tools_shared::args;

fn strip_ansi(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // lewati sampai huruf penutup sequence
            for n in chars.by_ref() {
                if n.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        if c != '\r' {
            out.push(c);
        }
    }
    out
}

struct TermApp {
    output: String,
    input: String,
    writer: Option<Box<dyn Write + Send>>,
    rx: Option<Receiver<Vec<u8>>>,
    // child wajib disimpan selama sesi hidup
    #[allow(dead_code)]
    child: Option<std::process::Child>,
    status: String,
}

impl TermApp {
    fn spawn_shell() -> Result<
        (
            Box<dyn Write + Send>,
            Receiver<Vec<u8>>,
            std::process::Child,
        ),
        String,
    > {
        // Shell interaktif lewat pipe (bukan PTY penuh): di beberapa mesin
        // Windows, proses anak conpty/portable-pty gagal STATUS_DLL_INIT_FAILED
        // (0xC0000142). Pipe andal untuk perintah baris-per-baris seperti UI ini;
        // program layar-penuh interaktif tidak didukung.
        let program = if cfg!(windows) { "cmd.exe" } else { "sh" };
        let mut child = std::process::Command::new(program)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .current_dir(std::env::current_dir().unwrap_or_else(|_| ".".into()))
            .spawn()
            .map_err(|e| format!("gagal spawn shell ({program}): {e}"))?;
        let writer: Box<dyn Write + Send> = Box::new(
            child
                .stdin
                .take()
                .ok_or("stdin shell tidak tersedia")?,
        );
        let (tx, rx) = channel::<Vec<u8>>();
        if let Some(mut stdout) = child.stdout.take() {
            let tx = tx.clone();
            std::thread::spawn(move || {
                let mut buf = [0u8; 4096];
                loop {
                    match stdout.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            if tx.send(buf[..n].to_vec()).is_err() {
                                break;
                            }
                        }
                    }
                }
            });
        }
        if let Some(mut stderr) = child.stderr.take() {
            let tx = tx.clone();
            std::thread::spawn(move || {
                let mut buf = [0u8; 4096];
                loop {
                    match stderr.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            if tx.send(buf[..n].to_vec()).is_err() {
                                break;
                            }
                        }
                    }
                }
            });
        }
        drop(tx);
        Ok((writer, rx, child))
    }
    fn drain_output(&mut self) {
        let Some(rx) = &self.rx else { return };
        loop {
            match rx.try_recv() {
                Ok(bytes) => {
                    let text = String::from_utf8_lossy(&bytes).into_owned();
                    self.output.push_str(&strip_ansi(&text));
                    if self.output.len() > 200_000 {
                        let cut = self.output.len() - 100_000;
                        self.output.drain(..cut);
                    }
                }
                Err(_) => break,
            }
        }
    }
    fn send_input(&mut self) {
        let line = self.input.clone();
        self.input.clear();
        if let Some(w) = &mut self.writer {
            let _ = w.write_all(line.as_bytes());
            let _ = w.write_all(b"\r\n");
            let _ = w.flush();
        }
    }
}

impl eframe::App for TermApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_output();
        ctx.request_repaint_after(Duration::from_millis(100));
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Terminal (shell interaktif)").strong());
                ui.label(&self.status);
            });
        });
        egui::TopBottomPanel::bottom("input").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Perintah:");
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut self.input)
                        .desired_width(560.0)
                        .hint_text("dir / ls / echo halo — Enter untuk menjalankan")
                        .font(egui::FontId::monospace(14.0)),
                );
                if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.send_input();
                }
                if ui.button("Kirim").clicked() {
                    self.send_input();
                }
                if ui.button("🧹 Bersihkan layar").clicked() {
                    self.output.clear();
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(&self.output).monospace());
                    if self.output.is_empty() {
                        ui.label("Menunggu output shell…");
                    }
                });
        });
    }
}

fn smoke_echo() -> bool {
    let Ok((mut writer, rx, mut child)) = TermApp::spawn_shell() else {
        return false;
    };
    let cmd = if cfg!(windows) {
        "echo hello-pty-terminal\r\n"
    } else {
        "echo hello-pty-terminal\n"
    };
    let send_cmd = |w: &mut (dyn Write + Send)| -> bool {
        if w.write_all(cmd.as_bytes()).is_err() {
            return false;
        }
        let _ = w.flush();
        true
    };
    // beri shell waktu start (prompt PowerShell bisa lambat); kosongkan output awal
    let mut collected = String::new();
    let boot_deadline = std::time::Instant::now() + Duration::from_millis(1200);
    while std::time::Instant::now() < boot_deadline {
        match rx.recv_timeout(Duration::from_millis(150)) {
            Ok(bytes) => collected.push_str(&strip_ansi(&String::from_utf8_lossy(&bytes))),
            Err(_) => {}
        }
    }
    if !send_cmd(&mut writer) {
        let _ = child.try_wait();
        return false;
    }
    let mut last_send = std::time::Instant::now();
    let deadline = std::time::Instant::now() + Duration::from_secs(12);
    while std::time::Instant::now() < deadline {
        match rx.recv_timeout(Duration::from_millis(250)) {
            Ok(bytes) => {
                collected.push_str(&strip_ansi(&String::from_utf8_lossy(&bytes)));
                if collected.contains("hello-pty-terminal") {
                    return true;
                }
            }
            Err(_) => {
                if collected.contains("hello-pty-terminal") {
                    return true;
                }
                // input pertama bisa tertelan saat shell belum siap — kirim ulang
                if last_send.elapsed() >= Duration::from_millis(1500) {
                    if !send_cmd(&mut writer) {
                        return false;
                    }
                    last_send = std::time::Instant::now();
                }
            }
        }
    }
    collected.contains("hello-pty-terminal")
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("terminal-gui — shell interaktif GUI (cmd.exe/sh via pipe). --smoke: tes echo lewat shell.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        println!("smoke: echo via shell berhasil = {}", smoke_echo());
        return;
    }
    let (writer, rx, child) = match TermApp::spawn_shell() {
        Ok(pair) => (Some(pair.0), Some(pair.1), Some(pair.2)),
        Err(e) => {
            eprintln!("Gagal membuka shell: {e}");
            return;
        }
    };
    let app = TermApp {
        output: String::new(),
        input: String::new(),
        writer,
        rx,
        child,
        status: "Shell aktif. Ketik perintah di bawah lalu Enter.".into(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Terminal",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
