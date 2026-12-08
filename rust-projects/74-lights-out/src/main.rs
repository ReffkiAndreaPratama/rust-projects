//! Lights Out — matikan semua lampu 5x5. Menekan sel membalik sel itu
//! dan tetangga atas/bawah/kiri/kanannya. Termasuk solver Gaussian elimination.
//! Contoh: lights-out
//!         lights-out --seed 4 --auto   (demo: generate lalu selesaikan otomatis)

use tools_shared::{args, flag_value, has_flag, prompt, Rng};

const N: usize = 25;

fn idx(x: usize, y: usize) -> usize {
    y * 5 + x
}

fn press(grid: &mut [bool; N], x: usize, y: usize) {
    let cells = [
        (x, y),
        (x.wrapping_sub(1), y),
        (x + 1, y),
        (x, y.wrapping_sub(1)),
        (x, y + 1),
    ];
    for (cx, cy) in cells {
        if cx < 5 && cy < 5 {
            let i = idx(cx, cy);
            grid[i] = !grid[i];
        }
    }
}

fn render(grid: &[bool; N]) -> String {
    let mut s = String::from("    1 2 3 4 5\n");
    for y in 0..5 {
        s.push_str(&format!("{}:  ", y + 1));
        for x in 0..5 {
            s.push(if grid[idx(x, y)] { '●' } else { '○' });
            s.push(' ');
        }
        s.push('\n');
    }
    s
}

/// Selesaikan dengan eliminasi Gaussian GF(2): A x = b di mana b = keadaan awal
/// (lampu menyala butuh jumlah tekanan ganjil di sekitarnya).
fn solve(grid: &[bool; N]) -> Option<Vec<bool>> {
    // matriks 25 persamaan; tiap baris: mask 25 variabel (u32) + rhs di bit 25
    let mut rows: [u32; N] = [0; N];
    for y in 0..5 {
        for x in 0..5 {
            let r = idx(x, y);
            let mut mask: u32 = 0;
            for (cx, cy) in [
                (x, y),
                (x.wrapping_sub(1), y),
                (x + 1, y),
                (x, y.wrapping_sub(1)),
                (x, y + 1),
            ] {
                if cx < 5 && cy < 5 {
                    mask |= 1u32 << idx(cx, cy);
                }
            }
            if grid[r] {
                mask |= 1u32 << 25;
            }
            rows[r] = mask;
        }
    }
    // eliminasi menuju row echelon, pilih variabel bebas = false
    let mut where_col: [Option<usize>; N] = [None; N];
    let mut row = 0usize;
    for col in 0..N {
        let sel = (row..N).find(|&r| (rows[r] >> col) & 1 == 1);
        let Some(sel) = sel else { continue };
        rows.swap(sel, row);
        where_col[col] = Some(row);
        for r in 0..N {
            if r != row && (rows[r] >> col) & 1 == 1 {
                rows[r] ^= rows[row];
            }
        }
        row += 1;
    }
    // konsistensi: baris tanpa variabel tapi rhs 1 -> tak ada solusi
    for r in 0..N {
        if rows[r] & ((1u32 << N) - 1) == 0 && (rows[r] >> N) & 1 == 1 {
            return None;
        }
    }
    let mut sol = vec![false; N];
    for col in 0..N {
        if let Some(r) = where_col[col] {
            sol[col] = (rows[r] >> N) & 1 == 1;
        }
    }
    Some(sol)
}

fn generate(rng: &mut Rng, presses: usize) -> [bool; N] {
    let mut grid = [false; N];
    for _ in 0..presses {
        press(&mut grid, rng.below(5), rng.below(5));
    }
    grid
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("lights-out — matikan semua lampu 5x5 (tekan x y, contoh: 3 2)");
        println!("  --seed N     puzzle deterministik");
        println!("  --presses N  jumlah tekanan acak saat generate (default 8)");
        println!("  --auto       demo: generate lalu selesaikan dengan solver GF(2)");
        return;
    }
    let mut rng = match flag_value(&a, "--seed").and_then(|v| v.parse::<u64>().ok()) {
        Some(s) => Rng::new(s),
        None => Rng::from_system(),
    };
    let presses_n: usize = flag_value(&a, "--presses")
        .and_then(|v| v.parse().ok())
        .unwrap_or(8)
        .clamp(1, 60);
    let mut grid = generate(&mut rng, presses_n);

    if has_flag(&a, "--auto") {
        println!("Puzzle awal:");
        print!("{}", render(&grid));
        match solve(&grid) {
            Some(sol) => {
                let presses: Vec<(usize, usize)> = sol
                    .iter()
                    .enumerate()
                    .filter(|(_, &on)| on)
                    .map(|(i, _)| (i % 5 + 1, i / 5 + 1))
                    .collect();
                println!("Solusi solver ({} tekanan): {:?}", presses.len(), presses);
                for &(x, y) in &presses {
                    press(&mut grid, x - 1, y - 1);
                }
                print!("{}", render(&grid));
                println!(
                    "{}",
                    if grid.iter().all(|&c| !c) {
                        "Semua lampu mati. Selesai!"
                    } else {
                        "Solver gagal (seharusnya tidak terjadi untuk puzzle hasil generate)."
                    }
                );
            }
            None => println!("Tidak ada solusi."),
        }
        return;
    }

    let mut moves = 0usize;
    loop {
        print!("{}", render(&grid));
        if grid.iter().all(|&c| !c) {
            println!("🎉 Semua lampu mati dalam {moves} tekanan!");
            return;
        }
        let input = prompt("tekan x y (1-5), q keluar: ");
        let input = input.trim().to_ascii_lowercase();
        if input == "q" || input == "quit" {
            println!("Keluar setelah {moves} tekanan.");
            return;
        }
        let parts: Vec<&str> = input.split_whitespace().collect();
        if parts.len() != 2 {
            println!("Format: <x> <y>, contoh: 3 2");
            continue;
        }
        let (Ok(x), Ok(y)) = (parts[0].parse::<usize>(), parts[1].parse::<usize>()) else {
            println!("Koordinat harus angka 1-5.");
            continue;
        };
        if !(1..=5).contains(&x) || !(1..=5).contains(&y) {
            println!("Koordinat harus antara 1 dan 5.");
            continue;
        }
        press(&mut grid, x - 1, y - 1);
        moves += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solver_solves_generated() {
        let mut rng = Rng::new(7);
        let grid = generate(&mut rng, 10);
        let sol = solve(&grid).expect("puzzle hasil generate selalu bisa diselesaikan");
        let mut g = grid;
        for (i, &on) in sol.iter().enumerate() {
            if on {
                press(&mut g, i % 5, i / 5);
            }
        }
        assert!(g.iter().all(|&c| !c));
    }
}
