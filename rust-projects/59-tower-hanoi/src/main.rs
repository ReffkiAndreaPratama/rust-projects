//! Tower of Hanoi — pindahkan menara cakram antar 3 pasak mengikuti aturan:
//! hanya cakram teratas yang boleh pindah, dan tidak boleh menaruh cakram
//! besar di atas yang kecil.
//! Contoh: tower-hanoi                    (main interaktif, 3 cakram)
//!         tower-hanoi --disks 4 --solve  (tampilkan solusi optimal)

use tools_shared::{args, flag_value, has_flag, prompt};

fn render(pegs: &[Vec<u8>; 3], n: usize) -> String {
    let field_w = (2 * n - 1).max(1);
    let mut s = String::new();
    for level in (0..n).rev() {
        for peg in pegs {
            let disk = peg.get(level).copied();
            let cell = match disk {
                Some(d) => {
                    let bar: String = "█".repeat((2 * d - 1) as usize);
                    let pad_total = field_w.saturating_sub(bar.chars().count());
                    let left = pad_total / 2;
                    format!("{}{}{}", " ".repeat(left), bar, " ".repeat(pad_total - left))
                }
                None => {
                    let mid = field_w / 2;
                    format!("{}│{}", " ".repeat(mid), " ".repeat(field_w - mid - 1))
                }
            };
            s.push_str(&format!("{cell}  "));
        }
        s.push('\n');
    }
    s.push_str("===  ===  ===\n  1     2     3\n");
    s
}

fn is_win(pegs: &[Vec<u8>; 3], n: usize) -> bool {
    pegs[2].len() == n
}

fn gen_moves(n: u8, from: usize, to: usize, aux: usize, out: &mut Vec<(usize, usize)>) {
    if n == 0 {
        return;
    }
    gen_moves(n - 1, from, aux, to, out);
    out.push((from, to));
    gen_moves(n - 1, aux, to, from, out);
}

fn apply(pegs: &mut [Vec<u8>; 3], from: usize, to: usize) -> Result<(), String> {
    if from == to {
        return Err("pasak asal dan tujuan sama".into());
    }
    let Some(disk) = pegs[from].last().copied() else {
        return Err("pasak asal kosong".into());
    };
    if let Some(top) = pegs[to].last() {
        if *top < disk {
            return Err("tidak boleh menaruh cakram besar di atas cakram kecil".into());
        }
    }
    pegs[from].pop();
    pegs[to].push(disk);
    Ok(())
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("tower-hanoi — pindahkan semua cakram ke pasak 3");
        println!("  --disks N   jumlah cakram (1-8, default 3)");
        println!("  --solve     tampilkan solusi optimal langkah demi langkah");
        println!("Format gerak: <dari> <ke>   contoh: 1 3");
        return;
    }
    let n: usize = flag_value(&a, "--disks")
        .and_then(|v| v.parse().ok())
        .unwrap_or(3)
        .clamp(1, 8);
    let mut pegs: [Vec<u8>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for d in (1..=n as u8).rev() {
        pegs[0].push(d);
    }

    if has_flag(&a, "--solve") {
        let mut moves: Vec<(usize, usize)> = Vec::new();
        gen_moves(n as u8, 0, 2, 1, &mut moves);
        println!("Solusi optimal {} cakram ({} langkah):", n, moves.len());
        print!("{}", render(&pegs, n));
        for (i, (from, to)) in moves.iter().enumerate() {
            let _ = apply(&mut pegs, *from, *to);
            println!("Langkah {}: {} -> {}", i + 1, from + 1, to + 1);
            print!("{}", render(&pegs, n));
        }
        println!("Selesai!");
        return;
    }

    let mut moves = 0usize;
    loop {
        print!("{}", render(&pegs, n));
        if is_win(&pegs, n) {
            println!("🎉 Menang dalam {moves} gerakan!");
            return;
        }
        let input = prompt(&format!("Gerakan {moves} — dari ke (1-3 1-3), q keluar: "));
        let input = input.trim().to_ascii_lowercase();
        if input == "q" || input == "quit" {
            println!("Keluar setelah {moves} gerakan.");
            return;
        }
        let parts: Vec<&str> = input.split_whitespace().collect();
        if parts.len() != 2 {
            println!("Format: <dari> <ke>, contoh: 1 3");
            continue;
        }
        let (Ok(from), Ok(to)) = (parts[0].parse::<usize>(), parts[1].parse::<usize>()) else {
            println!("Pasak harus angka 1-3.");
            continue;
        };
        if !(1..=3).contains(&from) || !(1..=3).contains(&to) {
            println!("Pasak harus 1-3.");
            continue;
        }
        match apply(&mut pegs, from - 1, to - 1) {
            Ok(()) => moves += 1,
            Err(e) => println!("Gerakan tidak sah: {e}"),
        }
    }
}
