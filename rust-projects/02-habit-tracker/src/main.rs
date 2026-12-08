//! Habit Tracker v2 — kebiasaan + target mingguan, streak, statistik 30 hari.
//! Data: `habits.txt` (format baru: nama|target-per-minggu|tanggal,...
//! format lama nama|tanggal,... tetap bisa dibaca, target default 7).
//! Contoh: habit-tracker add "Lari pagi" --target 4

use std::collections::HashSet;
use std::path::Path;
use tools_shared::{
    args, days_since_epoch, parse_date, read_lines, today_string, write_lines, ymd_from_days,
};

const FILE: &str = "habits.txt";

struct Habit {
    name: String,
    target: usize, // target centang per minggu
    dates: Vec<i64>,
}

fn load() -> Vec<Habit> {
    read_lines(Path::new(FILE))
        .iter()
        .filter_map(|l| {
            let p: Vec<&str> = l.split('|').collect();
            match p.len() {
                1 => Some(Habit { name: p[0].into(), target: 7, dates: vec![] }),
                2 => Some(Habit {
                    name: p[0].into(),
                    target: 7,
                    dates: p[1].split(',').filter_map(parse_date).collect(),
                }),
                _ => Some(Habit {
                    name: p[0].into(),
                    target: p[1].parse().unwrap_or(7),
                    dates: p[2].split(',').filter_map(parse_date).collect(),
                }),
            }
        })
        .collect()
}

fn fmt_date(days: i64) -> String {
    let (y, m, d) = ymd_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn save(habits: &[Habit]) {
    let lines: Vec<String> = habits
        .iter()
        .map(|h| {
            let ds: Vec<String> = h.dates.iter().map(|&d| fmt_date(d)).collect();
            format!("{}|{}|{}", h.name, h.target, ds.join(","))
        })
        .collect();
    write_lines(Path::new(FILE), &lines).expect("gagal menyimpan habits.txt");
}

fn sorted_unique(dates: &[i64]) -> Vec<i64> {
    let mut v: Vec<i64> = dates.iter().copied().collect::<HashSet<_>>().into_iter().collect();
    v.sort_unstable();
    v
}

fn current_streak(dates: &[i64]) -> usize {
    let set: HashSet<i64> = dates.iter().copied().collect();
    let today = days_since_epoch();
    let mut day = if set.contains(&today) {
        today
    } else if set.contains(&(today - 1)) {
        today - 1
    } else {
        return 0;
    };
    let mut n = 0;
    while set.contains(&day) {
        n += 1;
        day -= 1;
    }
    n
}

fn best_streak(dates: &[i64]) -> usize {
    let v = sorted_unique(dates);
    let mut best = 0usize;
    let mut run = 0usize;
    let mut prev: Option<i64> = None;
    for d in v {
        run = if prev == Some(d - 1) { run + 1 } else { 1 };
        best = best.max(run);
        prev = Some(d);
    }
    best
}

fn last_week_marks(dates: &[i64]) -> String {
    let set: HashSet<i64> = dates.iter().copied().collect();
    let today = days_since_epoch();
    (0..7)
        .map(|i| if set.contains(&(today - 6 + i)) { "●" } else { "○" })
        .collect()
}

fn checks_this_week(dates: &[i64]) -> usize {
    let today = days_since_epoch();
    // minggu mulai Senin: offset weekday (epoch 1970-01-01 = Kamis)
    let weekday = (today + 3).rem_euclid(7); // 0=Senin .. 6=Minggu
    let monday = today - weekday;
    dates.iter().filter(|&&d| d >= monday && d <= today).count()
}

fn last30_count(dates: &[i64]) -> usize {
    let today = days_since_epoch();
    dates.iter().filter(|&&d| d > today - 30 && d <= today).count()
}

fn main() {
    let a = args();
    let mut habits = load();
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("list");
    // nama = semua kata setelah perintah, tanpa flag --target <n>
    let mut target: usize = 7;
    let mut name_words: Vec<String> = Vec::new();
    let mut skip = false;
    for w in &a[1.min(a.len())..] {
        if skip {
            skip = false;
            continue;
        }
        if w == "--target" {
            skip = true;
            continue;
        }
        if let Some(v) = w.strip_prefix("--target=") {
            target = v.parse().unwrap_or(7);
            continue;
        }
        if !w.starts_with('-') {
            name_words.push(w.clone());
        }
    }
    if let Some(i) = a.iter().position(|w| w == "--target") {
        if let Some(v) = a.get(i + 1).and_then(|s| s.parse().ok()) {
            target = v;
        }
    }
    let name = name_words.join(" ").trim().to_string();
    let today = days_since_epoch();

    match cmd {
        "--help" | "-h" | "help" => {
            println!("habit-tracker — lacak kebiasaan baikmu");
            println!("  habit-tracker add <nama> [--target N]  tambah (target centang/minggu, default 7)");
            println!("  habit-tracker check <nama>               centang hari ini");
            println!("  habit-tracker uncheck <nama>             batalkan centang hari ini");
            println!("  habit-tracker list                       streak + progres minggu ini");
            println!("  habit-tracker stats                      statistik lengkap");
            println!("  habit-tracker remove <nama>              hapus kebiasaan");
        }
        "add" => {
            if name.is_empty() {
                println!("Contoh: habit-tracker add \"Baca buku\" --target 5");
                return;
            }
            if habits.iter().any(|h| h.name == name) {
                println!("\"{name}\" sudah ada.");
                return;
            }
            habits.push(Habit { name: name.clone(), target: target.max(1), dates: vec![] });
            save(&habits);
            println!("Kebiasaan \"{name}\" ditambahkan (target {target}x/minggu).");
        }
        "check" | "uncheck" => {
            match habits.iter_mut().find(|h| h.name == name) {
                Some(h) => {
                    if cmd == "check" {
                        if h.dates.contains(&today) {
                            println!("\"{name}\" sudah dicentang hari ini.");
                        } else {
                            h.dates.push(today);
                            h.dates = sorted_unique(&h.dates);
                            println!("Mantap! \"{name}\" dicentang untuk hari ini.");
                        }
                    } else {
                        h.dates.retain(|&d| d != today);
                        println!("Centang hari ini untuk \"{name}\" dibatalkan.");
                    }
                    save(&habits);
                }
                None => println!("Kebiasaan \"{name}\" tidak ditemukan. Tambah dulu dengan add."),
            }
        }
        "remove" => {
            let before = habits.len();
            habits.retain(|h| h.name != name);
            save(&habits);
            println!(
                "{}",
                if habits.len() < before {
                    format!("\"{name}\" dihapus.")
                } else {
                    format!("\"{name}\" tidak ditemukan.")
                }
            );
        }
        "stats" => {
            if habits.is_empty() {
                println!("Belum ada kebiasaan.");
                return;
            }
            let today_str = today_string();
            println!("Statistik per {today_str}:");
            for h in &habits {
                let l30 = last30_count(&h.dates);
                println!(
                    "  {:<22} total {:>4}x | streak {} hari (terbaik {}) | 30 hari terakhir {}% | minggu ini {}/{}",
                    h.name,
                    h.dates.len(),
                    current_streak(&h.dates),
                    best_streak(&h.dates),
                    (l30 as f64 / 30.0 * 100.0) as usize,
                    checks_this_week(&h.dates),
                    h.target
                );
            }
        }
        "list" => {
            if habits.is_empty() {
                println!("Belum ada kebiasaan. Tambah dengan: habit-tracker add \"<nama>\"");
                return;
            }
            habits.sort_by_key(|h| std::cmp::Reverse(current_streak(&h.dates)));
            println!("Kebiasaanmu (streak hari berturut-turut):");
            for h in &habits {
                let wk = checks_this_week(&h.dates);
                let goal = if wk >= h.target { " 🎯" } else { "" };
                println!(
                    "  {:<22} streak {:>3} hari | minggu ini {}/{}x{} | {}",
                    h.name,
                    current_streak(&h.dates),
                    wk,
                    h.target,
                    goal,
                    last_week_marks(&h.dates)
                );
            }
        }
        other => println!("Perintah tak dikenal: {other} (coba --help)"),
    }
}
