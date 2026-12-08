//! Bookmarks Manager GUI — impor bookmark HTML (format Netscape dari browser),
//! cari, tambah manual, salin URL. Contoh: bookmarks-manager-gui [bookmarks.html] [--smoke]

use std::path::Path;
use tools_shared::{args, flag_value, has_flag};

#[derive(Clone)]
struct Bookmark {
    title: String,
    url: String,
    folder: String,
}

fn decode_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
}

fn parse_bookmarks_html(html: &str) -> Vec<Bookmark> {
    let lower = html.to_ascii_lowercase();
    let mut out: Vec<Bookmark> = Vec::new();
    let mut current_folder = String::from("(root)");
    let mut i = 0usize;
    let bytes = lower.as_bytes();
    while i < bytes.len() {
        if lower[i..].starts_with("<h3") {
            if let Some(end) = html[i..].find('>') {
                let content_start = i + end + 1;
                if let Some(close) = lower[content_start..].find("</h3") {
                    let folder_html = &html[content_start..content_start + close];
                    let folder = decode_entities(folder_html.trim());
                    if !folder.is_empty() {
                        current_folder = folder;
                    }
                    i = content_start + close;
                    continue;
                }
            }
        }
        if lower[i..].starts_with("<a ") || lower[i..].starts_with("<a>") {
            // cari penutup tag pembuka
            let Some(open_end_rel) = html[i..].find('>') else { break };
            let tag_inner = &html[i..i + open_end_rel];
            let href = extract_attr(tag_inner, "href");
            let title_start = i + open_end_rel + 1;
            let title_end = lower[title_start..]
                .find("</a>")
                .map(|p| title_start + p)
                .unwrap_or(title_start);
            if let Some(url) = href {
                let title = decode_entities(html[title_start..title_end].trim());
                out.push(Bookmark {
                    title: if title.is_empty() { url.clone() } else { title },
                    url,
                    folder: current_folder.clone(),
                });
            }
            i = title_end;
            continue;
        }
        i += 1;
    }
    out
}

fn extract_attr(tag: &str, attr: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let pos = lower.find(&format!("{attr}="))?;
    let rest = &tag[pos + attr.len() + 1..];
    let rest = rest.trim_start();
    let mut chars = rest.chars();
    let first = chars.next()?;
    if first == '"' || first == '\'' {
        let end = rest[1..].find(first)?;
        Some(decode_entities(&rest[1..1 + end]))
    } else {
        let end = rest.find(|c: char| c.is_whitespace() || c == '>').unwrap_or(rest.len());
        Some(decode_entities(&rest[..end]))
    }
}

struct BookmarksApp {
    path: String,
    bookmarks: Vec<Bookmark>,
    search: String,
    selected: Option<usize>,
    form_title: String,
    form_url: String,
    form_folder: String,
    status: String,
}

impl BookmarksApp {
    fn load_file(&mut self) {
        match std::fs::read_to_string(self.path.trim()) {
            Ok(html) => {
                self.bookmarks = parse_bookmarks_html(&html);
                self.status = format!("{} bookmark dimuat dari {}", self.bookmarks.len(), self.path.trim());
            }
            Err(e) => self.status = format!("Gagal membaca {}: {e}", self.path.trim()),
        }
    }
}

impl eframe::App for BookmarksApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🔖 Bookmarks");
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(320.0).hint_text("bookmarks.html"));
                if ui.button("Impor HTML").clicked() {
                    self.load_file();
                }
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(200.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.form_title).desired_width(200.0).hint_text("Judul"));
                ui.add(egui::TextEdit::singleline(&mut self.form_url).desired_width(320.0).hint_text("https://…"));
                ui.add(egui::TextEdit::singleline(&mut self.form_folder).desired_width(140.0).hint_text("Folder"));
                if ui.button("➕ Tambah").clicked() {
                    if self.form_url.trim().is_empty() {
                        self.status = "URL wajib diisi.".into();
                    } else {
                        self.bookmarks.push(Bookmark {
                            title: if self.form_title.trim().is_empty() {
                                self.form_url.trim().to_string()
                            } else {
                                self.form_title.trim().to_string()
                            },
                            url: self.form_url.trim().to_string(),
                            folder: if self.form_folder.trim().is_empty() {
                                "(root)".into()
                            } else {
                                self.form_folder.trim().to_string()
                            },
                        });
                        self.status = "Bookmark ditambahkan (di memori).".into();
                    }
                }
                if ui.button("📋 Salin URL terpilih").clicked() {
                    if let Some(i) = self.selected {
                        if let Some(b) = self.bookmarks.get(i) {
                            ctx.copy_text(b.url.clone());
                            self.status = "URL disalin.".into();
                        }
                    }
                }
                if ui.button("🗑 Hapus terpilih").clicked() {
                    if let Some(i) = self.selected {
                        if i < self.bookmarks.len() {
                            self.bookmarks.remove(i);
                            self.selected = None;
                            self.status = "Bookmark dihapus (di memori).".into();
                        }
                    }
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let needle = self.search.to_ascii_lowercase();
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("bookmarks").striped(true).show(ui, |ui| {
                    for h in ["Judul", "URL", "Folder"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for (i, b) in self.bookmarks.clone().iter().enumerate() {
                        if !needle.is_empty()
                            && !b.title.to_ascii_lowercase().contains(&needle)
                            && !b.url.to_ascii_lowercase().contains(&needle)
                            && !b.folder.to_ascii_lowercase().contains(&needle)
                        {
                            continue;
                        }
                        let selected = self.selected == Some(i);
                        if ui.selectable_label(selected, &b.title).clicked() {
                            self.selected = Some(i);
                        }
                        let mut url = b.url.clone();
                        if url.chars().count() > 80 {
                            url = format!("{}…", url.chars().take(80).collect::<String>());
                        }
                        ui.label(egui::RichText::new(url).monospace().color(egui::Color32::LIGHT_BLUE));
                        ui.label(&b.folder);
                        ui.end_row();
                    }
                });
                if self.bookmarks.is_empty() {
                    ui.label("Belum ada bookmark. Impor file HTML dari browser (export bookmarks) atau tambah manual.");
                }
            });
        });
    }
}

const SAMPLE_HTML: &str = "<DL><p>\n<DT><H3>Kerja</H3>\n<DL><p>\n<DT><A HREF=\"https://example.com/repo\" ADD_DATE=\"1\">Repo Contoh</A>\n<DT><A HREF=\"https://rust-lang.org\">Rust</A>\n</DL><p>\n<DT><H3>Pribadi</H3>\n<DL><p>\n<DT><A HREF='https://news.test/berita?id=1&amp;x=2'>Berita &amp; Kabar</A>\n</DL><p>\n</DL>";

fn main() {
    let a = args();
    let path = flag_value(&a, "--file")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "bookmarks.html".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("bookmarks-manager-gui [bookmarks.html] — impor & kelola bookmark browser. --smoke tes parser.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let parsed = parse_bookmarks_html(SAMPLE_HTML);
        println!("smoke: {} bookmark dari HTML contoh", parsed.len());
        for b in &parsed {
            println!("  [{}] {} -> {}", b.folder, b.title, b.url);
        }
        return;
    }
    let mut app = BookmarksApp {
        path: path.clone(),
        bookmarks: Vec::new(),
        search: String::new(),
        selected: None,
        form_title: String::new(),
        form_url: String::new(),
        form_folder: String::new(),
        status: String::new(),
    };
    if Path::new(&path).exists() {
        app.load_file();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1120.0, 700.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Bookmarks Manager", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_folders_and_entities() {
        let v = parse_bookmarks_html(SAMPLE_HTML);
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].folder, "Kerja");
        assert_eq!(v[2].folder, "Pribadi");
        assert!(v[2].url.contains("&x=2"));
        assert!(v[2].title.contains('&'));
    }
}
