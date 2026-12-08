//! README Generator — buat README.md dari struktur folder & deteksi stack.
//! Contoh: readme-generator ./project-ku --title "Project Ku" --write
//! Tanpa --write, hasilnya hanya dicetak (aman, tidak menimpa file).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use tools_shared::{args, extension_of, flag_value, has_flag, walk_files};

const SKIP_DIRS: [&str; 5] = ["target", "node_modules", ".git", "__pycache__", "dist"];

fn tree(dir: &Path, prefix: String, depth: usize, out: &mut String) {
    if depth > 3 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            !(name.starts_with('.') || SKIP_DIRS.contains(&name.as_ref()))
        })
        .collect();
    entries.sort();
    let len = entries.len();
    for (i, p) in entries.iter().enumerate() {
        let last = i + 1 == len;
        let connector = if last { "└── " } else { "├── " };
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        let suffix = if p.is_dir() { "/" } else { "" };
        out.push_str(&format!("{prefix}{connector}{name}{suffix}\n"));
        if p.is_dir() {
            tree(p, format!("{}{}", prefix, if last { "    " } else { "│   " }), depth + 1, out);
        }
    }
}

fn detect_stack(dir: &Path) -> Vec<&'static str> {
    let has = |n: &str| dir.join(n).exists();
    let mut v = Vec::new();
    if has("Cargo.toml") {
        v.push("Rust (Cargo)");
    }
    if has("package.json") {
        v.push("JavaScript/TypeScript (Node/npm)");
    }
    if has("pyproject.toml") || has("requirements.txt") || has("setup.py") {
        v.push("Python");
    }
    if has("go.mod") {
        v.push("Go");
    }
    if has("pom.xml") || has("build.gradle") {
        v.push("Java (Maven/Gradle)");
    }
    if has("docker-compose.yml") || has("docker-compose.yaml") {
        v.push("Docker Compose");
    }
    if has("Dockerfile") {
        v.push("Docker");
    }
    v
}

/// Parse sederhana Cargo.toml: (name, version, dependencies, bins).
fn cargo_info(dir: &Path) -> Option<(String, String, Vec<String>, Vec<String>)> {
    let text = fs::read_to_string(dir.join("Cargo.toml")).ok()?;
    let mut section = String::new();
    let mut name = String::new();
    let mut version = String::new();
    let mut deps: Vec<String> = Vec::new();
    let mut bins: Vec<String> = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            section = t.trim_matches(|c| c == '[' || c == ']').trim().to_string();
            continue;
        }
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = t.split_once('=') {
            let k = k.trim();
            let v = v.trim().trim_matches('"');
            match section.as_str() {
                "package" if k == "name" => name = v.to_string(),
                "package" if k == "version" => version = v.to_string(),
                "dependencies" => {
                    if k.chars().next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false) {
                        deps.push(k.to_string());
                    }
                }
                "bin" if k == "name" => bins.push(v.to_string()),
                _ => {}
            }
        }
    }
    if name.is_empty() {
        None
    } else {
        Some((name, version, deps, bins))
    }
}

fn run_hint(stack: &[&str], pkg_name: Option<&str>) -> String {
    if stack.iter().any(|s| s.starts_with("Rust")) {
        match pkg_name {
            Some(n) => format!("cargo run -p {n}"),
            None => "cargo run".to_string(),
        }
    } else if stack.iter().any(|s| s.contains("JavaScript")) {
        "npm install, lalu npm start".to_string()
    } else if stack.iter().any(|s| s.starts_with("Python")) {
        "python main.py (sesuaikan nama file entry-point)".to_string()
    } else if stack.iter().any(|s| s.starts_with("Go")) {
        "go run .".to_string()
    } else if stack.iter().any(|s| s.starts_with("Java")) {
        "mvn compile exec:java (sesuaikan konfigurasi project)".to_string()
    } else {
        "(sesuaikan dengan dokumentasi project ini)".to_string()
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("readme-generator [folder] [--title Nama] [--desc Teks] [--write] [--inject]");
        return;
    }
    let dir = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let title = flag_value(&a, "--title").unwrap_or_else(|| {
        dir.file_name()
            .map(|n| n.to_string_lossy().replace('-', " "))
            .unwrap_or_else(|| "Project".into())
    });
    let desc = flag_value(&a, "--desc")
        .unwrap_or_else(|| "Project ini digenerate dengan readme-generator. Lengkapi deskripsi ini dengan tujuan & fitur utama projectmu.".into());

    let mut tree_str = format!("{}/\n", dir.file_name().unwrap_or_default().to_string_lossy());
    tree(&dir, String::new(), 0, &mut tree_str);

    let mut ext_counts: HashMap<String, usize> = HashMap::new();
    for f in walk_files(&dir) {
        // lewati folder build
        if f.components().any(|c| SKIP_DIRS.iter().any(|d| c.as_os_str() == *d)) {
            continue;
        }
        let e = extension_of(&f);
        if !e.is_empty() {
            *ext_counts.entry(e).or_default() += 1;
        }
    }
    let mut exts: Vec<_> = ext_counts.iter().collect();
    exts.sort_by_key(|(_, n)| std::cmp::Reverse(**n));

    let stack = detect_stack(&dir);
    let stack_lines = if stack.is_empty() {
        "- (tidak terdeteksi otomatis — isi manual)".to_string()
    } else {
        stack.iter().map(|s| format!("- {s}")).collect::<Vec<_>>().join("\n")
    };
    let ext_lines = exts
        .iter()
        .take(10)
        .map(|(e, n)| format!("- `.{e}` — {n} file"))
        .collect::<Vec<_>>()
        .join("\n");

    let cargo_info = cargo_info(&dir);
    let pkg_section = match &cargo_info {
        Some((name, version, deps, bins)) => {
            let mut s = format!(
                "\n### Package Rust\n\n- Nama: `{name}`\n- Versi: `{version}`\n"
            );
            if !bins.is_empty() {
                s.push_str(&format!(
                    "- Binary: {}\n",
                    bins.iter().map(|b| format!("`{b}`")).collect::<Vec<_>>().join(", ")
                ));
            }
            if !deps.is_empty() {
                s.push_str("\nDependensi utama:\n");
                for d in deps.iter().take(20) {
                    s.push_str(&format!("- `{d}`\n"));
                }
            }
            s
        }
        None => String::new(),
    };

    let md = format!(
        "# {title}\n\n{desc}\n\n## Teknologi\n\n{stack_lines}\n{pkg_section}\n## Struktur\n\n```text\n{tree_str}```\n\n## Komposisi file\n\n{ext_lines}\n\n## Cara menjalankan\n\n```bash\n{}\n```\n\n## Lisensi\n\nMIT\n",
        run_hint(&stack, cargo_info.as_ref().map(|c| c.0.as_str()))
    );

    if has_flag(&a, "--inject") {
        let path = dir.join("README.md");
        let existing = fs::read_to_string(&path)
            .unwrap_or_else(|_| format!("# {title}\n"));
        let start_marker = "<!-- readme-generator:start -->";
        let end_marker = "<!-- readme-generator:end -->";
        let block = format!("{start_marker}\n{md}{end_marker}\n");
        let new_text = match (existing.find(start_marker), existing.find(end_marker)) {
            (Some(s), Some(e)) => {
                format!("{}{}{}", &existing[..s], block, &existing[e + end_marker.len()..])
            }
            _ => format!("{}\n\n{}", existing.trim_end(), block),
        };
        match fs::write(&path, new_text) {
            Ok(()) => println!("Blok generat disuntikkan ke {}", path.display()),
            Err(e) => println!("Gagal menulis README: {e}"),
        }
    } else if has_flag(&a, "--write") {
        let path = dir.join("README.md");
        match fs::write(&path, &md) {
            Ok(()) => println!("README ditulis ke {}", path.display()),
            Err(e) => println!("Gagal menulis README: {e}"),
        }
    } else {
        println!("{md}");
        eprintln!("(pratinjau — tambahkan --write untuk menyimpan ke README.md)");
    }
}
