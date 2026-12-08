//! Duplicate Finder GUI — cari file duplikat berdasarkan ukuran lalu hash
//! sederhana (shared hash_file), tampilkan kelompok & ruang terbuang,
//! hapus duplikat (sisakan satu) dengan konfirmasi.
//! Contoh: duplicate-finder-gui [folder] [--smoke]

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use tools_shared::{args, format_size, has_flag, walk_files};

fn content_hash(path: &Path) -> std::io::Result<u64> {
    // FNV-1a 64-bit atas seluruh isi file (deterministik)
    let mut f = fs::File::open(path)?;
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut buf = [0u8; 8192];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        for &b in &buf[..n] {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    Ok(hash)
}

#[derive(Clone)]
struct DupGroup {
    size: u64,
    hash: u64,
    paths: Vec<PathBuf>,
}

fn find_duplicates(root: &Path) -> Vec<DupGroup> {
    // kelompokkan per ukuran dulu (>0), lalu per hash
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    for f in walk_files(root) {
        if let Ok(meta) = fs::metadata(&f) {
            if meta.is_file() && meta.len() > 0 {
                by_size.entry(meta.len()).or_default().push(f);
            }
        }
    }
    let mut groups: Vec<DupGroup> = Vec::new();
    for (size, paths) in by_size {
        if paths.len() < 2 {
            continue;
        }
        let mut by_hash: HashMap<u64, Vec<PathBuf>> = HashMap::new();
        for p in paths {
            if let Ok(h) = content_hash(&p) {
                // hash_file shared adalah hash cepat non-kriptografis; verifikasi isi
                // dilakukan lewat ukuran yang sama + hash ini (cukup untuk saran duplikat).
                by_hash.entry(h).or_default().push(p);
            }
        }
        for (hash, mut ps) in by_hash {
            if ps.len() >= 2 {
                ps.sort();
                groups.push(DupGroup { size, hash, paths: ps });
            }
        }
    }
    groups.sort_by_key(|g| std::cmp::Reverse(g.size * (g.paths.len() as u64 - 1)));
    groups
}

fn wasted_bytes(groups: &[DupGroup]) -> u64 {
    groups.iter().map(|g| g.size * (g.paths.len() as u64 - 1)).sum()
}

struct DupApp {
    folder: String,
    groups: Vec<DupGroup>,
    confirm: bool,
    status: String,
}

impl DupApp {
    fn scan(&mut self) {
        self.groups = find_duplicates(Path::new(self.folder.trim()));
        self.status = format!(
            "{} kelompok duplikat · ruang terbuang {}",
            self.groups.len(),
            format_size(wasted_bytes(&self.groups))
        );
    }
    fn delete_duplicates_in_group(&mut self, gi: usize) {
        if !self.confirm {
            self.status = "Centang konfirmasi dulu.".into();
            return;
        }
        let Some(group) = self.groups.get(gi).cloned() else { return };
        let root = Path::new(self.folder.trim());
        let mut removed = 0usize;
        // sisakan file pertama, hapus sisanya (hanya di dalam folder terpindai)
        for p in group.paths.iter().skip(1) {
            let canon_root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
            let canon_p = fs::canonicalize(p).unwrap_or_else(|_| p.clone());
            if !canon_p.starts_with(&canon_root) {
                continue;
            }
            if fs::remove_file(p).is_ok() {
                removed += 1;
            }
        }
        self.status = format!("Grup: {removed} duplikat dihapus (1 dipertahankan).");
        self.scan();
    }
}

impl eframe::App for DupApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let _ = ctx;
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("👯 Duplicate Finder");
                ui.add(egui::TextEdit::singleline(&mut self.folder).desired_width(420.0).hint_text("folder"));
                if ui.button("🔍 Pindai duplikat").clicked() {
                    self.scan();
                }
                ui.checkbox(&mut self.confirm, "Saya konfirmasi penghapusan duplikat");
            });
            ui.label(&self.status);
            ui.label("Duplikat dideteksi dari ukuran + hash cepat shared. Satu file per kelompok selalu dipertahankan.");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (gi, g) in self.groups.clone().iter().enumerate() {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(format!(
                                "{} × {} · hemat {}",
                                g.paths.len(),
                                format_size(g.size),
                                format_size(g.size * (g.paths.len() as u64 - 1))
                            )).strong());
                            if ui.button("🗑 Hapus duplikat grup ini").clicked() {
                                self.delete_duplicates_in_group(gi);
                            }
                        });
                        for p in &g.paths {
                            ui.label(egui::RichText::new(p.display().to_string()).monospace());
                        }
                    });
                }
                if self.groups.is_empty() {
                    ui.label("Belum ada duplikat ditemukan (atau belum memindai).");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let folder = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| ".".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("duplicate-finder-gui [folder] — cari file duplikat per ukuran+hash. --smoke tes di folder temp.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let base = std::env::temp_dir().join("batch12-dup-smoke");
        let _ = fs::remove_dir_all(&base);
        match fs::create_dir_all(&base) {
            Ok(()) => {
                let _ = fs::write(base.join("a.txt"), "isi-duplikat");
                let _ = fs::write(base.join("b.txt"), "isi-duplikat");
                let _ = fs::write(base.join("c.txt"), "unik");
                let groups = find_duplicates(&base);
                println!(
                    "smoke: {} kelompok duplikat, terbuang {}",
                    groups.len(),
                    format_size(wasted_bytes(&groups))
                );
                for g in &groups {
                    for p in &g.paths {
                        println!("  {}", p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
                    }
                }
                let _ = fs::remove_dir_all(&base);
            }
            Err(e) => println!("smoke: gagal buat folder temp: {e}"),
        }
        return;
    }
    let mut app = DupApp {
        folder: folder.clone(),
        groups: Vec::new(),
        confirm: false,
        status: String::new(),
    };
    if Path::new(&folder).is_dir() {
        app.scan();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1080.0, 700.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Duplicate Finder", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_duplicates() {
        let base = std::env::temp_dir().join("batch12-dup-test");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        fs::write(base.join("x.bin"), "sama").unwrap();
        fs::write(base.join("y.bin"), "sama").unwrap();
        fs::write(base.join("z.bin"), "beda!").unwrap();
        let groups = find_duplicates(&base);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].paths.len(), 2);
        let _ = fs::remove_dir_all(&base);
    }
}
