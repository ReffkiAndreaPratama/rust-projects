//! RSS Reader v2 — ambil judul + tanggal berita dari feed RSS/Atom.
//! Mendukung HTTP dan HTTPS (via shared http_get / ureq).
//! Contoh: rss-reader https://feeds.example.com/berita.xml --limit 10
//!         rss-reader https://feeds.example.com/berita.xml --json

use tools_shared::{args, flag_value, has_flag, http_get, json_escape};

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

/// Ekstrak inner mentah (tanpa strip tag) di antara open..close.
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
        // atribut pada tag pembuka, mis. <title type="html">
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

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("rss-reader <url-feed> [--limit N] [--json] — judul & tanggal item feed (HTTP/HTTPS)");
        return;
    }
    let Some(url) = a.iter().find(|w| !w.starts_with('-')).cloned() else {
        println!("Sebutkan URL feed. Contoh: rss-reader https://example.com/feed.xml");
        return;
    };
    let limit: usize = flag_value(&a, "--limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(15);
    let json_mode = has_flag(&a, "--json");

    let text = match http_get(&url) {
        Ok(t) => t,
        Err(e) => {
            println!("Gagal mengambil feed: {e}");
            return;
        }
    };

    let channel = extract_between(&text, "<title>", "</title>")
        .into_iter()
        .next()
        .map(|t| strip_tags(&t))
        .unwrap_or_default();

    let mut entries: Vec<(String, String)> = Vec::new(); // (title, date)
    let items = extract_between(&text, "<item>", "</item>");
    if !items.is_empty() {
        for item in &items {
            let title = first_text(item, &["title"]);
            let date = first_text(item, &["pubDate", "published", "updated", "dc:date"]);
            entries.push((title, date));
        }
    } else {
        for entry in extract_between(&text, "<entry>", "</entry>") {
            let title = first_text(&entry, &["title"]);
            let date = first_text(&entry, &["published", "updated", "pubDate"]);
            entries.push((title, date));
        }
    }

    if entries.is_empty() {
        println!("Tidak ditemukan <item>/<entry> di feed ini.");
        return;
    }

    if json_mode {
        let objs: Vec<String> = entries
            .iter()
            .take(limit)
            .map(|(t, d)| {
                format!(
                    "{{\"title\":\"{}\",\"date\":\"{}\"}}",
                    json_escape(t),
                    json_escape(d)
                )
            })
            .collect();
        println!(
            "{{\"channel\":\"{}\",\"items\":[{}]}}",
            json_escape(&channel),
            objs.join(",")
        );
        return;
    }

    if !channel.is_empty() {
        println!("Feed: {channel}\n");
    }
    for (i, (title, date)) in entries.iter().take(limit).enumerate() {
        if date.is_empty() {
            println!("{:>2}. {}", i + 1, title);
        } else {
            println!("{:>2}. {} | {}", i + 1, date, title);
        }
    }
}
