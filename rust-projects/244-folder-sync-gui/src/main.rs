//! Folder Sync GUI — bandingkan folder sumber & target per file relatif,
//! rencanakan salin/perbarui/hapus (mirror), dry-run secara default.
//! Contoh: folder-sync-gui [--smoke]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use tools_shared::{args, flag_value, has_flag, walk_files};

#[derive(Clone, PartialEq)]
enum Action {
    CopyNew,
    UpdateSourceNewer,
    DeleteTargetExtra,
    Same,
    TargetNewer,
}

#[derive(Clone)]
struct PlanRow {
    rel: String,
    action: Action,
    src_size: u64,
    dst_size: u64,
}

#[derive(Clone)]
struct FileSig {
    size: u64,
    modified: u64,
}

fn signature(p: &Path) -> FileSig {
    let meta = fs::metadata(p).ok();
    FileSig {
        size: meta.as_ref().map(|m| m.len()).unwrap_or(0),
        modified: meta
            .and_then(|m| m.modified().ok())
            .map(|t| t.duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0))
            .unwrap_or(0),
    }
}

fn scan_map(root: &Path) -> BTreeMap<String, FileSig> {
    let mut map: BTreeMap<String, FileSig> = BTreeMap::new();
    for f in walk_files(root) {
        if let Ok(rel) = f.strip_prefix(root) {
            let key = rel.to_string_lossy().replace('\\', "/");
            map.insert(key, signature(&f));
        }
    }
    map
}

fn build_plan(src_root: &Path, dst_root: &Path, mirror: bool) -> Vec<PlanRow> {
    let src = scan_map(src_root);
    let dst = scan_map(dst_root);
    let mut rows: Vec<PlanRow> = Vec::new();
    for (rel, s) in &src {
        match dst.get(rel) {
            None => rows.push(PlanRow {
                rel: rel.clone(),
                action: Action::CopyNew,
                src_size: s.size,
                dst_size: 0,
            }),
            Some(d) => {
                if s.size == d.size && s.modified == d.modified {
                    rows.push(PlanRow { rel: rel.clone(), action: Action::Same, src_size: s.size, dst_size: d.size });
                } else if s.modified > d.modified {
                    rows.push(PlanRow { rel: rel.clone(), action: Action::UpdateSourceNewer, src_size: s.size, dst_size: d.size });
                } else if d.modified > s.modified {
                    rows.push(PlanRow { rel: rel.clone(), action: Action::TargetNewer, src_size: s.size, dst_size: d.size });
                } else {
                    rows.push(PlanRow { rel: rel.clone(), action: Action::UpdateSourceNewer, src_size: s.size, dst_size: d.size });
                }
            }
        }
    }
    if mirror {
        for (rel, d) in &dst {
            if !src.contains_key(rel) {
                rows.push(PlanRow {
                    rel: rel.clone(),
                    action: Action::DeleteTargetExtra,
                    src_size: 0,
                    dst_size: d.size,
                });
            }
        }
    }
    rows.sort_by(|a, b| a.rel.cmp(&b.rel));
    rows
}

fn execute_plan(src_root: &Path, dst_root: &Path, plan: &[PlanRow]) -> Result<(usize, usize), String> {
    let (mut copied, mut deleted) = (0usize, 0usize);
    for row in plan {
        let src = src_root.join(&row.rel);
        let dst = dst_root.join(&row.rel);
        match row.action {
            Action::CopyNew | Action::UpdateSourceNewer => {
                if let Some(parent) = dst.parent() {
                    fs::create_dir_all(parent).map_err(|e| format!("buat folder {}: {e}", parent.display()))?;
                }
                fs::copy(&src, &dst).map_err(|e| format!("salin {} gagal: {e}", src.display()))?;
                copied += 1;
            }
            Action::DeleteTargetExtra => {
                if dst.is_file() {
                    fs::remove_file(&dst).map_err(|e| format!("hapus {} gagal: {e}", dst.display()))?;
                    deleted += 1;
                }
            }
            _ => {}
        }
    }
    Ok((copied, deleted))
}

struct SyncApp {
    source: String,
    target: String,
    mirror: bool,
    dry_run: bool,
    confirm_execute: bool,
    plan: Vec<PlanRow>,
    status: String,
}

impl SyncApp {
    fn scan(&mut self) {
        self.plan = build_plan(Path::new(self.source.trim()), Path::new(self.target.trim()), self.mirror);
        let (mut new_count, mut upd, mut extra) = (0usize, 0usize, 0usize);
        for r in &self.plan {
            match r.action {
                Action::CopyNew => new_count += 1,
                Action::UpdateSourceNewer => upd += 1,
                Action::DeleteTargetExtra => extra += 1,
                _ => {}
            }
        }
        self.status = format!(
            "Rencana: {new_count} baru, {upd} perbarui, {extra} hapus ekstra (mirror={}).",
            self.mirror
        );
    }
    fn run_execute(&mut self) {
        if self.dry_run || !self.confirm_execute {
            self.status = "Dry-run aktif / belum konfirmasi executor — tidak ada file yang diubah.".into();
            return;
        }
        match execute_plan(Path::new(self.source.trim()), Path::new(self.target.trim()), &self.plan) {
            Ok((copied, deleted)) => {
                self.status = format!("Selesai: {copied} disalin/diupdate, {deleted} dihapus.");
                self.scan();
            }
            Err(e) => self.status = format!("Eksekusi berhenti: {e}"),
        }
    }
}

fn label_action(a: &Action) -> &'static str {
    match a {
        Action::CopyNew => "SALIN BARU",
        Action::UpdateSourceNewer => "PERBARUI",
        Action::DeleteTargetExtra => "HAPUS EKSTRA",
        Action::Same => "sama",
        Action::TargetNewer => "target lebih baru",
    }
}

impl eframe::App for SyncApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let _ = ctx;
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🔄 Folder Sync");
                ui.label("Sumber:");
                ui.add(egui::TextEdit::singleline(&mut self.source).desired_width(260.0));
                ui.label("Target:");
                ui.add(egui::TextEdit::singleline(&mut self.target).desired_width(260.0));
                if ui.button("🔍 Pindai rencana").clicked() {
                    self.scan();
                }
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.mirror, "Mirror (hapus ekstra di target)");
                ui.checkbox(&mut self.dry_run, "Dry-run (jangan ubah file)");
                ui.checkbox(&mut self.confirm_execute, "Saya konfirmasi eksekusi");
                if ui.button("▶ Jalankan rencana").clicked() {
                    self.run_execute();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("plan").striped(true).show(ui, |ui| {
                    for h in ["Aksi", "File relatif", "Ukuran sumber", "Ukuran target"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for r in self.plan.clone() {
                        let col = match r.action {
                            Action::CopyNew => egui::Color32::GREEN,
                            Action::UpdateSourceNewer => egui::Color32::from_rgb(120, 200, 255),
                            Action::DeleteTargetExtra => egui::Color32::RED,
                            Action::Same => egui::Color32::GRAY,
                            Action::TargetNewer => egui::Color32::from_rgb(240, 180, 80),
                        };
                        ui.label(egui::RichText::new(label_action(&r.action)).color(col).strong());
                        ui.label(egui::RichText::new(r.rel).monospace());
                        ui.label(r.src_size.to_string());
                        ui.label(r.dst_size.to_string());
                        ui.end_row();
                    }
                });
                if self.plan.is_empty() {
                    ui.label("Klik Pindai rencana untuk melihat rencana sinkronisasi.");                
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let source = flag_value(&a, "--source").unwrap_or_else(|| "sumber".into());
    let target = flag_value(&a, "--target").unwrap_or_else(|| "target".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("folder-sync-gui [--source SRC] [--target DST] — rencana sync folder (dry-run default). --smoke tes rencana di folder temp.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let base = std::env::temp_dir().join("batch12-sync-smoke");
        let src = base.join("src");
        let dst = base.join("dst");
        let _ = fs::remove_dir_all(&base);
        match (fs::create_dir_all(&src), fs::create_dir_all(&dst)) {
            (Ok(_), Ok(_)) => {
                let _ = fs::write(src.join("baru.txt"), "isi baru");
                let _ = fs::write(src.join("sama.txt"), "sama");
                let _ = fs::write(dst.join("sama.txt"), "sama");
                let _ = fs::write(dst.join("ekstra.txt"), "ekstra");
                let plan = build_plan(&src, &dst, true);
                let count = |act: &Action| plan.iter().filter(|r| r.action == *act).count();
                println!(
                    "smoke: rencana mirror -> baru {} hapus-ekstra {} sama {}",
                    count(&Action::CopyNew),
                    count(&Action::DeleteTargetExtra),
                    count(&Action::Same)
                );
                let _ = fs::remove_dir_all(&base);
            }
            (Err(e), _) | (_, Err(e)) => println!("smoke: gagal buat folder temp: {e}"),
        }
        return;
    }
    let app = SyncApp {
        source,
        target,
        mirror: false,
        dry_run: true,
        confirm_execute: false,
        plan: Vec::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1080.0, 700.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Folder Sync", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_counts() {
        let base = std::env::temp_dir().join("batch12-sync-test");
        let src = base.join("s");
        let dst = base.join("d");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&dst).unwrap();
        fs::write(src.join("a.txt"), "1").unwrap();
        fs::write(dst.join("b.txt"), "2").unwrap();
        let plan = build_plan(&src, &dst, true);
        assert_eq!(plan.iter().filter(|r| r.action == Action::CopyNew).count(), 1);
        assert_eq!(plan.iter().filter(|r| r.action == Action::DeleteTargetExtra).count(), 1);
        let _ = fs::remove_dir_all(&base);
    }
}
