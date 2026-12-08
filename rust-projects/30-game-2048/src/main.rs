//! 2048 di terminal — geser ubin (w/a/s/d), gabungkan yang sama, capai 2048.
//! Contoh: game-2048            (main interaktif)
//!         game-2048 --auto 20  (demo langkah acak, otomatis)

use std::path::Path;
use tools_shared::{args, flag_value, has_flag, prompt, read_lines, write_lines, Rng};

const SAVE_FILE: &str = "2048-save.txt";

fn save_game(board: &Board, score: u32) {
    let mut lines = vec![score.to_string()];
    for row in board {
        lines.push(row.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" "));
    }
    let _ = write_lines(Path::new(SAVE_FILE), &lines);
}

fn load_game() -> Option<(Board, u32)> {
    let lines = read_lines(Path::new(SAVE_FILE));
    if lines.len() < 5 {
        return None;
    }
    let score: u32 = lines[0].parse().ok()?;
    let mut board: Board = [[0; 4]; 4];
    for y in 0..4 {
        let nums: Vec<u32> = lines[y + 1].split_whitespace().filter_map(|s| s.parse().ok()).collect();
        if nums.len() != 4 {
            return None;
        }
        board[y] = [nums[0], nums[1], nums[2], nums[3]];
    }
    Some((board, score))
}

type Board = [[u32; 4]; 4];

fn spawn(board: &mut Board, rng: &mut Rng) {
    let mut empties: Vec<(usize, usize)> = Vec::new();
    for y in 0..4 {
        for x in 0..4 {
            if board[y][x] == 0 {
                empties.push((x, y));
            }
        }
    }
    if empties.is_empty() {
        return;
    }
    let (x, y) = empties[rng.below(empties.len())];
    board[y][x] = if rng.below(10) == 0 { 4 } else { 2 };
}

/// Geser satu baris ke kiri + gabung. Mengembalikan (baris baru, skor gain).
fn slide_left(line: [u32; 4]) -> ([u32; 4], u32) {
    let compact: Vec<u32> = line.into_iter().filter(|v| *v != 0).collect();
    let mut out = [0u32; 4];
    let mut gain = 0u32;
    let mut i = 0;
    let mut j = 0;
    while i < compact.len() {
        if i + 1 < compact.len() && compact[i] == compact[i + 1] {
            out[j] = compact[i] * 2;
            gain += out[j];
            i += 2;
        } else {
            out[j] = compact[i];
            i += 1;
        }
        j += 1;
    }
    (out, gain)
}

fn get_line(board: &Board, dir: char, i: usize) -> [u32; 4] {
    match dir {
        'l' => board[i],
        'r' => [board[i][3], board[i][2], board[i][1], board[i][0]],
        'u' => [board[0][i], board[1][i], board[2][i], board[3][i]],
        'd' => [board[3][i], board[2][i], board[1][i], board[0][i]],
        _ => board[i],
    }
}

fn set_line(board: &mut Board, dir: char, i: usize, val: [u32; 4]) {
    match dir {
        'l' => board[i] = val,
        'r' => board[i] = [val[3], val[2], val[1], val[0]],
        'u' => {
            for y in 0..4 {
                board[y][i] = val[y];
            }
        }
        'd' => {
            for y in 0..4 {
                board[y][i] = val[3 - y];
            }
        }
        _ => {}
    }
}

fn move_dir(board: &mut Board, dir: char) -> (bool, u32) {
    let before = *board;
    let mut gain = 0u32;
    for i in 0..4 {
        let line = get_line(board, dir, i);
        let (new_line, g) = slide_left(line);
        gain += g;
        set_line(board, dir, i, new_line);
    }
    (*board != before, gain)
}

fn has_moves(board: &Board) -> bool {
    for y in 0..4 {
        for x in 0..4 {
            if board[y][x] == 0 {
                return true;
            }
            if x < 3 && board[y][x] == board[y][x + 1] {
                return true;
            }
            if y < 3 && board[y][x] == board[y + 1][x] {
                return true;
            }
        }
    }
    false
}

fn print_board(board: &Board, score: u32) {
    println!("Skor: {score}");
    println!("+------+------+------+------+" );
    for row in board {
        for v in row {
            if *v == 0 {
                print!("| {:>4} ", "");
            } else {
                print!("| {:>4} ", v);
            }
        }
        println!("|");
        println!("+------+------+------+------+");
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("game-2048 — perintah: w/a/s/d atau up/down/left/right, q keluar");
        println!("  --seed N     benih RNG deterministik");
        println!("  --auto N     lakukan N langkah acak lalu tampilkan papan akhir");
        println!("  --continue   lanjutkan save game terakhir (2048-save.txt)");
        println!("  u            undo satu langkah (game interaktif, autosave tiap gerakan)");
        return;
    }
    let mut rng = match flag_value(&a, "--seed").and_then(|v| v.parse::<u64>().ok()) {
        Some(s) => Rng::new(s),
        None => Rng::from_system(),
    };
    let mut board: Board = [[0; 4]; 4];
    let mut score = 0u32;
    if has_flag(&a, "--continue") {
        match load_game() {
            Some((b, s)) => {
                board = b;
                score = s;
                println!("Melanjutkan permainan tersimpan (skor {score}).");
            }
            None => {
                println!("Tidak ada save game — mulai baru.");
                spawn(&mut board, &mut rng);
                spawn(&mut board, &mut rng);
            }
        }
    } else {
        spawn(&mut board, &mut rng);
        spawn(&mut board, &mut rng);
    }

    if let Some(n) = flag_value(&a, "--auto").and_then(|v| v.parse::<usize>().ok()) {
        for _ in 0..n {
            let dirs = ['w', 'a', 's', 'd'];
            let d = dirs[rng.below(4)];
            let (moved, gain) = move_dir(&mut board, d);
            if moved {
                score += gain;
                spawn(&mut board, &mut rng);
            }
        }
        print_board(&board, score);
        println!("(mode auto {n} langkah)");
        return;
    }

    let mut prev: Option<(Board, u32)> = None;
    let mut won_announced = false;
    loop {
        print_board(&board, score);
        if !won_announced && board.iter().flatten().any(|v| *v >= 2048) {
            won_announced = true;
            println!("🎉 Kamu mencapai 2048! Terus bermain untuk skor lebih tinggi.");
        }
        if !has_moves(&board) {
            println!("Tidak ada langkah lagi. Game over — skor {score}.");
            break;
        }
        let input = prompt("gerak (w/a/s/d, u undo, q keluar): ").to_ascii_lowercase();
        let dir = match input.as_str() {
            "w" | "up" => 'u',
            "s" | "down" => 'd',
            "a" | "left" => 'l',
            "d" | "right" => 'r',
            "u" | "undo" => {
                match prev.take() {
                    Some((b, s)) => {
                        board = b;
                        score = s;
                        save_game(&board, score);
                        println!("Undo satu langkah.");
                    }
                    None => println!("Tidak ada yang bisa di-undo."),
                }
                continue;
            }
            "q" | "quit" => {
                println!("Keluar. Skor akhir: {score}");
                return;
            }
            _ => {
                println!("Perintah tak dikenal.");
                continue;
            }
        };
        let before = (board, score);
        let (moved, gain) = move_dir(&mut board, dir);
        if moved {
            prev = Some(before);
            score += gain;
            spawn(&mut board, &mut rng);
            save_game(&board, score);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slide_merges() {
        assert_eq!(slide_left([2, 2, 2, 0]), ([4, 2, 0, 0], 4));
        assert_eq!(slide_left([4, 4, 8, 0]), ([8, 8, 0, 0], 8));
        assert_eq!(slide_left([0, 0, 2, 0]), ([2, 0, 0, 0], 0));
    }
}
