//! Sudoku — solver backtracking & generator puzzle.
//! Contoh: sudoku-solver solve 53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79
//!         sudoku-solver generate --seed 3 --remove 40 --solution
//!         sudoku-solver            (contoh puzzle bawaan)

use tools_shared::{args, flag_value, has_flag, Rng};

const DEFAULT_PUZZLE: &str =
    "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";

type Grid = [u8; 81];

fn parse_grid(s: &str) -> Option<Grid> {
    let mut g = [0u8; 81];
    let mut n = 0;
    for c in s.chars() {
        if c.is_whitespace() {
            continue;
        }
        if n >= 81 {
            return None;
        }
        g[n] = match c {
            '1'..='9' => c as u8 - b'0',
            '.' | '0' | '_' => 0,
            _ => return None,
        };
        n += 1;
    }
    if n == 81 {
        Some(g)
    } else {
        None
    }
}

fn can_place(g: &Grid, idx: usize, val: u8) -> bool {
    let (x, y) = (idx % 9, idx / 9);
    for i in 0..9 {
        if g[y * 9 + i] == val || g[i * 9 + x] == val {
            return false;
        }
    }
    let (bx, by) = (x / 3 * 3, y / 3 * 3);
    for dy in 0..3 {
        for dx in 0..3 {
            if g[(by + dy) * 9 + (bx + dx)] == val {
                return false;
            }
        }
    }
    true
}

fn givens_valid(g: &Grid) -> bool {
    for i in 0..81 {
        if g[i] != 0 {
            let v = g[i];
            // kosongkan sementara untuk memeriksa duplikat
            let mut copy = *g;
            copy[i] = 0;
            if !can_place(&copy, i, v) {
                return false;
            }
        }
    }
    true
}

fn solve(g: &mut Grid) -> bool {
    let Some(idx) = g.iter().position(|&v| v == 0) else {
        return true;
    };
    for val in 1..=9u8 {
        if can_place(g, idx, val) {
            g[idx] = val;
            if solve(g) {
                return true;
            }
            g[idx] = 0;
        }
    }
    false
}

fn fill_random(g: &mut Grid, rng: &mut Rng) -> bool {
    let Some(idx) = g.iter().position(|&v| v == 0) else {
        return true;
    };
    let mut nums: Vec<u8> = (1..=9).collect();
    rng.shuffle(&mut nums);
    for val in nums {
        if can_place(g, idx, val) {
            g[idx] = val;
            if fill_random(g, rng) {
                return true;
            }
            g[idx] = 0;
        }
    }
    false
}

fn print_grid(g: &Grid) {
    for y in 0..9 {
        let mut line = String::new();
        for x in 0..9 {
            let v = g[y * 9 + x];
            line.push(if v == 0 { '.' } else { (b'0' + v) as char });
            if x % 3 == 2 && x != 8 {
                line.push('|');
            }
        }
        println!("{line}");
        if y % 3 == 2 && y != 8 {
            println!("------+-------+------");
        }
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("sudoku-solver — pecahkan & generate Sudoku 9x9");
        println!("  sudoku-solver solve [81-karakter: angka/./0]   (tanpa puzzle = contoh bawaan)");
        println!("  sudoku-solver generate [--seed N] [--remove N] [--solution]");
        return;
    }
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("solve");

    if cmd == "generate" {
        let mut rng = match flag_value(&a, "--seed").and_then(|v| v.parse::<u64>().ok()) {
            Some(s) => Rng::new(s),
            None => Rng::from_system(),
        };
        let remove: usize = flag_value(&a, "--remove")
            .and_then(|v| v.parse().ok())
            .unwrap_or(40)
            .clamp(0, 81);
        let mut solved = [0u8; 81];
        fill_random(&mut solved, &mut rng);
        let mut puzzle = solved;
        let mut indices: Vec<usize> = (0..81).collect();
        rng.shuffle(&mut indices);
        for &i in indices.iter().take(remove) {
            puzzle[i] = 0;
        }
        println!("Puzzle ({remove} sel kosong — mungkin punya banyak solusi sah):");
        print_grid(&puzzle);
        if has_flag(&a, "--solution") {
            println!("\nSolusi:");
            print_grid(&solved);
        }
        return;
    }

    if cmd != "solve" && !cmd.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '_')) {
        println!("Perintah tak dikenal: {cmd} (pakai solve/generate)");
        return;
    }

    let puzzle_str: String = if cmd == "solve" {
        a.get(1..)
            .unwrap_or(&[])
            .iter()
            .filter(|w| !w.starts_with('-'))
            .cloned()
            .collect::<Vec<_>>()
            .join("")
    } else {
        cmd.to_string()
    };
    let puzzle_str = if puzzle_str.is_empty() {
        DEFAULT_PUZZLE.to_string()
    } else {
        puzzle_str
    };
    let Some(mut grid) = parse_grid(&puzzle_str) else {
        println!("Puzzle harus tepat 81 karakter (angka, '.', atau '0').");
        return;
    };
    if !givens_valid(&grid) {
        println!("Puzzle tidak valid: ada angka dobel di baris/kolom/kotak.");
        return;
    }
    println!("Puzzle:");
    print_grid(&grid);
    if solve(&mut grid) {
        println!("\nSolusi:");
        print_grid(&grid);
    } else {
        println!("\nTidak ada solusi untuk puzzle ini.");
    }
}
