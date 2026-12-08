//! Hosts Editor GUI — lihat/tambah/hapus entri file hosts dengan aman.
//! Setiap simpan membuat salinan cadangan `hosts-editor-backup.bak` di folder
//! yang sama. File sistem Windows umumnya butuh aplikasi sebagai Administrator
//! untuk menyimpan; kalau gagal, pesan errornya ditampilkan apa adanya.
//! Contoh: hosts-editor-gui [--file hosts] [--smoke]

use std::fs;
use std::path::{Path, PathBuf};
use tools_shared::{args, flag_value, has_flag};

#[derive(Clone)]
struct HostEntry {
    ip: String,
    hostnames: Vec<String>,
    line_no: usize,
}

#[derive(Clone)]
struct HostsFile {
    raw_lines: Vec<String>,
    entries: Vec<HostEntry>,
}

fn default_hosts_path() -> PathBuf {
    if cfg!(windows) {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
        PathBuf::from(root)
            .join("System32")
            .join("drivers")
            .join("etc")
            .join("hosts")
    } else {
        PathBuf::from("/etc/hosts")
    }
}

fn parse_hosts(text: &str) -> HostsFile {
    let raw_lines: Vec<String> = text.lines().map(|s| s.to_string()).collect();
    let mut entries: Vec<HostEntry> = Vec::new();
    for (i, raw) in raw_lines.iter().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 {
            entries.push(HostEntry {
                ip: parts[0].to_string(),
                hostnames: parts[1..].iter().map(|s| s.to_string()).collect(),
                line_no: i + 1,
            });
        }
    }
    HostsFile { raw_lines, entries }
}

fn load_hosts(path: &Path) -> Result<HostsFile, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("gagal membaca {}: {e}", path.display()))?;
    Ok(parse_hosts(&text))
}

fn rebuild_text(hf: &HostsFile) -> String {
    let mut out = hf.raw_lines.join("\n");
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

struct HostsApp {
    path: String,
    hf: Option<HostsFile>,
    selected_line: Option<usize>,
    new_ip: String,
    new_host: String,
    status: String,
}

impl HostsApp {
    fn load(&mut self) {
        match load_hosts(Path::new(self.path.trim())) {
            Ok(hf) => {
                self.status = format!("{} entri dari {}", hf.entries.len(), self.path);
                self.hf = Some(hf);
            }
            Err(e) => self.status = e,
        }
    }
    fn save(&mut self, hf: &HostsFile) -> Result<String, String> {
        let path = PathBuf::from(self.path.trim());
        if let Some(parent) = path.parent() {
            let backup = parent.join("hosts-editor-backup.bak");
            match fs::copy(&path, &backup) {
                Ok(_) => {}
                Err(e) => return Err(format!("gagal membuat cadangan di {}: {e}", backup.display())),
            }
        }
        let text = rebuild_text(hf);
        fs::write(&path, &text).map_err(|e| {
            format!(
                "gagal menyimpan {}: {e} (file sistem biasanya butuh aplikasi sebagai Administrator)",
                path.display()
            )
        })?;
        Ok(format!(
            "Tersimpan ke {} (cadangan: hosts-editor-backup.bak di folder yang sama).",
            path.display()
        ))
    }
}

impl eframe::App for HostsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(480.0));
                if ui.button("Muat ulang").clicked() {
                    self.load();
                }
            });
            ui.horizontal(|ui| {
                ui.label("IP baru:");
                ui.add(egui::TextEdit::singleline(&mut self.new_ip).desired_width(150.0).hint_text("127.0.0.1"));
                ui.label("Hostname:");
                ui.add(egui::TextEdit::singleline(&mut self.new_host).desired_width(220.0).hint_text("dev.local"));
                if ui.button("➕ Tambah entri").clicked() {
                    let ip = self.new_ip.trim().to_string();
                    let host = self.new_host.trim().to_string();
                    if ip.is_empty() || host.is_empty() {
                        self.status = "IP dan hostname wajib diisi.".into();
                    } else if let Some(hf) = &mut self.hf {
                        hf.raw_lines.push(format!("{ip} {host}"));
                        let line_no = hf.raw_lines.len();
                        hf.entries.push(HostEntry {
                            ip,
                            hostnames: vec![host],
                            line_no,
                        });
                        self.status = "Entri ditambahkan di memori — klik Simpan untuk menulis file.".into();
                    } else {
                        self.status = "Muat file hosts dulu.".into();
                    }
                }
                if ui.button("🗑 Hapus terpilih").clicked() {
                    if let (Some(hf), Some(line_no)) = (&mut self.hf, self.selected_line) {
                        if line_no >= 1 && line_no <= hf.raw_lines.len() {
                            hf.raw_lines.remove(line_no - 1);
                            // bangun ulang entri dari raw terbaru
                            let text = hf.raw_lines.join("\n");
                            let rebuilt = parse_hosts(&text);
                            *hf = rebuilt;
                            self.status = format!("Baris {line_no} dihapus di memori — klik Simpan untuk menulis.");
                            self.selected_line = None;
                        }
                    }
                }
                if ui.button("💾 Simpan").clicked() {
                    if let Some(hf) = self.hf.clone() {
                        self.status = match self.save(&hf) {
                            Ok(m) => m,
                            Err(e) => e,
                        };
                        if self.status.starts_with("Tersimpan") {
                            self.load();
                        }
                    }
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            match &self.hf {
                None => {
                    ui.label("Klik Muat ulang untuk membaca file hosts.");
                }
                Some(hf) => {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        egui::Grid::new("hosts").striped(true).show(ui, |ui| {
                            for h in ["Baris", "IP", "Hostname"] {
                                ui.label(egui::RichText::new(h).strong());
                            }
                            ui.end_row();
                            for e in hf.entries.clone() {
                                let selected = self.selected_line == Some(e.line_no);
                                if ui.selectable_label(selected, e.line_no.to_string()).clicked() {
                                    self.selected_line = Some(e.line_no);
                                }
                                ui.label(egui::RichText::new(&e.ip).monospace());
                                ui.label(e.hostnames.join(" "));
                                ui.end_row();
                            }
                        });
                        if hf.entries.is_empty() {
                            ui.label("Tidak ada entri aktif (semua baris komentar/kosong).");
                        }
                        ui.separator();
                        ui.label("Catatan baris mentah (termasuk komentar) dipertahankan apa adanya saat disimpan.");
                    });
                }
            }
        });
    }
}

fn main() {
    let a = args();
    let path = flag_value(&a, "--file")
        .unwrap_or_else(|| default_hosts_path().display().to_string());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("hosts-editor-gui [--file PATH] — sunting file hosts dengan cadangan otomatis. --smoke untuk tes parse.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let target = if Path::new(&path).exists() {
            path.clone()
        } else {
            println!("smoke: file contoh tidak ditemukan di {path}, pakai sampel bawaan");
            let sample = "127.0.0.1 localhost\n# komentar\n192.168.1.5 router.local gateway\n";
            let hf = parse_hosts(sample);
            println!("smoke: sampel -> {} entri", hf.entries.len());
            for e in &hf.entries {
                println!("  baris {}: {} -> {}", e.line_no, e.ip, e.hostnames.join(" "));
            }
            return;
        };
        match load_hosts(Path::new(&target)) {
            Ok(hf) => {
                println!("smoke: {} entri di {target}", hf.entries.len());
                for e in hf.entries.iter().take(4) {
                    println!("  baris {}: {} -> {}", e.line_no, e.ip, e.hostnames.join(" "));
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = HostsApp {
        path,
        hf: None,
        selected_line: None,
        new_ip: String::new(),
        new_host: String::new(),
        status: String::new(),
    };
    app.load();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Hosts Editor", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sample() {
        let hf = parse_hosts("127.0.0.1 localhost\n# c\n10.0.0.1 a b # trailing");
        assert_eq!(hf.entries.len(), 2);
        assert_eq!(hf.entries[1].hostnames.len(), 2);
    }
}
