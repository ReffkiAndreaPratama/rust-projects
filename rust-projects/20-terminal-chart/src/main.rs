//! Terminal Chart — gambar grafik batang / garis ASCII dari angka atau CSV.
//! Contoh: terminal-chart 10 25 7 40 18
//!         terminal-chart --file data.csv --column harga --line

use std::fs;
use tools_shared::{args, bar, flag_value, has_flag, parse_csv};

fn load_values(a: &[String]) -> Vec<f64> {
    if let Some(file) = flag_value(a, "--file") {
        let Ok(text) = fs::read_to_string(&file) else {
            println!("Gagal membaca {file}");
            return vec![];
        };
        let rows = parse_csv(&text);
        if rows.is_empty() {
            return vec![];
        }
        let col_spec = flag_value(a, "--column").unwrap_or_else(|| "1".into());
        let ci = match col_spec.parse::<usize>() {
            Ok(i) if i >= 1 => i - 1,
            _ => rows[0]
                .iter()
                .position(|h| h.eq_ignore_ascii_case(&col_spec))
                .unwrap_or(0),
        };
        rows.iter()
            .filter_map(|r| r.get(ci).and_then(|v| v.trim().parse::<f64>().ok()))
            .collect()
    } else {
        a.iter()
            .filter(|w| !w.starts_with('-'))
            .filter_map(|w| w.parse::<f64>().ok())
            .collect()
    }
}

fn draw_bar(values: &[f64]) {
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let offset = min.min(0.0);
    let range = if max == offset { 1.0 } else { max - offset };
    for (i, v) in values.iter().enumerate() {
        println!(
            "{:>3}: {:>10}  {}",
            i + 1,
            v,
            bar(v - offset, range, 44)
        );
    }
}

fn draw_line(values: &[f64]) {
    let (w, h) = (64usize, 15usize);
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let range = if (max - min).abs() < f64::EPSILON { 1.0 } else { max - min };
    let mut grid = vec![vec![' '; w]; h];
    for (i, v) in values.iter().enumerate() {
        if values.len() < 2 {
            break;
        }
        let x = i * (w - 1) / (values.len() - 1);
        let y = ((v - min) / range * (h - 1) as f64).round() as usize;
        let row = h - 1 - y.min(h - 1);
        grid[row][x] = '*';
    }
    println!("  max {max}");
    for row in &grid {
        println!("  {}", row.iter().collect::<String>().trim_end());
    }
    println!("  min {min}");
    // sumbu-x sederhana
    println!("  {}", "-".repeat(w));
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn build_svg(values: &[f64]) -> String {
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max).max(1.0);
    let width = (values.len() * 72 + 80).max(320);
    let height = 360usize;
    let baseline = 300usize;
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">\n\
         <rect width=\"100%\" height=\"100%\" fill=\"#101418\"/>\n\
         <line x1=\"40\" y1=\"{baseline}\" x2=\"{}\" y2=\"{baseline}\" stroke=\"#888\" stroke-width=\"2\"/>\n",
        width - 20
    );
    for (i, v) in values.iter().enumerate() {
        let x = 50 + i * 72;
        let bar_h = (v / max * 240.0).round() as usize;
        let y = baseline.saturating_sub(bar_h);
        s.push_str(&format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"52\" height=\"{bar_h}\" fill=\"#4f8ff7\" rx=\"4\"/>\n\
             <text x=\"{}\" y=\"{}\" fill=\"#ffffff\" font-family=\"sans-serif\" font-size=\"13\" text-anchor=\"middle\">{}</text>\n\
             <text x=\"{}\" y=\"{}\" fill=\"#aaaaaa\" font-family=\"sans-serif\" font-size=\"12\" text-anchor=\"middle\">{}</text>\n",
            x + 26,
            y.saturating_sub(6),
            xml_escape(&v.to_string()),
            x + 26,
            baseline + 20,
            i + 1
        ));
    }
    s.push_str("</svg>\n");
    s
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("terminal-chart — grafik ASCII dari angka/CSV");
        println!("  terminal-chart 10 25 7 40      grafik batang dari argumen");
        println!("  terminal-chart --file data.csv --column <kolom|nomor> [--line]");
        println!("  --line                          pakai grafik garis");
        println!("  --sort-desc                     urutkan nilai terbesar dulu");
        println!("  --svg <path.svg>                simpan grafik batang sebagai SVG");
        return;
    }
    let mut values = load_values(&a);
    if values.is_empty() {
        println!("Tidak ada angka. Contoh: terminal-chart 10 25 7 40");
        return;
    }
    if has_flag(&a, "--sort-desc") {
        values.sort_by(|x, y| y.partial_cmp(x).unwrap_or(std::cmp::Ordering::Equal));
    }
    if let Some(path) = flag_value(&a, "--svg") {
        match fs::write(&path, build_svg(&values)) {
            Ok(()) => println!("Grafik SVG disimpan ke {path}."),
            Err(e) => println!("Gagal menulis {path}: {e}"),
        }
        return;
    }
    if let Some(title) = flag_value(&a, "--title") {
        println!("{title}\n");
    }
    if has_flag(&a, "--line") {
        draw_line(&values);
    } else {
        draw_bar(&values);
    }
}
