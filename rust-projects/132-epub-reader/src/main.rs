//! EPUB Reader GUI — buka file .epub (zip), daftar bab dari spine OPF,
//! tampilkan teks bab dengan ukuran font adjustable.
//! Contoh: epub-reader [buku.epub]

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use tools_shared::args;

#[derive(Clone)]
struct Chapter {
    title: String,
    text: String,
}

fn decode_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
}

fn strip_tags(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    let mut skip_depth = 0i32; // di dalam <script>/<style>
    let lower = html.to_ascii_lowercase();
    let bytes = html.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            // cek apakah tag script/style
            let rest = &lower[i..];
            if rest.starts_with("<script") {
                skip_depth += 1;
            } else if rest.starts_with("</script") {
                skip_depth = (skip_depth - 1).max(0);
            } else if rest.starts_with("<style") {
                skip_depth += 1;
            } else if rest.starts_with("</style") {
                skip_depth = (skip_depth - 1).max(0);
            }
            in_tag = true;
            // sisipkan pemisah paragraf untuk tag blok penutup/penanda
            if rest.starts_with("<br") || rest.starts_with("<p>") || rest.starts_with("<p ") {
                out.push('\n');
            }
            if rest.starts_with("</p>") || rest.starts_with("</div>") || rest.starts_with("</h") {
                out.push('\n');
            }
            i += 1;
            continue;
        }
        if bytes[i] == b'>' {
            in_tag = false;
            i += 1;
            continue;
        }
        if !in_tag && skip_depth == 0 {
            out.push(bytes[i] as char);
        }
        i += 1;
    }
    let decoded = decode_entities(&out);
    // normalisasi: baris kosong berlebih -> maks 1 baris kosong
    let mut lines: Vec<String> = Vec::new();
    let mut prev_empty = false;
    for line in decoded.lines() {
        let t = line.trim();
        if t.is_empty() {
            if !prev_empty {
                lines.push(String::new());
            }
            prev_empty = true;
        } else {
            lines.push(t.to_string());
            prev_empty = false;
        }
    }
    lines.join("\n").trim().to_string()
}

fn attr_value(tag: &str, name: &str) -> Option<String> {
    let pat = format!("{name}=\"");
    let start = tag.find(&pat)? + pat.len();
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].to_string())
}

fn zip_read(archive: &mut zip::ZipArchive<std::io::Cursor<Vec<u8>>>, name: &str) -> Option<String> {
    let mut f = archive.by_name(name).ok()?;
    let mut s = String::new();
    f.read_to_string(&mut s).ok()?;
    Some(s)
}

fn load_epub(path: &str) -> Result<Vec<Chapter>, String> {
    let bytes = fs::read(path).map_err(|e| format!("gagal membaca epub: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| format!("bukan zip/epub valid: {e}"))?;

    // 1) container.xml -> rootfile OPF
    let opf_path: Option<String> = zip_read(&mut archive, "META-INF/container.xml").and_then(|xml| {
        let start = xml.find("full-path=\"")? + "full-path=\"".len();
        let end = xml[start..].find('"')? + start;
        Some(xml[start..end].to_string())
    });
    let mut ordered_files: Vec<String> = Vec::new();
    if let Some(opf) = &opf_path {
        if let Some(opf_text) = zip_read(&mut archive, opf) {
            // manifest id -> href
            let mut manifest: HashMap<String, String> = HashMap::new();
            let mut rest = opf_text.as_str();
            while let Some(pos) = rest.find("<item ") {
                let after = &rest[pos..];
                let end = after.find('>').unwrap_or(after.len());
                let tag = &after[..end];
                if let (Some(id), Some(href)) = (attr_value(tag, "id"), attr_value(tag, "href")) {
                    manifest.insert(id, href);
                }
                rest = &after[end..];
            }
            // spine idref berurutan
            let mut rest = opf_text.as_str();
            while let Some(pos) = rest.find("<itemref") {
                let after = &rest[pos..];
                let end = after.find('>').unwrap_or(after.len());
                let tag = &after[..end];
                if let Some(idref) = attr_value(tag, "idref") {
                    if let Some(href) = manifest.get(&idref) {
                        let base_dir = opf.rsplit_once('/').map(|(d, _)| format!("{d}/")).unwrap_or_default();
                        ordered_files.push(format!("{base_dir}{href}"));
                    }
                }
                rest = &after[end..];
            }
        }
    }
    if ordered_files.is_empty() {
        // fallback: semua xhtml/html terurut nama
        let mut names: Vec<String> = Vec::new();
        for i in 0..archive.len() {
            if let Ok(f) = archive.by_index(i) {
                let name = f.name().to_string();
                if name.ends_with(".xhtml") || name.ends_with(".html") || name.ends_with(".htm") {
                    names.push(name);
                }
            }
        }
        names.sort();
        ordered_files = names;
    }

    let mut chapters: Vec<Chapter> = Vec::new();
    for (idx, file) in ordered_files.iter().enumerate() {
        let Some(html) = zip_read(&mut archive, file) else {
            continue;
        };
        let text = strip_tags(&html);
        if text.trim().is_empty() {
            continue;
        }
        let title = first_heading(&html)
            .unwrap_or_else(|| file.rsplit('/').next().unwrap_or("Bab").to_string());
        chapters.push(Chapter {
            title: format!("{} — {title}", idx + 1),
            text,
        });
    }
    if chapters.is_empty() {
        return Err("tidak ada bab yang bisa dibaca dari epub ini".into());
    }
    Ok(chapters)
}

fn first_heading(html: &str) -> Option<String> {
    for tag in ["<h1", "<h2", "<title"] {
        if let Some(start) = html.to_ascii_lowercase().find(tag) {
            let after = &html[start..];
            if let Some(gt) = after.find('>') {
                let rest = &after[gt + 1..];
                if let Some(lt) = rest.find('<') {
                    let t = strip_tags(&rest[..lt]);
                    if !t.is_empty() {
                        return Some(t);
                    }
                }
            }
        }
    }
    None
}

struct EpubApp {
    path: String,
    chapters: Vec<Chapter>,
    current: usize,
    font_size: f32,
    status: String,
}

impl EpubApp {
    fn load(&mut self) {
        match load_epub(&self.path) {
            Ok(chapters) => {
                self.status = format!("{} bab dimuat dari {}", chapters.len(), self.path);
                self.chapters = chapters;
                self.current = 0;
            }
            Err(e) => self.status = format!("Gagal memuat epub: {e}"),
        }
    }
}

impl eframe::App for EpubApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(420.0).hint_text("buku.epub"));
                if ui.button("Buka").clicked() {
                    self.load();
                }
                ui.label("Ukuran font:");
                ui.add(egui::Slider::new(&mut self.font_size, 12.0..=28.0));
            });
            ui.label(&self.status);
        });
        egui::SidePanel::left("chapters").default_width(260.0).show(ctx, |ui| {
            ui.heading("Bab");
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, ch) in self.chapters.clone().iter().enumerate() {
                    if ui.selectable_label(self.current == i, &ch.title).clicked() {
                        self.current = i;
                    }
                }
                if self.chapters.is_empty() {
                    ui.label("Belum ada buku dimuat.");
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(ch) = self.chapters.get(self.current) {
                ui.horizontal(|ui| {
                    if ui.button("◀ Bab sebelumnya").clicked() && self.current > 0 {
                        self.current -= 1;
                    }
                    if ui.button("Bab berikutnya ▶").clicked() && self.current + 1 < self.chapters.len() {
                        self.current += 1;
                    }
                    ui.label(format!("Bab {}/{}", self.current + 1, self.chapters.len()));
                });
                ui.heading(&ch.title);
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.label(egui::RichText::new(&ch.text).size(self.font_size));
                });
            } else {
                ui.label("Muat file .epub lewat kolom path di atas.");
            }
        });
    }
}

fn main() {
    let a = args();
    let path = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| "buku.epub".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("epub-reader [buku.epub] — pembaca EPUB GUI (bab dari spine OPF). --smoke untuk tes muat.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match load_epub(&path) {
            Ok(chapters) => {
                println!("smoke: {} bab dari {path}", chapters.len());
                if let Some(first) = chapters.first() {
                    println!("  pertama: {} ({} karakter)", first.title, first.text.len());
                }
            }
            Err(e) => println!("smoke: gagal memuat: {e}"),
        }
        return;
    }
    let mut app = EpubApp {
        path,
        chapters: Vec::new(),
        current: 0,
        font_size: 17.0,
        status: String::new(),
    };
    app.load();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "EPUB Reader",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
