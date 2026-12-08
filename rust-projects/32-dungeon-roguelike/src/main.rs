//! Dungeon Roguelike mini — map digenerate prosedural tiap permainan.
//! Capai tangga keluar (>) sambil bertahan dari monster (M). Jalan dengan
//! mengetik w/a/s/d lalu Enter. Serang: tabrak monster.
//! Contoh: dungeon-roguelike --seed 3  |  dungeon-roguelike --auto 12

use tools_shared::{args, flag_value, prompt, Rng};

const W: usize = 24;
const H: usize = 12;

struct Monster {
    x: usize,
    y: usize,
    hp: i32,
}

struct Game {
    map: Vec<Vec<char>>,
    px: usize,
    py: usize,
    exit: (usize, usize),
    monsters: Vec<Monster>,
    potions: Vec<(usize, usize)>,
    hp: i32,
    turns: u32,
    level: u32,
}

fn generate(rng: &mut Rng, level: u32) -> Game {
    let mut map = vec![vec!['#'; W]; H];
    let mut rooms: Vec<(usize, usize, usize, usize)> = Vec::new(); // x,y,w,h
    for _ in 0..40 {
        if rooms.len() >= 4 {
            break;
        }
        let w = 4 + rng.below(4);
        let h = 3 + rng.below(3);
        let x = 1 + rng.below(W - w - 1);
        let y = 1 + rng.below(H - h - 1);
        let overlaps = rooms.iter().any(|&(rx, ry, rw, rh)| {
            x < rx + rw + 1 && x + w + 1 > rx && y < ry + rh + 1 && y + h + 1 > ry
        });
        if overlaps {
            continue;
        }
        for yy in y..y + h {
            for xx in x..x + w {
                map[yy][xx] = '.';
            }
        }
        rooms.push((x, y, w, h));
    }
    // koridor antar pusat ruangan (jalur L)
    for pair in rooms.windows(2) {
        let (ax, ay) = (pair[0].0 + pair[0].2 / 2, pair[0].1 + pair[0].3 / 2);
        let (bx, by) = (pair[1].0 + pair[1].2 / 2, pair[1].1 + pair[1].3 / 2);
        let y = ay;
        let mut x = ax;
        loop {
            map[y][x] = '.';
            if x == bx {
                break;
            }
            x = if bx > x { x + 1 } else { x - 1 };
        }
        let mut y = ay;
        loop {
            map[y][x] = '.';
            if y == by {
                break;
            }
            y = if by > y { y + 1 } else { y - 1 };
        }
    }
    let start_room = rooms.first().copied().unwrap_or((1, 1, 3, 3));
    let exit_room = rooms.last().copied().unwrap_or((W - 4, H - 4, 3, 3));
    let (px, py) = (start_room.0 + start_room.2 / 2, start_room.1 + start_room.3 / 2);
    let exit = (exit_room.0 + exit_room.2 / 2, exit_room.1 + exit_room.3 / 2);
    map[exit.1][exit.0] = '>';

    let mut monsters = Vec::new();
    let monster_count = (2 + level).min(6) as usize;
    for _ in 0..monster_count {
        for _try in 0..50 {
            let (x, y) = (rng.below(W), rng.below(H));
            if map[y][x] == '.'
                && (x, y) != (px, py)
                && (x, y) != exit
                && !monsters.iter().any(|m: &Monster| m.x == x && m.y == y)
            {
                monsters.push(Monster { x, y, hp: 4 });
                break;
            }
        }
    }
    // potion penyembuh tersebar di lantai
    let mut potions: Vec<(usize, usize)> = Vec::new();
    let potion_count = (level as usize + 1).min(4);
    for _ in 0..potion_count {
        for _try in 0..50 {
            let (x, y) = (rng.below(W), rng.below(H));
            if map[y][x] == '.'
                && (x, y) != (px, py)
                && (x, y) != exit
                && !monsters.iter().any(|m: &Monster| m.x == x && m.y == y)
                && !potions.contains(&(x, y))
            {
                potions.push((x, y));
                break;
            }
        }
    }
    Game {
        map,
        px,
        py,
        exit,
        monsters,
        potions,
        hp: 10,
        turns: 0,
        level,
    }
}

impl Game {
    fn render(&self) -> String {
        let mut s = format!("Level {}  |  HP: {}  |  Giliran: {}  |  w/a/s/d bergerak, q keluar\n", self.level, self.hp, self.turns);
        for y in 0..H {
            let mut line = String::new();
            for x in 0..W {
                let ch = if (x, y) == (self.px, self.py) {
                    '@'
                } else if self.monsters.iter().any(|m| m.x == x && m.y == y) {
                    'M'
                } else if self.potions.contains(&(x, y)) {
                    '!'
                } else {
                    self.map[y][x]
                };
                line.push(ch);
            }
            s.push_str(&line);
            s.push('\n');
        }
        s
    }
    fn tile(&self, x: i32, y: i32) -> char {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
            '#'
        } else {
            self.map[y as usize][x as usize]
        }
    }
    /// satu giliran; kembalikan status: 0 lanjut, 1 menang, -1 kalah
    fn turn(&mut self, dir: char, rng: &mut Rng) -> i32 {
        self.turns += 1;
        let (dx, dy): (i32, i32) = match dir {
            'w' => (0, -1),
            's' => (0, 1),
            'a' => (-1, 0),
            'd' => (1, 0),
            _ => return 0,
        };
        let nx = self.px as i32 + dx;
        let ny = self.py as i32 + dy;
        // serang monster bila menabraknya
        if let Some(m) = self.monsters.iter_mut().find(|m| m.x as i32 == nx && m.y as i32 == ny) {
            m.hp -= 2;
            println!("Kamu menyerang monster! HP monster: {}", m.hp.max(0));
            if m.hp <= 0 {
                println!("Monster mati!");
            }
        } else if self.tile(nx, ny) != '#' {
            self.px = nx as usize;
            self.py = ny as usize;
            if (self.px, self.py) == self.exit {
                return 1;
            }
            if let Some(pos) = self
                .potions
                .iter()
                .position(|&p| p == (self.px, self.py))
            {
                self.potions.remove(pos);
                self.hp = (self.hp + 4).min(12);
                println!("Kamu menemukan ramuan! HP +4 -> {}", self.hp);
            }
        }
        self.monsters.retain(|m| m.hp > 0);
        // monster bergerak acak / menyerang bila berdekatan (loop indeks
        // supaya tidak tabrakan borrow antara monsters dan field lain)
        let (player_x, player_y) = (self.px, self.py);
        for idx in 0..self.monsters.len() {
            let (mx0, my0) = (self.monsters[idx].x, self.monsters[idx].y);
            let dist = (mx0 as i32 - player_x as i32).abs()
                + (my0 as i32 - player_y as i32).abs();
            if dist == 1 {
                self.hp -= 1;
                println!("Monster menyerangmu! HP kamu: {}", self.hp);
                if self.hp <= 0 {
                    return -1;
                }
                continue;
            }
            let (mdx, mdy): (i32, i32) = match rng.below(4) {
                0 => (0, -1),
                1 => (0, 1),
                2 => (-1, 0),
                _ => (1, 0),
            };
            let (mx, my) = (mx0 as i32 + mdx, my0 as i32 + mdy);
            if self.tile(mx, my) == '.' {
                self.monsters[idx].x = mx as usize;
                self.monsters[idx].y = my as usize;
            }
        }
        0
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("dungeon-roguelike — capai '>' dan hindari monster 'M'. Potion '!' memulihkan HP. Ketik w/a/s/d + Enter. --seed N, --auto N");
        return;
    }
    let mut rng = match flag_value(&a, "--seed").and_then(|v| v.parse::<u64>().ok()) {
        Some(s) => Rng::new(s),
        None => Rng::from_system(),
    };
    let mut game = generate(&mut rng, 1);

    if let Some(n) = flag_value(&a, "--auto").and_then(|v| v.parse::<usize>().ok()) {
        let dirs = ['w', 'a', 's', 'd'];
        for _ in 0..n {
            let d = dirs[rng.below(4)];
            game.turn(d, &mut rng);
        }
        print!("{}", game.render());
        println!("(demo --auto {n} langkah acak, level {})", game.level);
        return;
    }

    loop {
        print!("{}", game.render());
        if game.hp <= 0 {
            println!("Kamu kalah di giliran {}. Coba seed lain!", game.turns);
            return;
        }
        let input = prompt("arah (w/a/s/d/q): ").to_ascii_lowercase();
        let dir = input.chars().next().unwrap_or(' ');
        if dir == 'q' {
            println!("Keluar dungeon. Sampai jumpa, petualang.");
            return;
        }
        if !matches!(dir, 'w' | 'a' | 's' | 'd') {
            println!("Ketik w/a/s/d ya.");
            continue;
        }
        match game.turn(dir, &mut rng) {
            1 => {
                print!("{}", game.render());
                let next_level = game.level + 1;
                let hp = game.hp;
                println!(
                    "🎉 Kamu menuruni tangga ke level {next_level} (+2 HP bonus)!"
                );
                game = generate(&mut rng, next_level);
                game.hp = (hp + 2).min(12);
            }
            -1 => {
                print!("{}", game.render());
                println!("Kamu kalah... Dungeon ini kejam.");
                return;
            }
            _ => {}
        }
    }
}
