//! Idle Game — "Warung Kopi": jual kopi, kumpulkan koin, upgrade otomatis.
//! State disimpan di `warung-save.txt` (gold|level|cups).
//! Perintah: Enter = tunggu semenit (mesin bekerja), jual, upgrade, save, q.
//! Contoh: idle-game          (main interaktif)
//!         idle-game --auto 30 (simulasi 30 langkah)

use std::fs;
use std::path::Path;
use tools_shared::{args, prompt, write_lines};

const FILE: &str = "warung-save.txt";

#[derive(Clone)]
struct State {
    gold: i64,
    level: u64, // level mesin seduh
    cups: u64,
    decor: u64, // level dekorasi (menaikkan harga jual)
    saved_at: u64, // unix detik terakhir disimpan (0 = baru)
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl State {
    fn price(&self) -> i64 {
        2_000 + (self.level as i64) * 750 + (self.decor as i64) * 250
    }
    fn passive_per_minute(&self) -> i64 {
        (self.level as i64) * 1_000
    }
    fn upgrade_cost(&self) -> i64 {
        10_000 * (self.level as i64 + 1)
    }
    fn decor_cost(&self) -> i64 {
        15_000 * (self.decor as i64 + 1)
    }
}

fn load() -> State {
    let mut state = match fs::read_to_string(FILE) {
        Ok(text) => {
            let p: Vec<&str> = text.trim().split('|').collect();
            if p.len() >= 3 {
                State {
                    gold: p[0].parse().unwrap_or(0),
                    level: p[1].parse().unwrap_or(1).max(1),
                    cups: p[2].parse().unwrap_or(0),
                    decor: p.get(3).and_then(|s| s.parse().ok()).unwrap_or(0),
                    saved_at: p.get(4).and_then(|s| s.parse().ok()).unwrap_or(0),
                }
            } else {
                State { gold: 0, level: 1, cups: 0, decor: 0, saved_at: 0 }
            }
        }
        Err(_) => State { gold: 0, level: 1, cups: 0, decor: 0, saved_at: 0 },
    };
    // penghasilan offline: maks 8 jam (480 menit)
    if state.saved_at > 0 {
        let now = now_secs();
        if now > state.saved_at {
            let mins = ((now - state.saved_at) / 60).min(480);
            if mins > 0 {
                let gain = state.passive_per_minute() * mins as i64;
                state.gold += gain;
                println!("Saat kamu pergi ({mins} menit), warung menghasilkan Rp{gain} secara offline.");
            }
        }
    }
    state
}

fn save(s: &State) {
    let mut s = s.clone();
    s.saved_at = now_secs();
    let _ = write_lines(
        Path::new(FILE),
        &[format!(
            "{}|{}|{}|{}|{}",
            s.gold, s.level, s.cups, s.decor, s.saved_at
        )],
    );
}

fn show(s: &State) {
    println!(
        "☕ Warung Kopi — Mesin lv{} | Dekor lv{} | Koin Rp{} | Terjual {} cangkir | Harga/cangkir Rp{} | Pasif/menit Rp{} | Upgrade mesin Rp{} | Dekor Rp{}",
        s.level,
        s.decor,
        s.gold,
        s.cups,
        s.price(),
        s.passive_per_minute(),
        s.upgrade_cost(),
        s.decor_cost()
    );
}

fn step(s: &mut State, cmd: &str) {
    match cmd {
        "" | "tunggu" | "tick" => {
            let gain = s.passive_per_minute();
            s.gold += gain;
            println!("Mesin bekerja semenit... +Rp{gain}");
        }
        "jual" | "sell" => {
            s.gold += s.price();
            s.cups += 1;
            println!("Terjual 1 cangkir seharga Rp{}!", s.price());
        }
        "upgrade" | "beli" => {
            let cost = s.upgrade_cost();
            if s.gold >= cost {
                s.gold -= cost;
                s.level += 1;
                println!("Mesin di-upgrade ke level {}!", s.level);
            } else {
                println!("Koin kurang: perlu Rp{cost}, punyamu Rp{}.", s.gold);
            }
        }
        "decor" | "dekorasi" => {
            let cost = s.decor_cost();
            if s.gold >= cost {
                s.gold -= cost;
                s.decor += 1;
                println!("Warung dipercantik! Dekorasi level {} — harga jual naik.", s.decor);
            } else {
                println!("Koin kurang untuk dekorasi: perlu Rp{cost}, punyamu Rp{}.", s.gold);
            }
        }
        "save" | "simpan" => {
            save(s);
            println!("Tersimpan.");
        }
        _ => println!("Perintah: Enter/jual/upgrade/save/q"),
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("idle-game — Warung Kopi. Perintah: Enter=tunggu, jual, upgrade, decor, save, q. --auto N simulasi. Penghasilan offline maks 8 jam.");
        return;
    }
    let mut s = load();
    if let Some(n) = a.windows(2).find(|w| w[0] == "--auto") {
        let n: usize = n[1].parse().unwrap_or(30);
        for _ in 0..n {
            step(&mut s, "jual");
            if s.gold >= s.upgrade_cost() {
                step(&mut s, "upgrade");
            }
            if s.gold >= s.decor_cost() {
                step(&mut s, "decor");
            }
            step(&mut s, "");
        }
        save(&s);
        show(&s);
        println!("(simulasi --auto {n} langkah selesai & tersimpan)");
        return;
    }
    println!("Selamat datang di Warung Kopimu! Enter = mesin bekerja semenit.");
    loop {
        show(&s);
        let cmd = prompt("aksi (Enter/jual/upgrade/decor/save/q): ").to_ascii_lowercase();
        if cmd == "q" || cmd == "quit" || cmd == "keluar" {
            save(&s);
            println!("Tersimpan. Sampai jumpa, bos warung!");
            return;
        }
        step(&mut s, &cmd);
        save(&s);
    }
}
