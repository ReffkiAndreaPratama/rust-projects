//! Markdown Render — render Markdown subset ke terminal dengan warna ANSI.
//! Mendukung: heading, bold/italic, code block inline `code`, link,
//! list, blockquote, garis horizontal. Blok kode diberi garis tepi.
//! Contoh: markdown-render README.md
//!         cat catatan.md | markdown-render

use std::fs;
use std::io::Read;
use tools_shared::{args, has_flag};

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const ITALIC: &str = "\x1b[3m";
const DIM: &str = "\x1b[2m";
const CYAN: &str = "\x1b[36m";
const UNDERLINE: &str = "\x1b[4m";

/// Transformasi inline: **bold**, *italic*, `code`, [teks](url).
fn inline(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        // bold **
        if chars[i] == '*' && i + 1 < chars.len() && chars[i + 1] == '*' {
            let start = i + 2;
            let mut j = start;
            while j + 1 < chars.len() && !(chars[j] == '*' && chars[j + 1] == '*') {
                j += 1;
            }
            if j + 1 < chars.len() {
                let inner: String = chars[start..j].iter().collect();
                out.push_str(&format!("{BOLD}{inner}{RESET}"));
                i = j + 2;
                continue;
            }
        }
        // italic * atau _
        if chars[i] == '*' || chars[i] == '_' {
            let marker = chars[i];
            let start = i + 1;
            let mut j = start;
            while j < chars.len() && chars[j] != marker {
                j += 1;
            }
            if j < chars.len() && j > start {
                let inner: String = chars[start..j].iter().collect();
                out.push_str(&format!("{ITALIC}{inner}{RESET}"));
                i = j + 1;
                continue;
            }
        }
        // inline code `
        if chars[i] == '`' {
            let start = i + 1;
            let mut j = start;
            while j < chars.len() && chars[j] != '`' {
                j += 1;
            }
            if j < chars.len() {
                let inner: String = chars[start..j].iter().collect();
                out.push_str(&format!("{CYAN}{inner}{RESET}"));
                i = j + 1;
                continue;
            }
        }
        // link [teks](url)
        if chars[i] == '[' {
            if let Some(close_b) = (i + 1..chars.len()).find(|&k| chars[k] == ']') {
                if close_b + 1 < chars.len() && chars[close_b + 1] == '(' {
                    if let Some(close_p) = (close_b + 2..chars.len()).find(|&k| chars[k] == ')') {
                        let label: String = chars[i + 1..close_b].iter().collect();
                        let url: String = chars[close_b + 2..close_p].iter().collect();
                        out.push_str(&format!("{UNDERLINE}{label}{RESET} ({url})"));
                        i = close_p + 1;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn render(markdown: &str, out: &mut String) {
    let mut in_code = false;
    for raw_line in markdown.lines() {
        let line = raw_line;
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            out.push_str(&format!("{DIM}│{} \n{RESET}", if in_code { " mulai blok kode" } else { " akhir blok kode" }));
            continue;
        }
        if in_code {
            out.push_str(&format!("{DIM}│ {line}{RESET}\n"));
            continue;
        }
        let trimmed = line.trim_start();
        // heading
        let hashes = trimmed.chars().take_while(|&c| c == '#').count();
        if hashes >= 1 && hashes <= 6 && trimmed[hashes..].starts_with(' ') {
            let text = trimmed[hashes..].trim();
            out.push_str(&format!("{BOLD}{}{}{}{RESET}\n", "#".repeat(hashes), if hashes == 1 { " " } else { " " }, inline(text)));
            continue;
        }
        // horizontal rule
        let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
        if compact.len() >= 3 && compact.chars().all(|c| c == '-' || c == '*' || c == '_') {
            out.push_str(&"─".repeat(48));
            out.push('\n');
            continue;
        }
        // blockquote
        if let Some(rest) = trimmed.strip_prefix("> ") {
            out.push_str(&format!("{DIM}│ {}{RESET}\n", inline(rest)));
            continue;
        }
        // unordered list
        if let Some(rest) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            out.push_str(&format!("  • {}\n", inline(rest)));
            continue;
        }
        // ordered list (digit. )
        let indent_len = line.len() - trimmed.len();
        let mut digits = 0usize;
        for c in trimmed.chars() {
            if c.is_ascii_digit() {
                digits += 1;
            } else {
                break;
            }
        }
        if digits > 0 && trimmed[digits..].starts_with(". ") {
            out.push_str(&format!(
                "{}{}. {}\n",
                " ".repeat(indent_len),
                &trimmed[..digits],
                inline(trimmed[digits + 2..].trim_start())
            ));
            continue;
        }
        // tabel: ganti | dengan │
        if trimmed.starts_with('|') {
            out.push_str(&inline(&line.replace('|', "│")));
            out.push('\n');
            continue;
        }
        out.push_str(&inline(line));
        out.push('\n');
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("markdown-render [file.md] — render Markdown ke terminal (tanpa file = baca stdin)");
        return;
    }
    let text: String = match a.iter().find(|w| !w.starts_with('-')) {
        Some(file) => match fs::read_to_string(file) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("Gagal membaca {file}: {e}");
                return;
            }
        },
        None => {
            let mut buf = String::new();
            let _ = std::io::stdin().read_to_string(&mut buf);
            buf
        }
    };
    let mut out = String::new();
    render(&text, &mut out);
    print!("{out}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_bold_and_link() {
        let s = inline("halo **dunia** dan [rust](https://rust-lang.org)");
        assert!(s.contains("dunia"));
        assert!(s.contains("https://rust-lang.org"));
        assert!(s.contains(BOLD));
    }
}
