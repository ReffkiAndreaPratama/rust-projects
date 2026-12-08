//! RSS Reader GUI — daftar berita dari feed RSS/Atom dengan detail item.
//! Contoh: rss-reader-gui [url-feed]   (default BBC World)

use tools_shared::{args, http_get};

fn decode_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
}

fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    decode_entities(out.trim())
}

fn extract_between(text: &str, open: &str, close: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(open) {
        let after = &rest[start + open.len()..];
        let Some(end) = after.find(close) else { break };
        let inner = &after[..end];
        let cleaned = inner
            .strip_prefix("<![CDATA[")
            .and_then(|x| x.strip_suffix("]]>"))
            .unwrap_or(inner);
        out.push(cleaned.to_string());
        rest = &after[end + close.len()..];
    }
    out
}

fn first_text(block: &str, tags: &[&str]) -> String {
    for tag in tags {
        let open = format!("<{tag}>");
        let close = format!("</{tag}>");
        if let Some(v) = extract_between(block, &open, &close).into_iter().next() {
            let t = strip_tags(&v);
            if !t.is_empty() {
                return t;
            }
        }
        let open_attr = format!("<{tag} ");
        if let Some(start) = block.find(&open_attr) {
            if let Some(gt) = block[start..].find('>') {
                let after = &block[start + gt + 1..];
                if let Some(end) = after.find(&close) {
                    return strip_tags(&after[..end]);
                }
            }
        }
    }
    String::new()
}

#[derive(Clone)]
struct Item {
    title: String,
    date: String,
    link: String,
}

fn fetch(url: &str) -> Result<(String, Vec<Item>), String> {
    let text = http_get(url)?;
    let channel = extract_between(&text, "<title>", "</title>")
        .into_iter()
        .next()
        .map(|t| strip_tags(&t))
        .unwrap_or_default();
    let mut items: Vec<Item> = Vec::new();
    let blocks = extract_between(&text, "<item>", "</item>");
    let blocks = if blocks.is_empty() {
        extract_between(&text, "<entry>", "</entry>")
    } else {
        blocks
    };
    for b in &blocks {
        items.push(Item {
            title: first_text(b, &["title"]),
            date: first_text(b, &["pubDate", "published", "updated", "dc:date"]),
            link: first_text(b, &["link", "guid"]),
        });
    }
    Ok((channel, items))
}

struct RssApp {
    url: String,
    channel: String,
    items: Vec<Item>,
    selected: Option<usize>,
    status: String,
}

impl RssApp {
    fn load(&mut self) {
        match fetch(self.url.trim()) {
            Ok((channel, items)) => {
                self.channel = channel;
                self.items = items;
                self.selected = None;
                self.status = format!("{} item dimuat.", self.items.len());
            }
            Err(e) => self.status = format!("Gagal memuat feed: {e}"),
        }
    }
}

impl eframe::App for RssApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.url).desired_width(520.0));
                if ui.button("Muat feed").clicked() {
                    self.load();
                }
            });
            ui.label(&self.status);
        });
        egui::SidePanel::left("list").default_width(460.0).show(ctx, |ui| {
            if !self.channel.is_empty() {
                ui.heading(&self.channel);
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, item) in self.items.clone().iter().enumerate() {
                    let label = if item.date.is_empty() {
                        item.title.clone()
                    } else {
                        format!("{} — {}", item.date, item.title)
                    };
                    if ui.selectable_label(self.selected == Some(i), label).clicked() {
                        self.selected = Some(i);
                    }
                }
                if self.items.is_empty() {
                    ui.label("Belum ada item. Klik Muat feed.");
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.selected.and_then(|i| self.items.get(i)) {
                Some(item) => {
                    ui.heading(&item.title);
                    if !item.date.is_empty() {
                        ui.label(egui::RichText::new(&item.date).color(egui::Color32::GRAY));
                    }
                    if !item.link.is_empty() {
                        ui.label(egui::RichText::new(&item.link).color(egui::Color32::LIGHT_BLUE).underline());
                        if ui.button("Salin tautan").clicked() {
                            ctx.copy_text(item.link.clone());
                        }
                    }
                }
                None => {
                    ui.label("Pilih berita di daftar kiri untuk melihat detailnya.");
                }
            }
        });
    }
}

fn main() {
    let a = args();
    let url = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| "https://feeds.bbci.co.uk/news/world/rss.xml".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("rss-reader-gui [url-feed] — pembaca RSS GUI. --smoke untuk tes ambil feed.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match fetch(&url) {
            Ok((channel, items)) => {
                println!("smoke: feed '{channel}' — {} item", items.len());
                if let Some(first) = items.first() {
                    println!("  pertama: {}", first.title);
                }
            }
            Err(e) => println!("smoke: gagal fetch: {e}"),
        }
        return;
    }
    let mut app = RssApp {
        url,
        channel: String::new(),
        items: Vec::new(),
        selected: None,
        status: String::new(),
    };
    app.load();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "RSS Reader",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
