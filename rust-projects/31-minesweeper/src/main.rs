//! Minesweeper v2 — easy/medium/hard, ukuran kustom, klik pertama selalu aman.
//! Perintah: "<x> <y>" = buka sel, "f <x> <y>" = pasang/lepas flag, q = keluar.
//! Contoh: minesweeper --medium --seed 7
//!         minesweeper --width 20 --height 12 --mines 40
//!         minesweeper --hard --auto

use tools_shared::{args, flag_value, has_flag, prompt, Rng};

fn neighbors(x: usize, y: usize, w: usize, h: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for dy in -1i32..=1 {
        for dx in -1i32..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                out.push((nx as usize, ny as usize));
            }
        }
    }
    out
}

struct Game {
    width: usize,
    height: usize,
    mine_total: usize,
    mines: Vec<Vec<bool>>,
    revealed: Vec<Vec<bool>>,
    flagged: Vec<Vec<bool>>,
}

impl Game {
    fn new(rng: &mut Rng, width: usize, height: usize, mine_total: usize) -> Self {
        let mut mines = vec![vec![false; width]; height];
        let safe = (width / 2, height / 2);
        let mut placed = 0;
        while placed < mine_total {
            let x = rng.below(width);
            let y = rng.below(height);
            if (x, y) == safe || mines[y][x] {
                continue;
            }
            mines[y][x] = true;
            placed += 1;
        }
        Game {
            width,
            height,
            mine_total,
            mines,
            revealed: vec![vec![false; width]; height],
            flagged: vec![vec![false; width]; height],
        }
    }
    fn count(&self, x: usize, y: usize) -> usize {
        neighbors(x, y, self.width, self.height)
            .iter()
            .filter(|&&(nx, ny)| self.mines[ny][nx])
            .count()
    }
    /// buka sel; kembalikan false bila kena ranjau
    fn reveal(&mut self, x: usize, y: usize) -> bool {
        if self.mines[y][x] {
            self.revealed[y][x] = true;
            return false;
        }
        let mut stack = vec![(x, y)];
        while let Some((cx, cy)) = stack.pop() {
            if self.revealed[cy][cx] || self.flagged[cy][cx] {
                continue;
            }
            self.revealed[cy][cx] = true;
            if self.count(cx, cy) == 0 {
                for (nx, ny) in neighbors(cx, cy, self.width, self.height) {
                    if !self.revealed[ny][nx] {
                        stack.push((nx, ny));
                    }
                }
            }
        }
        true
    }
    fn won(&self) -> bool {
        let opened = self.revealed.iter().flatten().filter(|&&r| r).count();
        opened == self.width * self.height - self.mine_total
    }
    fn render(&self, reveal_all: bool) -> String {
        let mut s = String::from("   ");
        for x in 0..self.width {
            s.push_str(&format!("{:>2} ", x + 1));
        }
        s.push('\n');
        for y in 0..self.height {
            s.push_str(&format!("{:>2} ", y + 1));
            for x in 0..self.width {
                let ch = if reveal_all && self.mines[y][x] {
                    '*'
                } else if self.flagged[y][x] && !self.revealed[y][x] {
                    'F'
                } else if self.revealed[y][x] {
                    if self.mines[y][x] {
                        '*'
                    } else {
                        let c = self.count(x, y);
                        if c == 0 {
                            '.'
                        } else {
                            char::from_digit(c as u32, 10).unwrap_or('?')
                        }
                    }
                } else {
                    '#'
                };
                s.push_str(&format!("{ch} "));
            }
            s.push('\n');
        }
        s
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("minesweeper — '<x> <y>' buka, 'f <x> <y>' flag, q keluar.");
        println!("  --easy (9x9,10)  --medium (16x16,40)  --hard (30x16,99)");
        println!("  --width N --height N --mines N   ukuran kustom");
        println!("  --seed N, --auto demo klik aman pertama");
        return;
    }
    let (mut width, mut height, mut mines) = (9usize, 9usize, 10usize);
    if has_flag(&a, "--medium") {
        width = 16;
        height = 16;
        mines = 40;
    }
    if has_flag(&a, "--hard") {
        width = 30;
        height = 16;
        mines = 99;
    }
    if let Some(v) = flag_value(&a, "--width").and_then(|v| v.parse::<usize>().ok()) {
        width = v.clamp(5, 40);
    }
    if let Some(v) = flag_value(&a, "--height").and_then(|v| v.parse::<usize>().ok()) {
        height = v.clamp(5, 25);
    }
    if let Some(v) = flag_value(&a, "--mines").and_then(|v| v.parse::<usize>().ok()) {
        mines = v.clamp(1, (width * height / 2).max(1));
    }

    let mut rng = match flag_value(&a, "--seed").and_then(|v| v.parse::<u64>().ok()) {
        Some(s) => Rng::new(s),
        None => Rng::from_system(),
    };
    let mut g = Game::new(&mut rng, width, height, mines);

    if has_flag(&a, "--auto") {
        // hanya sel tengah yang dijamin aman oleh generator
        g.reveal(width / 2, height / 2);
        print!("{}", g.render(false));
        println!("(demo --auto: klik aman pertama di tengah, {width}x{height} dengan {mines} ranjau)");
        return;
    }

    loop {
        print!("{}", g.render(false));
        if g.won() {
            println!("🎉 Menang! Semua sel aman terbuka.");
            print!("{}", g.render(true));
            return;
        }
        let input = prompt(&format!("perintah (x 1-{width}, y 1-{height} / f x y / q): "))
            .to_ascii_lowercase();
        let parts: Vec<&str> = input.split_whitespace().collect();
        if parts.is_empty() || parts[0] == "q" || parts[0] == "quit" {
            println!("Keluar. Ranjau di sini:");
            print!("{}", g.render(true));
            return;
        }
        let (flag, coords) = if parts[0] == "f" {
            (true, &parts[1.min(parts.len())..])
        } else {
            (false, &parts[..])
        };
        if coords.len() < 2 {
            println!("Format: <x> <y>, atau f <x> <y> untuk flag.");
            continue;
        }
        let (Ok(x), Ok(y)) = (coords[0].parse::<usize>(), coords[1].parse::<usize>()) else {
            println!("Koordinat harus angka.");
            continue;
        };
        if x == 0 || x > width || y == 0 || y > height {
            println!("Koordinat di luar jangkauan 1-{width} / 1-{height}.");
            continue;
        }
        let (x, y) = (x - 1, y - 1);
        if flag {
            g.flagged[y][x] = !g.flagged[y][x];
            continue;
        }
        if g.flagged[y][x] {
            println!("Sel itu berflag — pakai f untuk melepasnya dulu.");
            continue;
        }
        if !g.reveal(x, y) {
            println!("💥 BOOM! Kena ranjau.");
            print!("{}", g.render(true));
            return;
        }
    }
}
