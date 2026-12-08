//! Git Stats — statistik repo git lokal (commit per author, file paling
//! sering diubah, aktivitas terakhir) via perintah `git` bawaan.
//! Contoh: git-stats [path-repo]

use std::collections::HashMap;
use std::path::Path;
use std::process::Command;
use tools_shared::{args, flag_value};

fn git(repo: &Path, argv: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .args(argv)
        .current_dir(repo)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("git-stats [path-repo] — statistik repo git (branch, author, file tersering diubah, log terakhir)");
        return;
    }
    let repo = flag_value(&a, "--repo")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| ".".into());
    let repo_path = Path::new(&repo);

    let Some(branch) = git(repo_path, &["rev-parse", "--abbrev-ref", "HEAD"]) else {
        println!("'{repo}' bukan git repo (atau git tidak terinstall/error).");
        return;
    };
    let total = git(repo_path, &["rev-list", "--all", "--count"])
        .unwrap_or_default()
        .trim()
        .to_string();
    println!("Repo: {}", repo_path.display());
    println!("  Branch aktif : {}", branch.trim());
    println!("  Total commit : {total} (semua branch)");

    println!("\nCommit per author:");
    if let Some(shortlog) = git(repo_path, &["shortlog", "-sn", "--all"]) {
        for line in shortlog.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let mut parts = line.splitn(2, '\t');
            let count = parts.next().unwrap_or("").trim();
            let name = parts.next().unwrap_or("").trim();
            println!("  {count:>5}  {name}");
        }
    }

    println!("\nFile paling sering diubah:");
    if let Some(names) = git(
        repo_path,
        &["log", "--pretty=format:", "--name-only", "--all"],
    ) {
        let mut freq: HashMap<String, usize> = HashMap::new();
        for f in names.lines().filter(|l| !l.trim().is_empty()) {
            *freq.entry(f.trim().to_string()).or_default() += 1;
        }
        let mut v: Vec<_> = freq.iter().collect();
        v.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
        for (f, n) in v.iter().take(10) {
            println!("  x{n:<4} {f}");
        }
    }

    println!("\nCommit terakhir:");
    if let Some(log) = git(
        repo_path,
        &["log", "-5", "--pretty=format:%h|%ad|%an|%s", "--date=short"],
    ) {
        for line in log.lines() {
            println!("  {line}");
        }
    }
}
