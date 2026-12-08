//! Web Crawler GUI — jelajahi tautan dalam satu situs (same-origin),
//! daftar halaman yang ditemukan. Batasi jumlah halaman agar sopan.
//! Contoh: web-crawler-gui [https://example.com] [--smoke]

use std::collections::{HashSet, VecDeque};
use tools_shared::{args, flag_value, has_flag, http_get};

fn origin_of(url: &str) -> String {
    let trimmed = url.trim();
    match trimmed.find("://") {
        Some(pos) => {
            let after = &trimmed[pos + 3..];
            match after.find('/') {
                Some(slash) => trimmed[..pos + 3 + slash].to_string(),
                None => trimmed.to_string(),
            }
        }
        None => trimmed.to_string(),
    }
}

fn extract_hrefs(html: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let bytes = html.as_bytes();
    let mut i = 0usize;
    while i + 5 < bytes.len() {
        if html[i..i + 5].eq_ignore_ascii_case("href=") {
            let mut j = i + 5;
            while j < bytes.len() && (html.as_bytes()[j] == b' ' || html.as_bytes()[j] == b'\t') {
                j += 1;
            }
            if j < bytes.len() && (bytes[j] == b'"' || bytes[j] == b'\'') {
                let quote = bytes[j];
                let start = j + 1;
                let mut end = start;
                while end < bytes.len() && bytes[end] != quote {
                    end += 1;
                }
                if end > start {
                    out.push(html[start..end].to_string());
                }
                i = end;
            }
        }
        i += 1;
    }
    out
}

fn resolve_link(base: &str, href: &str) -> Option<String> {
    let href = href.trim();
    if href.is_empty() || href.starts_with('#') || href.starts_with("mailto:") || href.starts_with("tel:") || href.starts_with("javascript:") {
        return None;
    }
    if let Some(stripped) = href.strip_prefix("//") {
        let scheme = base.split("://").next().unwrap_or("https");
        return Some(format!("{scheme}://{stripped}"));
    }
    if href.starts_with("http://") || href.starts_with("https://") {
        return Some(href.to_string());
    }
    let origin = origin_of(base);
    if let Some(rest) = href.strip_prefix('/') {
        return Some(format!("{origin}/{rest}"));
    }
    // relatif terhadap direktori base
    let no_fragment = base.split('#').next().unwrap_or(base);
    let dir = match no_fragment.rfind('/') {
        Some(pos) => &no_fragment[..pos + 1],
        None => return None,
    };
    Some(format!("{dir}{href}"))
}

fn clean_url(url: &str) -> String {
    let mut u = url.split('#').next().unwrap_or(url).to_string();
    if u.ends_with('/') && u.split('/').count() > 3 {
        u.pop();
    }
    u
}

#[derive(Clone)]
struct PageResult {
    url: String,
    links_found: usize,
    ok: bool,
    note: String,
}

fn crawl(start: &str, max_pages: usize) -> Vec<PageResult> {
    let start = clean_url(start.trim());
    let origin = origin_of(&start);
    let mut queue: VecDeque<String> = VecDeque::new();
    let mut seen: HashSet<String> = HashSet::new();
    queue.push_back(start.clone());
    seen.insert(start);
    let mut results: Vec<PageResult> = Vec::new();
    while let Some(url) = queue.pop_front() {
        if results.len() >= max_pages.max(1) {
            break;
        }
        match http_get(&url) {
            Ok(html) => {
                let hrefs = extract_hrefs(&html);
                let mut internal = 0usize;
                for href in &hrefs {
                    if let Some(resolved) = resolve_link(&url, href) {
                        let resolved = clean_url(&resolved);
                        if origin_of(&resolved) == origin && !seen.contains(&resolved) {
                            seen.insert(resolved.clone());
                            queue.push_back(resolved);
                            internal += 1;
                        }
                    }
                }
                results.push(PageResult {
                    url: url.clone(),
                    links_found: hrefs.len(),
                    ok: true,
                    note: format!("{} tautan internal baru diantrekan", internal),
                });
            }
            Err(e) => results.push(PageResult {
                url: url.clone(),
                links_found: 0,
                ok: false,
                note: format!("gagal ambil: {}", e.chars().take(120).collect::<String>()),
            }),
        }
    }
    results
}

struct CrawlerApp {
    start_url: String,
    max_pages: String,
    results: Vec<PageResult>,
    status: String,
}

impl CrawlerApp {
    fn run_crawl(&mut self) {
        let max: usize = self.max_pages.trim().parse().unwrap_or(10).clamp(1, 100);
        self.results = crawl(&self.start_url, max);
        let ok = self.results.iter().filter(|r| r.ok).count();
        self.status = format!("{} halaman dicoba, {ok} berhasil.", self.results.len());
    }
}

impl eframe::App for CrawlerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🕷️ Web Crawler");
                ui.add(egui::TextEdit::singleline(&mut self.start_url).desired_width(420.0).hint_text("https://example.com"));
                ui.label("Maks halaman:");
                ui.add(egui::TextEdit::singleline(&mut self.max_pages).desired_width(60.0));
                if ui.button("🕷️ Mulai crawl").clicked() {
                    self.run_crawl();
                }
            });
            ui.label(&self.status);
            ui.label("Hanya tautan satu domain (same-origin) yang diikuti. Hormati robots & batasi jumlah halaman.");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("pages").striped(true).show(ui, |ui| {
                    for h in ["Status", "URL", "Tautan di halaman", "Catatan"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for r in self.results.clone() {
                        let (label, col) = if r.ok { ("OK", egui::Color32::GREEN) } else { ("GAGAL", egui::Color32::RED) };
                        ui.label(egui::RichText::new(label).color(col).strong());
                        ui.label(egui::RichText::new(r.url).monospace());
                        ui.label(r.links_found.to_string());
                        ui.label(&r.note);
                        ui.end_row();
                    }
                });
                if self.results.is_empty() {
                    ui.label("Belum ada hasil crawl.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let start = flag_value(&a, "--url")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "https://example.com".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("web-crawler-gui [url] — crawl same-origin terbatas. --smoke [url] tes crawl kecil.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let results = crawl(&start, 3);
        println!("smoke: {} halaman dari {start}", results.len());
        for r in results.iter().take(4) {
            println!("  {} {} ({} tautan) {}", if r.ok { "OK" } else { "GAGAL" }, r.url, r.links_found, r.note);
        }
        return;
    }
    let app = CrawlerApp {
        start_url: start,
        max_pages: "10".into(),
        results: Vec::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1080.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Web Crawler", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hrefs_and_resolve() {
        let html = "<a href=\"/tentang\">T</a> <a href='https://x.test/a'>X</a>";
        assert_eq!(extract_hrefs(html).len(), 2);
        assert_eq!(
            resolve_link("https://ex.com/dir/halaman", "lain").unwrap(),
            "https://ex.com/dir/lain"
        );
        assert_eq!(origin_of("https://ex.com/dir/halaman"), "https://ex.com");
    }
}
