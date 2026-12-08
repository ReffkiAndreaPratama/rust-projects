//! Disk Cleanup GUI — pindai kandidat sampah: folder Temp pengguna dan
//! file besar di Downloads. Hapus hanya dengan konfirmasi eksplisit,
//! dan hanya file di dalam akar kategori yang dipindai.
//! Contoh: disk-cleanup-gui [--smoke]

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tools_shared::{args, format_size, has_flag, walk_files};

#[derive(Clone)]
struct Candidate {
    path: PathBuf,
    size: u64,
    age_days: u64,
    category: String,
}

fn scan_category(root: &Path, category: &str, min_size: u64, max_age_days: Option<u64>) -> Vec<Candidate> {
    let now = SystemTime::now();
    let mut out: Vec<Candidate> = Vec::new();
    if !root.is_dir() {
        return out;
    }
    for f in walk_files(root) {
        let Ok(meta) = fs::metadata(&f) else { continue };
        if !meta.is_file() || meta.len() < min_size {
            continue;
        }
        let age_days = meta
            .modified()
            .ok()
            .and_then(|t| now.duration_since(t).ok())
            .map(|d| d.as_secs() / 86_400)
            .unwrap_or(0);
        if let Some(max_age) = max_age_days {
            if age_days < max_age {
                continue;
            }
        }
        out.push(Candidate {
            path: f,
            size: meta.len(),
            age_days,
            category: category.to_string(),
        });
    }
    out.sort_by_key(|c| std::cmp::Reverse(c.size));
    out
}

fn user_temp() -> PathBuf {
    std::env::temp_dir()
}

fn downloads_dir() -> PathBuf {
    let home = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join("Downloads")
}

fn is_under(child: &Path, root: &Path) -> bool {
    let child_canon = fs::canonicalize(child).unwrap_or_else(|_| child.to_path_buf());
    let root_canon = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    child_canon.starts_with(&root_canon)
}

struct CleanupApp {
    include_temp: bool,
    include_downloads: bool,
    confirm: bool,
    candidates: Vec<Candidate>,
    selected: Option<usize>,
    status: String,
}

impl CleanupApp {
    fn scan(&mut self) {
        let mut all: Vec<Candidate> = Vec::new();
        if self.include_temp {
            all.extend(scan_category(&user_temp(), "Temp", 0, None));
        }
        if self.include_downloads {
            // hanya file besar (>50 MB) di Downloads
            all.extend(scan_category(&downloads_dir(), "Downloads >50MB", 50 * 1024 * 1024, None));
        }
        all.sort_by_key(|c| std::cmp::Reverse(c.size));
        self.candidates = all;
        let total: u64 = self.candidates.iter().map(|c| c.size).sum();
        self.status = format!(
            "{} kandidat, total {} yang bisa dibersihkan.",
            self.candidates.len(),
            format_size(total)
        );
    }
    fn delete_selected(&mut self) {
        if !self.confirm {
            self.status = "Centang konfirmasi dulu sebelum menghapus.".into();
            return;
        }
        let Some(i) = self.selected else {
            self.status = "Pilih file dulu.".into();
            return;
        };
        let Some(cand) = self.candidates.get(i).cloned() else { return };
        let root = if cand.category.starts_with("Temp") {
            user_temp()
        } else {
            downloads_dir()
        };
        if !is_under(&cand.path, &root) {
            self.status = "Ditolak: file di luar folder kategori yang dipindai.".into();
            return;
        }
        match fs::remove_file(&cand.path) {
            Ok(()) => {
                self.status = format!("Terhapus: {} ({})", cand.path.display(), format_size(cand.size));
                self.candidates.remove(i);
                self.selected = None;
            }
            Err(e) => self.status = format!("Gagal menghapus {}: {e}", cand.path.display()),
        }
    }
    fn delete_all(&mut self) {
        if !self.confirm {
            self.status = "Centang konfirmasi dulu sebelum menghapus semua.".into();
            return;
        }
        let roots = [user_temp(), downloads_dir()];
        let mut removed = 0usize;
        let mut failed = 0usize;
        let list = self.candidates.clone();
        for cand in &list {
            if roots.iter().any(|r| is_under(&cand.path, r)) {
                match fs::remove_file(&cand.path) {
                    Ok(()) => removed += 1,
                    Err(_) => failed += 1,
                }
            }
        }
        self.status = format!("Selesai: {removed} terhapus, {failed} gagal/dilewati.");
        self.scan();
    }
}

impl eframe::App for CleanupApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let _ = Duration::from_secs(1);
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🧹 Disk Cleanup");
                ui.checkbox(&mut self.include_temp, "Folder Temp pengguna");
                ui.checkbox(&mut self.include_downloads, "Downloads >50MB");
                if ui.button("🔍 Pindai").clicked() {
                    self.scan();
                }
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.confirm, "Saya konfirmasi penghapusan");
                if ui.button("🗑 Hapus terpilih").clicked() {
                    self.delete_selected();
                }
                if ui.button("🗑 Hapus SEMUA kandidat").clicked() {
                    self.delete_all();
                }
            });
            ui.label(&self.status);
            ui.label("Hanya file di dalam folder kategori terpindai yang bisa dihapus aplikasi ini.");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("candidates").striped(true).show(ui, |ui| {
                    for h in ["Kategori", "Ukuran", "Umur", "Path"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for (i, c) in self.candidates.clone().iter().enumerate() {
                        let selected = self.selected == Some(i);
                        ui.label(&c.category);
                        if ui.selectable_label(selected, format_size(c.size)).clicked() {
                            self.selected = Some(i);
                        }
                        ui.label(format!("{} hari", c.age_days));
                        let mut p = c.path.display().to_string();
                        if p.chars().count() > 90 {
                            p = format!("{}…", p.chars().take(90).collect::<String>());
                        }
                        ui.label(egui::RichText::new(p).monospace());
                        ui.end_row();
                    }
                });
                if self.candidates.is_empty() {
                    ui.label("Klik Pindai untuk mencari kandidat pembersihan.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("disk-cleanup-gui — pindai Temp & Downloads besar, hapus dengan konfirmasi. --smoke hanya pindai (tanpa hapus).");
        return;
    }
    if has_flag(&a, "--smoke") {
        let temp_cands = scan_category(&user_temp(), "Temp", 0, None);
        let dl_cands = scan_category(&downloads_dir(), "Downloads", 50 * 1024 * 1024, None);
        println!(
            "smoke: Temp {} file ({}), Downloads>50MB {} file ({}); epoch={}",
            temp_cands.len(),
            format_size(temp_cands.iter().map(|c| c.size).sum()),
            dl_cands.len(),
            format_size(dl_cands.iter().map(|c| c.size).sum()),
            SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
        );
        if let Some(top) = temp_cands.iter().max_by_key(|c| c.size) {
            println!("  terbesar di Temp: {} ({})", top.path.display(), format_size(top.size));
        }
        return;
    }
    let mut app = CleanupApp {
        include_temp: true,
        include_downloads: true,
        confirm: false,
        candidates: Vec::new(),
        selected: None,
        status: String::new(),
    };
    app.scan();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1120.0, 700.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Disk Cleanup", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_temp_dir() {
        let tmp = std::env::temp_dir().join("batch12-cleanup-test");
        let _ = fs::create_dir_all(&tmp);
        let _ = fs::write(tmp.join("a.tmp"), "12345");
        let found = scan_category(&tmp, "uji", 0, None);
        assert_eq!(found.len(), 1);
        assert!(is_under(&found[0].path, &tmp));
        let _ = fs::remove_dir_all(&tmp);
    }
}
