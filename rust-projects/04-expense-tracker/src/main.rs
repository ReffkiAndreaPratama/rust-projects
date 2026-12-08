//! Expense Tracker v2 — catat uang keluar/masuk, budget per kategori,
//! pencarian, hapus transaksi, dan export CSV.
//! Contoh: expense-tracker add 15000 Makanan "Nasi padang"
//!         expense-tracker budget Makanan 1000000
//!         expense-tracker report

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use tools_shared::{
    append_line, args, bar, csv_escape, flag_value, read_lines, today_string, write_lines,
};

const FILE: &str = "expenses.txt";
const BUDGET_FILE: &str = "budgets.txt";

#[derive(Clone)]
struct Entry {
    date: String,
    kind: String, // "out" | "in"
    amount: i64,
    category: String,
    note: String,
}

fn load() -> Vec<Entry> {
    read_lines(Path::new(FILE))
        .iter()
        .filter_map(|l| {
            let p: Vec<&str> = l.splitn(5, '|').collect();
            if p.len() < 5 {
                return None;
            }
            Some(Entry {
                date: p[0].into(),
                kind: p[1].into(),
                amount: p[2].parse().ok()?,
                category: p[3].into(),
                note: p[4].into(),
            })
        })
        .collect()
}

fn save(entries: &[Entry]) {
    let lines: Vec<String> = entries
        .iter()
        .map(|e| format!("{}|{}|{}|{}|{}", e.date, e.kind, e.amount, e.category, e.note))
        .collect();
    write_lines(Path::new(FILE), &lines).expect("gagal menyimpan expenses.txt");
}

fn load_budgets() -> HashMap<String, i64> {
    read_lines(Path::new(BUDGET_FILE))
        .iter()
        .filter_map(|l| {
            let (cat, amt) = l.split_once('|')?;
            Some((cat.trim().to_string(), amt.trim().parse().ok()?))
        })
        .collect()
}

fn rupiah(n: i64) -> String {
    let sign = if n < 0 { "-" } else { "" };
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    format!("Rp{sign}{out}")
}

fn parse_amount(s: &str) -> Option<i64> {
    s.replace('.', "").replace(',', "").parse().ok()
}

fn main() {
    let a = args();
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("report");
    match cmd {
        "--help" | "-h" | "help" => {
            println!("expense-tracker — pencatat keuangan pribadi");
            println!("  expense-tracker add <jumlah> <kategori> [catatan]     uang keluar");
            println!("  expense-tracker income <jumlah> <kategori> [catatan]  uang masuk");
            println!("  expense-tracker list [--limit N]                      transaksi terakhir (dengan nomor #)");
            println!("  expense-tracker delete <#nomor>                       hapus transaksi");
            println!("  expense-tracker search <kata>                         cari di kategori/catatan");
            println!("  expense-tracker budget <kategori> <jumlah>            atur budget bulanan");
            println!("  expense-tracker budget                                lihat budget");
            println!("  expense-tracker report [--month YYYY-MM]              laporan bulan + cek budget");
            println!("  expense-tracker export <file.csv>                     export semua ke CSV");
        }
        "add" | "income" => {
            let Some(amount) = a.get(1).and_then(|s| parse_amount(s)) else {
                println!("Jumlah tidak valid. Contoh: expense-tracker add 15000 Makanan \"Nasi\"");
                return;
            };
            let category = a.get(2).cloned().unwrap_or_else(|| "Lainnya".into());
            let note = a[3.min(a.len())..].join(" ");
            let kind = if cmd == "income" { "in" } else { "out" };
            let line = format!("{}|{kind}|{amount}|{category}|{note}", today_string());
            append_line(Path::new(FILE), &line).expect("gagal menyimpan");
            println!("Tercatat: {} {} ({})", if kind == "in" { "masuk" } else { "keluar" }, rupiah(amount), category);
        }
        "list" => {
            let entries = load();
            let limit: usize = flag_value(&a, "--limit")
                .and_then(|v| v.parse().ok())
                .unwrap_or(10);
            for (i, e) in entries.iter().enumerate().rev().take(limit) {
                let sign = if e.kind == "in" { "+" } else { "-" };
                println!("#{:<4} {} {}{}  {:<14} {}", i + 1, e.date, sign, rupiah(e.amount), e.category, e.note);
            }
            if entries.is_empty() {
                println!("Belum ada transaksi.");
            }
        }
        "delete" | "remove" => {
            let Some(n) = a.get(1).and_then(|s| s.parse::<usize>().ok()) else {
                println!("Sebutkan nomor #: expense-tracker delete 3");
                return;
            };
            let mut entries = load();
            if n == 0 || n > entries.len() {
                println!("Tidak ada transaksi nomor #{n}.");
                return;
            }
            let removed = entries.remove(n - 1);
            save(&entries);
            println!("Dihapus: {} {} ({})", removed.date, rupiah(removed.amount), removed.category);
        }
        "search" => {
            let kw = a[1..].join(" ").to_lowercase();
            let entries = load();
            let mut found = 0;
            for (i, e) in entries.iter().enumerate() {
                if e.category.to_lowercase().contains(&kw)
                    || e.note.to_lowercase().contains(&kw)
                {
                    println!("#{:<4} {} {} {}", i + 1, e.date, rupiah(e.amount), e.note);
                    found += 1;
                }
            }
            println!("{found} transaksi cocok.");
        }
        "budget" => {
            if a.len() >= 3 {
                let Some(amount) = parse_amount(&a[2]) else {
                    println!("Jumlah budget tidak valid.");
                    return;
                };
                let mut budgets = load_budgets();
                budgets.insert(a[1].clone(), amount);
                let lines: Vec<String> =
                    budgets.iter().map(|(c, v)| format!("{c}|{v}")).collect();
                write_lines(Path::new(BUDGET_FILE), &lines).expect("gagal menyimpan budget");
                println!("Budget {} ditetapkan Rp{amount}/bulan.", a[1]);
            } else {
                let budgets = load_budgets();
                if budgets.is_empty() {
                    println!("Belum ada budget. Atur dengan: expense-tracker budget <kategori> <jumlah>");
                }
                for (cat, amt) in &budgets {
                    println!("  {:<16} {}", cat, rupiah(*amt));
                }
            }
        }
        "export" => {
            let Some(out) = a.get(1) else {
                println!("Contoh: expense-tracker export semua.csv");
                return;
            };
            let entries = load();
            let mut text = String::from("tanggal,tipe,jumlah,kategori,catatan\n");
            for e in &entries {
                text.push_str(&format!(
                    "{},{},{},{},{}\n",
                    e.date,
                    e.kind,
                    e.amount,
                    csv_escape(&e.category),
                    csv_escape(&e.note)
                ));
            }
            match fs::write(out, text) {
                Ok(()) => println!("{} transaksi diekspor ke {out}.", entries.len()),
                Err(e) => println!("Gagal menulis {out}: {e}"),
            }
        }
        "report" => {
            let today = today_string();
            let month = flag_value(&a, "--month").unwrap_or_else(|| today[..7].to_string());
            let entries: Vec<Entry> = load().into_iter().filter(|e| e.date.starts_with(&month)).collect();
            let total_in: i64 = entries.iter().filter(|e| e.kind == "in").map(|e| e.amount).sum();
            let total_out: i64 = entries.iter().filter(|e| e.kind == "out").map(|e| e.amount).sum();
            let budgets = load_budgets();
            let mut per_cat: HashMap<String, i64> = HashMap::new();
            let mut out_per_cat: HashMap<String, i64> = HashMap::new();
            for e in &entries {
                let v = per_cat.entry(e.category.clone()).or_insert(0);
                *v += if e.kind == "in" { e.amount } else { -e.amount };
                if e.kind == "out" {
                    *out_per_cat.entry(e.category.clone()).or_insert(0) += e.amount;
                }
            }
            let max = per_cat.values().map(|v| v.unsigned_abs()).max().unwrap_or(1) as f64;
            println!("Laporan {month} ({} transaksi)", entries.len());
            println!("  Masuk : {}", rupiah(total_in));
            println!("  Keluar: {}", rupiah(total_out));
            println!("  Saldo : {}", rupiah(total_in - total_out));
            println!();
            let mut cats: Vec<_> = per_cat.iter().collect();
            cats.sort_by_key(|(_, v)| std::cmp::Reverse(v.unsigned_abs()));
            for (cat, v) in cats {
                let budget_note = match budgets.get(cat) {
                    Some(b) => {
                        let spent = out_per_cat.get(cat).copied().unwrap_or(0);
                        if spent > *b {
                            format!("  ⚠ OVER BUDGET (Rp{}/{} terpakai)", spent, b)
                        } else {
                            format!("  (budget Rp{b}, sisa Rp{})", b - spent)
                        }
                    }
                    None => String::new(),
                };
                println!(
                    "  {:<16} {:>14}  {}{}",
                    cat,
                    rupiah(*v),
                    bar(v.unsigned_abs() as f64, max, 24),
                    budget_note
                );
            }
        }
        other => println!("Perintah tak dikenal: {other} (coba --help)"),
    }
}
