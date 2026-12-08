//! LAN Server — sajikan satu folder lewat HTTP di jaringan lokal.
//! Buka dari HP/browser lain di Wi-Fi yang sama, atau dari browser ini.
//! Contoh: lan-server ./berbagi --port 8000   lalu akses http://<IP-lokal>:8000
//! Hentikan dengan Ctrl+C. Jangan expose port ini ke internet publik.

use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use tools_shared::{args, flag_value};

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(if bytes[i] == b'+' { b' ' } else { bytes[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn local_ip() -> String {
    let sock = UdpSocket::bind("0.0.0.0:0");
    match sock {
        Ok(s) => match s.connect("8.8.8.8:80") {
            Ok(()) => s
                .local_addr()
                .map(|a| a.ip().to_string())
                .unwrap_or_else(|_| "127.0.0.1".into()),
            Err(_) => "127.0.0.1".into(),
        },
        Err(_) => "127.0.0.1".into(),
    }
}

fn mime(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css",
        "js" => "text/javascript",
        "json" => "application/json",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "txt" | "md" => "text/plain; charset=utf-8",
        "pdf" => "application/pdf",
        "mp3" => "audio/mpeg",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        _ => "application/octet-stream",
    }
}

/// Parse header Range: bytes=start-end | start- | -suffix. Kembalikan inklusif.
fn parse_range(hdr: &str, total: u64) -> Option<(u64, u64)> {
    if total == 0 {
        return None;
    }
    let spec = hdr.strip_prefix("bytes=")?.trim();
    let (start_s, end_s) = spec.split_once('-')?;
    let range = if start_s.is_empty() {
        let suffix: u64 = end_s.trim().parse().ok()?;
        if suffix == 0 {
            return None;
        }
        (total.saturating_sub(suffix), total - 1)
    } else {
        let start: u64 = start_s.trim().parse().ok()?;
        if start >= total {
            return None;
        }
        let end = if end_s.trim().is_empty() {
            total - 1
        } else {
            end_s.trim().parse().ok()?
        };
        (start, end.min(total - 1))
    };
    if range.0 > range.1 {
        return None;
    }
    Some(range)
}

fn handle(mut stream: TcpStream, root: &Path) {
    let mut buf = [0u8; 8192];
    let n = stream.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).into_owned();
    let first = req.lines().next().unwrap_or("");
    let method = first.split_whitespace().next().unwrap_or("GET");
    let range_header = req.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        if k.trim().eq_ignore_ascii_case("range") {
            Some(v.trim().to_string())
        } else {
            None
        }
    });
    let path_raw = first.split_whitespace().nth(1).unwrap_or("/");
    let path_clean = path_raw.split('?').next().unwrap_or("/");
    let decoded = percent_decode(path_clean);

    let root_canon = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let target = root_canon.join(decoded.trim_start_matches('/'));
    let target = match target.canonicalize() {
        Ok(c) if c.starts_with(&root_canon) => c,
        _ => {
            let _ = stream.write_all(
                b"HTTP/1.0 404 Not Found\r\nContent-Type: text/plain\r\n\r\nTidak ditemukan.",
            );
            return;
        }
    };

    if target.is_dir() {
        let mut items = String::new();
        if let Ok(rd) = fs::read_dir(&target) {
            let mut entries: Vec<_> = rd.flatten().collect();
            entries.sort_by_key(|e| e.file_name());
            for e in entries {
                let name = e.file_name().to_string_lossy().into_owned();
                let slash = if e.file_type().map(|f| f.is_dir()).unwrap_or(false) {
                    "/"
                } else {
                    ""
                };
                let mut rel = target
                    .strip_prefix(&root_canon)
                    .unwrap_or(Path::new(""))
                    .to_path_buf();
                rel.push(&name);
                let rel_str = rel.to_string_lossy().replace('\\', "/");
                items.push_str(&format!(
                    "<li><a href=\"/{}\">{}{}</a></li>",
                    html_escape(&rel_str),
                    html_escape(&rel_str),
                    html_escape(&format!(" {slash}"))
                ));
            }
        }
        let body = format!(
            "<!doctype html><meta charset=utf-8><title>Berbagi</title><h1>Berbagi</h1><ul>{items}</ul>"
        );
        if method == "HEAD" {
            let resp = format!(
                "HTTP/1.0 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        } else {
            let resp = format!(
                "HTTP/1.0 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    } else if target.is_file() {
        let total = fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
        let range = range_header
            .as_deref()
            .and_then(|h| parse_range(h, total));
        let (status, extra, start, len) = match range {
            Some((s, e)) => (
                "206 Partial Content",
                format!("Content-Range: bytes {s}-{e}/{total}\r\n"),
                s,
                e - s + 1,
            ),
            None => ("200 OK", String::new(), 0, total),
        };
        let header = format!(
            "HTTP/1.0 {status}\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\n{}\r\n",
            mime(&target),
            len,
            extra
        );
        let _ = stream.write_all(header.as_bytes());
        if method != "HEAD" {
            if let Ok(mut f) = fs::File::open(&target) {
                if start > 0 {
                    let _ = f.seek(SeekFrom::Start(start));
                }
                let mut limited = f.take(len);
                let _ = std::io::copy(&mut limited, &mut stream);
            }
        }
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("lan-server <folder> [--port 8000] — sajikan folder di LAN (Ctrl+C berhenti)");
        return;
    }
    let folder = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| ".".into());
    let root = PathBuf::from(folder);
    if !root.is_dir() {
        println!("Folder tidak ditemukan: {}", root.display());
        return;
    }
    let port: u16 = flag_value(&a, "--port")
        .and_then(|v| v.parse().ok())
        .unwrap_or(8000);
    let listener = match TcpListener::bind(("0.0.0.0", port)) {
        Ok(l) => l,
        Err(e) => {
            println!("Gagal bind port {port}: {e}");
            return;
        }
    };
    println!("Menyajikan {} di:", root.display());
    println!("  http://{}:{}   (dari perangkat lain di Wi-Fi sama)", local_ip(), port);
    println!("  http://127.0.0.1:{}   (dari komputer ini)", port);
    println!("Tekan Ctrl+C untuk berhenti.");
    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                let root = root.clone();
                std::thread::spawn(move || handle(s, &root));
            }
            Err(_) => continue,
        }
    }
}
