//! Git Branch GUI — daftar branch lokal/remote repo (`git branch -a -vv`),
//! checkout, branch baru, hapus branch lokal (aman -d). Contoh: git-branch-gui [repo] [--smoke]

use std::process::Command;
use tools_shared::{args, flag_value, has_flag};

#[derive(Clone)]
struct BranchInfo {
    name: String,
    current: bool,
    remote: bool,
    detail: String, // hash + subject / -> target
}

fn parse_branch_vv(text: &str) -> Vec<BranchInfo> {
    let mut out: Vec<BranchInfo> = Vec::new();
    for raw in text.lines() {
        let current = raw.starts_with('*');
        let line = raw.trim_start_matches(['*', ' ']);
        if line.is_empty() {
            continue;
        }
        let (name, detail) = match line.find(char::is_whitespace) {
            Some(i) => (line[..i].trim().to_string(), line[i..].trim().to_string()),
            None => (line.to_string(), String::new()),
        };
        out.push(BranchInfo {
            remote: name.starts_with("remotes/"),
            name,
            current,
            detail,
        });
    }
    // lokal dulu, lalu remote; abjad di tiap kelompok
    out.sort_by(|a, b| {
        a.remote
            .cmp(&b.remote)
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
    });
    out
}

fn git(repo: &str, argsv: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(["-C", repo])
        .args(argsv)
        .output()
        .map_err(|e| format!("gagal menjalankan git: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        Ok(stdout)
    } else {
        Err(format!(
            "git {} gagal (exit {:?}): {}",
            argsv.join(" "),
            out.status.code(),
            if stderr.is_empty() { stdout.trim().to_string() } else { stderr }
        ))
    }
}

fn list_branches(repo: &str) -> Result<Vec<BranchInfo>, String> {
    let text = git(repo, &["branch", "-a", "-vv", "--no-color"])?;
    Ok(parse_branch_vv(&text))
}

struct GitBranchApp {
    repo: String,
    branches: Vec<BranchInfo>,
    selected: Option<String>,
    new_name: String,
    status: String,
}

impl GitBranchApp {
    fn refresh(&mut self) {
        match list_branches(self.repo.trim()) {
            Ok(v) => {
                self.status = format!("{} branch di {}", v.len(), self.repo.trim());
                self.branches = v;
            }
            Err(e) => {
                self.branches.clear();
                self.status = format!("Gagal membaca repo: {e}");
            }
        }
    }
    fn checkout_selected(&mut self) {
        let Some(sel) = self.selected.clone() else {
            self.status = "Pilih branch dulu.".into();
            return;
        };
        let result = if let Some(rest) = sel.strip_prefix("remotes/") {
            // remotes/origin/fitur -> buat branch lokal 'fitur' tracking
            let local = rest.split_once('/').map(|(_, tail)| tail.to_string()).unwrap_or_else(|| rest.to_string());
            if local == "HEAD" {
                Err("Tidak bisa checkout penunjuk HEAD remote.".into())
            } else {
                git(self.repo.trim(), &["checkout", "-b", &local, &sel])
            }
        } else {
            git(self.repo.trim(), &["checkout", &sel])
        };
        self.status = match result {
            Ok(out) => format!("Checkout OK: {}", out.trim().lines().next().unwrap_or("")),
            Err(e) => e,
        };
        self.refresh();
    }
    fn delete_selected(&mut self) {
        let Some(sel) = self.selected.clone() else {
            self.status = "Pilih branch lokal dulu.".into();
            return;
        };
        if sel.starts_with("remotes/") {
            self.status = "Hapus hanya untuk branch lokal di GUI ini.".into();
            return;
        }
        match git(self.repo.trim(), &["branch", "-d", &sel]) {
            Ok(out) => {
                self.status = format!("Terhapus: {}", out.trim());
                self.selected = None;
                self.refresh();
            }
            Err(e) => self.status = format!("Hapus gagal (branch dipakai/belum merged?): {e}"),
        }
    }
    fn create_new(&mut self) {
        let name = self.new_name.trim().to_string();
        if name.is_empty() {
            self.status = "Nama branch baru wajib diisi.".into();
            return;
        }
        match git(self.repo.trim(), &["checkout", "-b", &name]) {
            Ok(out) => {
                self.status = format!("Branch baru '{name}': {}", out.trim().lines().next().unwrap_or(""));
                self.new_name.clear();
                self.refresh();
            }
            Err(e) => self.status = e,
        }
    }
}

impl eframe::App for GitBranchApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🌿 Git Branches");
                ui.add(egui::TextEdit::singleline(&mut self.repo).desired_width(320.0).hint_text("path/repo"));
                if ui.button("↻ Segarkan").clicked() {
                    self.refresh();
                }
                if ui.button("⇄ Checkout terpilih").clicked() {
                    self.checkout_selected();
                }
                if ui.button("🗑 Hapus terpilih").clicked() {
                    self.delete_selected();
                }
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.new_name).desired_width(240.0).hint_text("nama-branch-baru"));
                if ui.button("➕ Buat & checkout branch baru").clicked() {
                    self.create_new();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for b in self.branches.clone() {
                    let selected = self.selected.as_deref() == Some(b.name.as_str());
                    let marker = if b.current { "● " } else { "  " };
                    let kind = if b.remote { "remote" } else { "lokal" };
                    if ui.selectable_label(selected, format!("{marker}{} [{}] {}", b.name, kind, b.detail)).clicked() {
                        self.selected = Some(b.name.clone());
                    }
                }
                if self.branches.is_empty() {
                    ui.label("Belum ada branch terbaca — periksa path repo lalu Segarkan.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let repo = flag_value(&a, "--repo")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| ".".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("git-branch-gui [repo] — kelola branch Git (checkout/baru/hapus). --smoke daftar branch.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match list_branches(&repo) {
            Ok(v) => {
                let current = v.iter().find(|b| b.current).map(|b| b.name.clone()).unwrap_or_else(|| "-".into());
                println!("smoke: {} branch di {repo}, aktif: {current}", v.len());
                for b in v.iter().take(5) {
                    println!("  {}{} {}", if b.current { "* " } else { "  " }, b.name, b.detail);
                }
            }
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = GitBranchApp {
        repo,
        branches: Vec::new(),
        selected: None,
        new_name: String::new(),
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1020.0, 660.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Git Branches", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sample() {
        let sample = "* main abc1234 pesan commit\n  fitur-x def5678 kerja\n  remotes/origin/main abc1234 pesan commit";
        let v = parse_branch_vv(sample);
        assert_eq!(v.len(), 3);
        assert!(v.iter().any(|b| b.current && b.name == "main"));
        assert!(v.iter().any(|b| b.remote));
    }
}
