//! Podcast Player GUI — muat feed RSS podcast, daftar episode (judul dari
//! <item> + enclosure audio), unduh saat diputar lalu play via rodio.
//! Contoh: podcast-player-gui [--smoke]  (default feed contoh NPR Up First)

use std::io::Cursor;
use tools_shared::{args, flag_value, has_flag, http_get, http_get_bytes};

const DEFAULT_FEED: &str = "https://feeds.npr.org/510324/podcast.xml";

#[derive(Clone)]
struct Episode {
    title: String,
    url: String,
    date: String,
}

fn extract_between(s: &str, start_tag: &str, end_tag: &str) -> Option<String> {
    let start = s.find(start_tag)? + start_tag.len();
    let rest = &s[start..];
    let end = rest.find(end_tag)?;
    Some(decode_xml(rest[..end].trim()))
}

fn decode_xml(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("<![CDATA[", "")
        .replace("]]>", "")
}

fn extract_attr(tag: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(decode_xml(&rest[..end]))
}

fn parse_feed(xml: &str) -> Vec<Episode> {
    let mut out: Vec<Episode> = Vec::new();
    let mut rest = xml;
    while let Some(item_start) = rest.find("<item") {
        let after_open = &rest[item_start..];
        let Some(close) = after_open.find("</item>") else { break };
        let block = &after_open[..close];
        let title = extract_between(block, "<title>", "</title>").unwrap_or_default();
        let date = extract_between(block, "<pubDate>", "</pubDate>").unwrap_or_default();
        let url = block
            .find("<enclosure")
            .and_then(|i| {
                let tag_end = block[i..].find('>').map(|e| i + e).unwrap_or(block.len());
                extract_attr(&block[i..tag_end], "url")
            })
            .unwrap_or_default();
        if !url.is_empty() {
            out.push(Episode {
                title: if title.is_empty() { url.clone() } else { title },
                url,
                date,
            });
        }
        rest = &after_open[close + 7..];
    }
    out
}

fn simple_hash(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

struct PodcastApp {
    feed_url: String,
    episodes: Vec<Episode>,
    selected: Option<usize>,
    stream: Option<(rodio::OutputStream, rodio::OutputStreamHandle)>,
    sink: Option<rodio::Sink>,
    status: String,
}

impl PodcastApp {
    fn load_feed(&mut self) {
        match http_get(self.feed_url.trim()) {
            Ok(xml) => {
                self.episodes = parse_feed(&xml);
                self.selected = if self.episodes.is_empty() { None } else { Some(0) };
                self.status = format!("{} episode dimuat dari feed.", self.episodes.len());
            }
            Err(e) => self.status = format!("Gagal memuat feed: {e}"),
        }
    }
    fn play_selected(&mut self) {
        let Some(i) = self.selected else {
            self.status = "Pilih episode dulu.".into();
            return;
        };
        let Some(ep) = self.episodes.get(i).cloned() else { return };
        self.status = format!("Mengunduh audio: {} …", ep.title);
        let cache = std::env::temp_dir().join(format!("podcast-{}.audio", simple_hash(&ep.url)));
        let bytes = if cache.exists() {
            std::fs::read(&cache).unwrap_or_default()
        } else {
            match http_get_bytes(&ep.url) {
                Ok(b) => {
                    let _ = std::fs::write(&cache, &b);
                    b
                }
                Err(e) => {
                    self.status = format!("Gagal mengunduh audio: {e}");
                    return;
                }
            }
        };
        if self.stream.is_none() {
            self.stream = rodio::OutputStream::try_default().ok();
        }
        let Some((_, handle)) = &self.stream else {
            self.status = "Tidak ada perangkat audio.".into();
            return;
        };
        if self.sink.is_none() {
            match rodio::Sink::try_new(handle) {
                Ok(s) => self.sink = Some(s),
                Err(e) => {
                    self.status = format!("Audio tidak tersedia: {e}");
                    return;
                }
            }
        }
        match rodio::Decoder::new(Cursor::new(bytes)) {
            Ok(dec) => {
                if let Some(sink) = &self.sink {
                    sink.stop();
                    sink.append(dec);
                    self.status = format!("Memutar: {}", ep.title);
                }
            }
            Err(e) => self.status = format!("Format audio tidak bisa diputar: {e}"),
        }
    }
    fn stop(&mut self) {
        if let Some(sink) = &self.sink {
            sink.stop();
        }
        self.status = "Berhenti.".into();
    }
}

impl eframe::App for PodcastApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let _ = ctx;
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🎙️ Podcast Player");
                ui.add(egui::TextEdit::singleline(&mut self.feed_url).desired_width(480.0));
                if ui.button("📥 Muat feed").clicked() {
                    self.load_feed();
                }
                if ui.button("▶ Putar terpilih").clicked() {
                    self.play_selected();
                }
                if ui.button("⏹ Stop").clicked() {
                    self.stop();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, ep) in self.episodes.clone().iter().enumerate() {
                    let selected = self.selected == Some(i);
                    ui.horizontal(|ui| {
                        if ui.selectable_label(selected, &ep.title).clicked() {
                            self.selected = Some(i);
                        }
                        ui.label(egui::RichText::new(&ep.date).color(egui::Color32::GRAY));
                    });
                }
                if self.episodes.is_empty() {
                    ui.label("Klik Muat feed untuk mengambil daftar episode RSS.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let feed = flag_value(&a, "--feed")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| DEFAULT_FEED.into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("podcast-player-gui [feed.xml] — daftar episode RSS + putar enclosure audio. --smoke tes parse feed.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match http_get(&feed) {
            Ok(xml) => {
                let eps = parse_feed(&xml);
                println!("smoke: {} episode dari {feed}", eps.len());
                if let Some(first) = eps.first() {
                    println!("  pertama: {} ({})", first.title, first.date);
                    println!("  enclosure: {}", first.url);
                }
            }
            Err(e) => println!("smoke: gagal ambil feed: {e}"),
        }
        return;
    }
    let mut app = PodcastApp {
        feed_url: feed,
        episodes: Vec::new(),
        selected: None,
        stream: None,
        sink: None,
        status: String::new(),
    };
    app.load_feed();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1080.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Podcast Player", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sample_item() {
        let xml = "<rss><channel><item><title>Ep Sat &amp; Dua</title><pubDate>Mon, 01 Jan 2026 00:00:00 GMT</pubDate><enclosure url=\"https://x.test/a.mp3\" type=\"audio/mpeg\"/></item></channel></rss>";
        let eps = parse_feed(xml);
        assert_eq!(eps.len(), 1);
        assert!(eps[0].title.contains("Sat & Dua"));
        assert_eq!(eps[0].url, "https://x.test/a.mp3");
    }
}
