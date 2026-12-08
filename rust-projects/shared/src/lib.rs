//! Helper bersama untuk semua project di workspace ini. Std-only.

pub mod json;

use std::fs;
use std::hash::{Hash, Hasher};
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Semua argumen CLI tanpa nama program.
pub fn args() -> Vec<String> {
    std::env::args().skip(1).collect()
}

/// Nilai flag seperti `--since 2026-01-01` atau `--since=2026-01-01`.
pub fn flag_value(args: &[String], name: &str) -> Option<String> {
    for (i, a) in args.iter().enumerate() {
        if a == name {
            return args.get(i + 1).cloned();
        }
        if let Some(v) = a.strip_prefix(&format!("{name}=")) {
            return Some(v.to_string());
        }
    }
    None
}

pub fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

/// Ambil argumen posisi pertama yang bukan flag (dan bukan nilai flag sederhana).
pub fn first_positional(args: &[String]) -> Option<String> {
    let mut skip_next = false;
    for a in args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if a.starts_with("--") && !a.contains('=') {
            skip_next = true;
            continue;
        }
        if a.starts_with('-') {
            continue;
        }
        return Some(a.clone());
    }
    None
}

pub fn prompt(label: &str) -> String {
    print!("{label}");
    let _ = io::stdout().flush();
    let mut s = String::new();
    let _ = io::stdin().read_line(&mut s);
    s.trim().to_string()
}

// ---------------------------------------------------------------- RNG

/// RNG kecil (xorshift*) supaya project tetap std-only tanpa crate `rand`.
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }
    pub fn from_system() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x1234_5678_9ABC_DEF0);
        Rng::new(nanos ^ (std::process::id() as u64).wrapping_mul(0x2545_F491))
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        (self.next_u64() % n as u64) as usize
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

// ---------------------------------------------------------------- tanggal

pub fn days_since_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| (d.as_secs() / 86_400) as i64)
        .unwrap_or(0)
}

/// days-since-epoch -> (tahun, bulan, hari). Algoritma civil-from-days.
pub fn ymd_from_days(z_in: i64) -> (i64, u32, u32) {
    let z = z_in + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as i64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    if m <= 2 {
        y += 1;
    }
    (y, m, d)
}

/// (tahun, bulan, hari) -> days-since-epoch.
pub fn days_from_ymd(y_in: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y_in - 1 } else { y_in };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn parse_date(s: &str) -> Option<i64> {
    let mut parts = s.split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some(days_from_ymd(y, m, d))
}

pub fn today_string() -> String {
    let (y, m, d) = ymd_from_days(days_since_epoch());
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn today_days() -> i64 {
    days_since_epoch()
}

pub fn seconds_today() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() % 86_400)
        .unwrap_or(0)
}

// ---------------------------------------------------------------- file/path

pub fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut v = bytes as f64;
    let mut unit = "B";
    for u in ["KB", "MB", "GB", "TB"] {
        v /= 1024.0;
        unit = u;
        if v < 1024.0 {
            break;
        }
    }
    format!("{v:.1} {unit}")
}

pub fn extension_of(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

pub fn category_for(path: &Path) -> &'static str {
    match extension_of(path).as_str() {
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "svg" | "ico" | "heic" | "ppm" => {
            "Images"
        }
        "pdf" | "doc" | "docx" | "txt" | "md" | "xls" | "xlsx" | "ppt" | "pptx" | "csv"
        | "rtf" | "odt" | "epub" => "Docs",
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "opus" => "Audio",
        "mp4" | "mkv" | "avi" | "mov" | "webm" | "wmv" | "flv" | "m4v" => "Video",
        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "iso" => "Archives",
        "rs" | "py" | "js" | "ts" | "tsx" | "jsx" | "java" | "c" | "cpp" | "h" | "cs" | "go"
        | "json" | "toml" | "html" | "css" => "Code",
        _ => "Others",
    }
}

pub fn file_size(path: &Path) -> u64 {
    fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

pub fn walk_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    fn rec(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let p = entry.path();
            if entry.file_type().map(|f| f.is_dir()).unwrap_or(false) {
                rec(&p, out);
            } else {
                out.push(p);
            }
        }
    }
    if root.is_file() {
        out.push(root.to_path_buf());
    } else {
        rec(root, &mut out);
    }
    out.sort();
    out
}

pub fn hash_file(path: &Path) -> io::Result<u64> {
    use std::collections::hash_map::DefaultHasher;
    let mut f = fs::File::open(path)?;
    let mut h = DefaultHasher::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        buf[..n].hash(&mut h);
    }
    Ok(h.finish())
}

pub fn unique_path(dest: &Path) -> PathBuf {
    if !dest.exists() {
        return dest.to_path_buf();
    }
    let parent = dest.parent().unwrap_or_else(|| Path::new(""));
    let stem = dest
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".into());
    let ext = dest
        .extension()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    for i in 1.. {
        let c = if ext.is_empty() {
            parent.join(format!("{stem}_{i}"))
        } else {
            parent.join(format!("{stem}_{i}.{ext}"))
        };
        if !c.exists() {
            return c;
        }
    }
    unreachable!()
}

pub fn copy_recursive(src: &Path, dst: &Path) -> io::Result<usize> {
    let mut count = 0usize;
    fn rec(src: &Path, dst: &Path, count: &mut usize) -> io::Result<()> {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)?.flatten() {
            let p = entry.path();
            let t = dst.join(entry.file_name());
            if entry.file_type().map(|f| f.is_dir()).unwrap_or(false) {
                rec(&p, &t, count)?;
            } else {
                fs::copy(&p, &t)?;
                *count += 1;
            }
        }
        Ok(())
    }
    if src.is_file() {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(src, dst)?;
        return Ok(1);
    }
    rec(src, dst, &mut count)?;
    Ok(count)
}

// ---------------------------------------------------------------- storage teks

pub fn read_lines(path: &Path) -> Vec<String> {
    match fs::read_to_string(path) {
        Ok(text) => text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.to_string())
            .collect(),
        Err(_) => Vec::new(),
    }
}

pub fn write_lines(path: &Path, lines: &[String]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let mut text = lines.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    fs::write(path, text)
}

pub fn append_line(path: &Path, line: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(f, "{line}")
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

/// Batang horizontal proporsional, misal untuk grafik terminal.
pub fn bar(value: f64, max: f64, width: usize) -> String {
    if max <= 0.0 || value <= 0.0 {
        return String::new();
    }
    let n = ((value / max) * width as f64).round() as usize;
    "█".repeat(n.min(width))
}

// ---------------------------------------------------------------- CSV

pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_q = false;
    let mut it = text.chars().peekable();
    let mut has = false;
    while let Some(ch) = it.next() {
        has = true;
        if in_q {
            if ch == '"' {
                if it.peek() == Some(&'"') {
                    it.next();
                    field.push('"');
                } else {
                    in_q = false;
                }
            } else {
                field.push(ch);
            }
        } else {
            match ch {
                '"' if field.is_empty() => in_q = true,
                ',' => {
                    row.push(std::mem::take(&mut field));
                }
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                }
                '\r' => {}
                c => field.push(c),
            }
        }
    }
    if has && (!field.is_empty() || !row.is_empty()) {
        row.push(field);
        rows.push(row);
    }
    rows.retain(|r| !(r.len() == 1 && r[0].trim().is_empty()));
    rows
}

pub fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

// ---------------------------------------------------------------- HTTP (http polos via std, https via ureq/native-tls)

pub fn parse_http_url(url: &str) -> Result<(String, u16, String), String> {
    let rest = url
        .strip_prefix("http://")
        .ok_or_else(|| "URL harus diawali http:// atau https://".to_string())?;
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], rest[i..].to_string()),
        None => (rest, "/".to_string()),
    };
    if let Some((h, p)) = hostport.rsplit_once(':') {
        if let Ok(port) = p.parse::<u16>() {
            return Ok((h.to_string(), port, path));
        }
    }
    Ok((hostport.to_string(), 80, path))
}

fn split_http(raw: &[u8]) -> (String, Vec<u8>) {
    let needle = b"\r\n\r\n";
    if let Some(pos) = raw.windows(4).position(|w| w == needle) {
        (
            String::from_utf8_lossy(&raw[..pos]).into_owned(),
            raw[pos + 4..].to_vec(),
        )
    } else {
        (String::new(), raw.to_vec())
    }
}

pub fn http_request(url: &str, extra_headers: &str) -> Result<(String, Vec<u8>), String> {
    let (host, port, path) = parse_http_url(url)?;
    let mut stream = TcpStream::connect((host.as_str(), port))
        .map_err(|e| format!("gagal connect ke {host}:{port}: {e}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(20)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    let req = format!(
        "GET {path} HTTP/1.0\r\nHost: {host}\r\nUser-Agent: rust-projects/0.1\r\n{extra_headers}\r\n"
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| e.to_string())?;
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .map_err(|e| e.to_string())?;
    Ok(split_http(&raw))
}

fn https_request(url: &str, extra_headers: &str) -> Result<(String, Vec<u8>), String> {
    let mut req = ureq::get(url).timeout(Duration::from_secs(20));
    for line in extra_headers.lines() {
        if let Some((k, v)) = line.split_once(':') {
            req = req.set(k.trim(), v.trim());
        }
    }
    let resp = match req.call() {
        Ok(r) => r,
        Err(ureq::Error::Status(_, r)) => r,
        Err(e) => return Err(e.to_string()),
    };
    let status = resp.status();
    let mut header_lines = vec![format!("HTTP/1.1 {status}")];
    for name in resp.headers_names() {
        if let Some(v) = resp.header(&name) {
            header_lines.push(format!("{name}: {v}"));
        }
    }
    let mut body = Vec::new();
    resp.into_reader()
        .read_to_end(&mut body)
        .map_err(|e| e.to_string())?;
    header_lines.push(format!("Content-Length: {}", body.len()));
    Ok((header_lines.join("\r\n"), body))
}

pub fn http_get(url: &str) -> Result<String, String> {
    let (_, body) = if url.starts_with("https://") {
        https_request(url, "")?
    } else {
        http_request(url, "")?
    };
    Ok(String::from_utf8_lossy(&body).into_owned())
}

pub fn http_get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let (_, body) = if url.starts_with("https://") {
        https_request(url, "")?
    } else {
        http_request(url, "")?
    };
    Ok(body)
}

/// Ambil rentang byte inklusif. Mengembalikan (headers, body).
pub fn http_get_range(
    url: &str,
    start: u64,
    end: u64,
) -> Result<(String, Vec<u8>), String> {
    if url.starts_with("https://") {
        https_request(url, &format!("Range: bytes={start}-{end}"))
    } else {
        http_request(url, &format!("Range: bytes={start}-{end}\r\n"))
    }
}

pub fn http_status(url: &str) -> Result<(u16, u64), String> {
    let t0 = std::time::Instant::now();
    if url.starts_with("https://") {
        return match ureq::head(url).timeout(Duration::from_secs(10)).call() {
            Ok(r) => Ok((r.status(), t0.elapsed().as_millis() as u64)),
            Err(ureq::Error::Status(code, _)) if code != 405 && code != 501 => {
                Ok((code, t0.elapsed().as_millis() as u64))
            }
            Err(ureq::Error::Status(_, _)) => {
                // HEAD tidak didukung server — coba GET range kecil
                let (headers, _) = https_request(url, "Range: bytes=0-0")?;
                let code = headers
                    .lines()
                    .next()
                    .unwrap_or("")
                    .split_whitespace()
                    .nth(1)
                    .and_then(|s| s.parse::<u16>().ok())
                    .ok_or_else(|| format!("respons bukan HTTP: {headers}"))?;
                Ok((code, t0.elapsed().as_millis() as u64))
            }
            Err(e) => Err(e.to_string()),
        };
    }
    let (host, port, path) = parse_http_url(url)?;
    let mut stream = TcpStream::connect((host.as_str(), port))
        .map_err(|e| format!("gagal connect ke {host}:{port}: {e}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let req = format!(
        "HEAD {path} HTTP/1.0\r\nHost: {host}\r\nUser-Agent: rust-projects/0.1\r\n\r\n"
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| e.to_string())?;
    let mut buf = [0u8; 4096];
    let n = stream.read(&mut buf).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&buf[..n]).into_owned();
    let first = text.lines().next().unwrap_or("");
    let code: u16 = first
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| format!("respons bukan HTTP: {first}"))?;
    Ok((code, t0.elapsed().as_millis() as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_roundtrip() {
        for (y, m, d) in [(2026, 1, 1), (2024, 2, 29), (2000, 12, 31), (1970, 1, 1)] {
            let days = days_from_ymd(y, m, d);
            assert_eq!(ymd_from_days(days), (y, m as u32, d as u32));
        }
        assert_eq!(days_from_ymd(1970, 1, 1), 0);
        assert_eq!(parse_date("2026-12-08"), Some(days_from_ymd(2026, 12, 8)));
    }

    #[test]
    fn csv_quoted() {
        let rows = parse_csv("a,b\n\"halo, dunia\",2\n");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1][0], "halo, dunia");
        assert_eq!(rows[1][1], "2");
    }

    #[test]
    fn rng_deterministic() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        assert_eq!(a.next_u64(), b.next_u64());
        let mut v = vec![1, 2, 3, 4, 5];
        a.shuffle(&mut v);
        let mut sorted = v.clone();
        sorted.sort();
        assert_eq!(sorted, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn format_and_category() {
        assert_eq!(format_size(1536), "1.5 KB");
        assert_eq!(category_for(Path::new("x.JPG")), "Images");
        assert_eq!(category_for(Path::new("x.rs")), "Code");
    }
}
