//! Git GUI — klien git lite: status, log, branch, diff per file, commit.
//! Terinspirasi GitHub Desktop. Semua aksi memanggil `git` bawaan.
//! Contoh: git-gui [path-repo]

use std::path::Path;
use std::process::Command;
use tools_shared::args;

fn run_git(repo: &str, argv: &[&str]) -> (bool, String) {
    match Command::new("git").args(argv).current_dir(repo).output() {
        Ok(out) => {
            let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
            if !out.status.success() {
                text.push_str(&String::from_utf8_lossy(&out.stderr));
            }
            (out.status.success(), text.trim().to_string())
        }
        Err(e) => (false, format!("git tidak bisa dijalankan: {e}")),
    }
}

struct GitApp {
    repo: String,
    changed: Vec<String>,
    log: Vec<String>,
    branches: Vec<String>,
    diff: String,
    commit_msg: String,
    status: String,
}

impl GitApp {
    fn new(repo: String) -> Self {
        let mut app = GitApp {
            repo,
            changed: Vec::new(),
            log: Vec::new(),
            branches: Vec::new(),
            diff: String::new(),
            commit_msg: String::new(),
            status: String::new(),
        };
        app.refresh();
        app
    }
    fn refresh(&mut self) {
        if !Path::new(&self.repo).is_dir() {
            self.status = format!("Folder tidak ditemukan: {}", self.repo);
            return;
        }
        let (ok, st) = run_git(&self.repo, &["status", "--short"]);
        if !ok {
            self.status = format!("Bukan git repo / error:\n{st}");
            self.changed.clear();
            self.log.clear();
            self.branches.clear();
            return;
        }
        self.changed = st
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                // format: XY <path>  (rename: lama -> baru)
                let p = if l.len() > 3 { &l[3..] } else { l.trim() };
                match p.split_once(" -> ") {
                    Some((_, new)) => new.trim().to_string(),
                    None => p.trim().to_string(),
                }
            })
            .collect();
        let (_, log) = run_git(&self.repo, &["log", "-15", "--pretty=format:%h %ad %s", "--date=short"]);
        self.log = log.lines().map(|s| s.to_string()).collect();
        let (_, br) = run_git(&self.repo, &["branch", "--all"]);
        self.branches = br
            .lines()
            .map(|l| l.trim().trim_start_matches("* ").to_string())
            .filter(|l| !l.is_empty())
            .collect();
        self.status = format!("{} file berubah", self.changed.len());
    }
    fn view_diff(&mut self, file: &str) {
        let (_, d) = run_git(&self.repo, &["diff", "HEAD", "--", file]);
        self.diff = if d.is_empty() {
            format!("(tidak ada diff vs HEAD untuk {file})")
        } else {
            d
        };
    }
    fn commit(&mut self) {
        let msg = self.commit_msg.trim().to_string();
        if msg.is_empty() {
            self.status = "Tulis pesan commit dulu.".into();
            return;
        }
        let (ok_add, out_add) = run_git(&self.repo, &["add", "-A"]);
        if !ok_add {
            self.status = format!("git add gagal:\n{out_add}");
            return;
        }
        let (ok, out) = run_git(&self.repo, &["commit", "-m", &msg]);
        self.status = if ok {
            self.commit_msg.clear();
            format!("Commit berhasil:\n{out}")
        } else {
            format!("Commit gagal:\n{out}")
        };
        self.refresh();
    }
}

impl eframe::App for GitApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.repo).desired_width(380.0).hint_text("path/repo"));
                if ui.button("Muat / Segarkan").clicked() {
                    self.refresh();
                }
            });
            ui.label(&self.status);
        });
        egui::SidePanel::left("changed")
            .default_width(280.0)
            .show(ctx, |ui| {
                ui.heading("Perubahan");
                if self.changed.is_empty() {
                    ui.label("Bersih — tidak ada perubahan.");
                }
                let mut clicked: Option<String> = None;
                for f in self.changed.clone() {
                    if ui.button(&f).clicked() {
                        clicked = Some(f);
                    }
                }
                if let Some(f) = clicked {
                    self.view_diff(&f);
                }
                ui.separator();
                ui.heading("Commit");
                ui.add(
                    egui::TextEdit::multiline(&mut self.commit_msg)
                        .desired_width(250.0)
                        .desired_rows(3)
                        .hint_text("pesan commit..."),
                );
                if ui.button("Commit semua perubahan").clicked() {
                    self.commit();
                }
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label("Branch:");
            ui.horizontal_wrapped(|ui| {
                for b in &self.branches {
                    ui.label(egui::RichText::new(b).monospace());
                }
            });
            ui.separator();
            ui.heading("Log terakhir");
            egui::ScrollArea::vertical().max_height(160.0).show(ui, |ui| {
                for line in &self.log {
                    ui.label(egui::RichText::new(line).monospace());
                }
            });
            ui.separator();
            ui.heading("Diff");
            egui::ScrollArea::vertical().show(ui, |ui| {
                if self.diff.is_empty() {
                    ui.label("Klik file di kiri untuk melihat diff-nya.");
                } else {
                    ui.label(egui::RichText::new(&self.diff).monospace());
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let repo = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| ".".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("git-gui [path-repo] — klien git lite (status/log/diff/commit). --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let app = GitApp::new(repo.clone());
        println!(
            "smoke: repo {} — {} berubah, {} log, {} branch",
            repo,
            app.changed.len(),
            app.log.len(),
            app.branches.len()
        );
        return;
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Git GUI",
        options,
        Box::new(move |_cc| Ok(Box::new(GitApp::new(repo.clone())))),
    );
}
