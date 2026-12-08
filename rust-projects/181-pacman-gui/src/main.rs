//! Pac-Man GUI — makan semua titik di labirin, hindari hantu,
//! pellet daya membuat hantu bisa dimakan. Kontrol: WASD / tombol panah / tombol layar.
//! Contoh: pacman-gui [--smoke] [--seed N]

use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, Rng};

const MAP: [&str; 13] = [
    "###############",
    "#P....#.......#",
    "#.##..#..##...#",
    "#....o....#...#",
    "#.####.####.#.#",
    "#o....#....#..#",
    "#.##..#..##.###",
    "#....G..G.....#",
    "#.##..#..##...#",
    "#....#....#...#",
    "#.####.##..#..#",
    "#......##..o..#",
    "###############",
];

#[derive(Clone, Copy, PartialEq)]
struct Vec2i {
    x: i32,
    y: i32,
}

const DIRS: [Vec2i; 4] = [
    Vec2i { x: 1, y: 0 },
    Vec2i { x: -1, y: 0 },
    Vec2i { x: 0, y: 1 },
    Vec2i { x: 0, y: -1 },
];

struct Game {
    grid: Vec<Vec<char>>,
    pac: Vec2i,
    pac_dir: Vec2i,
    want_dir: Vec2i,
    ghosts: Vec<Vec2i>,
    ghost_homes: Vec<Vec2i>,
    score: i64,
    lives: i32,
    dots_left: usize,
    power_ticks: i32,
    ticks: usize,
    rng: Rng,
    over: bool,
    won: bool,
}

impl Clone for Game {
    fn clone(&self) -> Self {
        Game {
            grid: self.grid.clone(),
            pac: self.pac,
            pac_dir: self.pac_dir,
            want_dir: self.want_dir,
            ghosts: self.ghosts.clone(),
            ghost_homes: self.ghost_homes.clone(),
            score: self.score,
            lives: self.lives,
            dots_left: self.dots_left,
            power_ticks: self.power_ticks,
            ticks: self.ticks,
            rng: Rng(self.rng.0),
            over: self.over,
            won: self.won,
        }
    }
}

impl Game {
    fn new(seed: u64) -> Self {
        let mut grid: Vec<Vec<char>> = MAP.iter().map(|r| r.chars().collect()).collect();
        let mut pac = Vec2i { x: 1, y: 1 };
        let mut homes: Vec<Vec2i> = Vec::new();
        let mut dots = 0usize;
        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                match grid[y][x] {
                    'P' => {
                        pac = Vec2i { x: x as i32, y: y as i32 };
                        grid[y][x] = ' ';
                    }
                    'G' => {
                        homes.push(Vec2i { x: x as i32, y: y as i32 });
                        grid[y][x] = ' ';
                    }
                    '.' | 'o' => dots += 1,
                    _ => {}
                }
            }
        }
        let pac_home = pac;
        // simpan posisi awal pac di grid untuk reset mudah
        let _ = pac_home;
        Game {
            grid,
            pac,
            pac_dir: Vec2i { x: 1, y: 0 },
            want_dir: Vec2i { x: 1, y: 0 },
            ghosts: homes.clone(),
            ghost_homes: homes,
            score: 0,
            lives: 3,
            dots_left: dots,
            power_ticks: 0,
            ticks: 0,
            rng: Rng::new(seed),
            over: false,
            won: false,
        }
    }
    fn width(&self) -> usize {
        self.grid.first().map(|r| r.len()).unwrap_or(0)
    }
    fn height(&self) -> usize {
        self.grid.len()
    }
    fn is_wall(&self, p: Vec2i) -> bool {
        if p.x < 0 || p.y < 0 || p.y as usize >= self.height() || p.x as usize >= self.width() {
            return true;
        }
        self.grid[p.y as usize][p.x as usize] == '#'
    }
    fn reset_positions(&mut self) {
        self.pac = Vec2i { x: 1, y: 1 };
        self.pac_dir = Vec2i { x: 1, y: 0 };
        self.want_dir = Vec2i { x: 1, y: 0 };
        self.ghosts = self.ghost_homes.clone();
        self.power_ticks = 0;
    }
    fn step(&mut self) {
        if self.over || self.won {
            return;
        }
        self.ticks += 1;
        if self.power_ticks > 0 {
            self.power_ticks -= 1;
        }
        // pac: arah yang diminta dulu, lalu arah berjalan
        let next_want = Vec2i { x: self.pac.x + self.want_dir.x, y: self.pac.y + self.want_dir.y };
        if !self.is_wall(next_want) {
            self.pac_dir = self.want_dir;
            self.pac = next_want;
        } else {
            let next = Vec2i { x: self.pac.x + self.pac_dir.x, y: self.pac.y + self.pac_dir.y };
            if !self.is_wall(next) {
                self.pac = next;
            }
        }
        // makan
        let cell = self.grid[self.pac.y as usize][self.pac.x as usize];
        if cell == '.' {
            self.score += 10;
            self.dots_left = self.dots_left.saturating_sub(1);
            self.grid[self.pac.y as usize][self.pac.x as usize] = ' ';
        } else if cell == 'o' {
            self.score += 50;
            self.dots_left = self.dots_left.saturating_sub(1);
            self.power_ticks = 35;
            self.grid[self.pac.y as usize][self.pac.x as usize] = ' ';
        }
        if self.dots_left == 0 {
            self.won = true;
            self.score += 500;
            return;
        }
        // hantu
        let frightened = self.power_ticks > 0;
        for gi in 0..self.ghosts.len() {
            let g = self.ghosts[gi];
            let mut options: Vec<Vec2i> = Vec::new();
            for d in DIRS {
                let np = Vec2i { x: g.x + d.x, y: g.y + d.y };
                if !self.is_wall(np) {
                    options.push(np);
                }
            }
            if options.is_empty() {
                continue;
            }
            let chosen = if frightened {
                // kabur: pilih yang terjauh dari pac (dengan sedikit acak)
                let mut best = options[0];
                let mut best_d = -1i32;
                for &o in &options {
                    let dist = (o.x - self.pac.x).abs() + (o.y - self.pac.y).abs();
                    if dist > best_d {
                        best_d = dist;
                        best = o;
                    }
                }
                if self.rng.below(4) == 0 {
                    options[self.rng.below(options.len())]
                } else {
                    best
                }
            } else {
                // kejar: pilih yang terdekat ke pac (dengan sedikit acak)
                let mut best = options[0];
                let mut best_d = i32::MAX;
                for &o in &options {
                    let dist = (o.x - self.pac.x).abs() + (o.y - self.pac.y).abs();
                    if dist < best_d {
                        best_d = dist;
                        best = o;
                    }
                }
                if self.rng.below(5) == 0 {
                    options[self.rng.below(options.len())]
                } else {
                    best
                }
            };
            self.ghosts[gi] = chosen;
        }
        // tabrakan
        let hit: Option<usize> = self.ghosts.iter().position(|g| *g == self.pac);
        if let Some(gi) = hit {
            if frightened {
                self.score += 200;
                self.ghosts[gi] = self.ghost_homes[gi];
            } else {
                self.lives -= 1;
                if self.lives <= 0 {
                    self.over = true;
                } else {
                    self.reset_positions();
                }
            }
        }
    }
}

struct PacApp {
    game: Game,
    playing: bool,
    last_tick: Instant,
}

impl PacApp {
    fn handle_keys(&mut self, ctx: &egui::Context) {
        ctx.input(|i| {
            if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::A) {
                self.game.want_dir = Vec2i { x: -1, y: 0 };
            }
            if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::D) {
                self.game.want_dir = Vec2i { x: 1, y: 0 };
            }
            if i.key_pressed(egui::Key::ArrowUp) || i.key_pressed(egui::Key::W) {
                self.game.want_dir = Vec2i { x: 0, y: -1 };
            }
            if i.key_pressed(egui::Key::ArrowDown) || i.key_pressed(egui::Key::S) {
                self.game.want_dir = Vec2i { x: 0, y: 1 };
            }
        });
    }
}

impl eframe::App for PacApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_keys(ctx);
        if self.playing && self.last_tick.elapsed() >= Duration::from_millis(190) {
            self.last_tick = Instant::now();
            self.game.step();
            if self.game.over || self.game.won {
                self.playing = false;
            }
        }
        if self.playing {
            ctx.request_repaint_after(Duration::from_millis(60));
        }
        let score = self.game.score;
        let lives = self.game.lives;
        let dots_left = self.game.dots_left;
        let power_ticks = self.game.power_ticks;
        let is_won = self.game.won;
        let is_over = self.game.over;
        let next_seed = self.game.rng.next_u64();
        let mut do_reset = false;
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Pac-Man");
                ui.label(format!("Skor: {score}"));
                ui.label(format!("Nyawa: {}", "♥".repeat(lives.max(0) as usize)));
                ui.label(format!("Titik tersisa: {dots_left}"));
                if power_ticks > 0 {
                    ui.label(egui::RichText::new(format!("⚡ POWER ({power_ticks})")).color(egui::Color32::from_rgb(120, 200, 255)).strong());
                }
                if ui.button(if self.playing { "⏸ Jeda" } else { "▶ Jalan" }).clicked() && !is_over && !is_won {
                    self.playing = !self.playing;
                    self.last_tick = Instant::now();
                }
                if ui.button("🎲 Ulang").clicked() {
                    do_reset = true;
                }
            });
            if is_won {
                ui.label(egui::RichText::new("🏆MENANG — semua titik habis!").strong().color(egui::Color32::GREEN));
            } else if is_over {
                ui.label(egui::RichText::new("💀 GAME OVER — klik Ulang untuk main lagi.").strong().color(egui::Color32::RED));
            } else {
                ui.label("Kontrol: WASD / tombol panah / tombol di bawah. Pellet besar = mode POWER (hantu bisa dimakan).");
            }
        });
        if do_reset {
            self.game = Game::new(next_seed);
            self.playing = false;
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            let g = self.game.clone();
            ui.vertical_centered(|ui| {
                let cell = 34.0f32;
                let w = g.width() as f32 * cell;
                let h = g.height() as f32 * cell;
                let (rect, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(10, 10, 18));
                for y in 0..g.height() {
                    for x in 0..g.width() {
                        let c = g.grid[y][x];
                        let cx = rect.left() + x as f32 * cell;
                        let cy = rect.top() + y as f32 * cell;
                        match c {
                            '#' => {
                                painter.rect_filled(
                                    egui::Rect::from_min_size(egui::pos2(cx + 1.0, cy + 1.0), egui::vec2(cell - 2.0, cell - 2.0)),
                                    4.0,
                                    egui::Color32::from_rgb(35, 55, 160),
                                );
                            }
                            '.' => {
                                painter.circle_filled(egui::pos2(cx + cell / 2.0, cy + cell / 2.0), 3.0, egui::Color32::from_rgb(240, 220, 170));
                            }
                            'o' => {
                                painter.circle_filled(egui::pos2(cx + cell / 2.0, cy + cell / 2.0), 8.0, egui::Color32::from_rgb(240, 220, 170));
                            }
                            _ => {}
                        }
                    }
                }
                // hantu
                let ghost_colors = [
                    egui::Color32::from_rgb(240, 70, 70),
                    egui::Color32::from_rgb(255, 160, 60),
                ];
                for (i, gh) in g.ghosts.iter().enumerate() {
                    let c = egui::pos2(rect.left() + gh.x as f32 * cell + cell / 2.0, rect.top() + gh.y as f32 * cell + cell / 2.0);
                    let col = if g.power_ticks > 0 {
                        egui::Color32::from_rgb(70, 90, 240)
                    } else {
                        ghost_colors[i % ghost_colors.len()]
                    };
                    painter.circle_filled(c, cell * 0.38, col);
                    painter.circle_filled(c + egui::vec2(-5.0, -3.0), 3.0, egui::Color32::WHITE);
                    painter.circle_filled(c + egui::vec2(5.0, -3.0), 3.0, egui::Color32::WHITE);
                }
                // pac-man (lingkaran + irisan mulut)
                let pc = egui::pos2(
                    rect.left() + g.pac.x as f32 * cell + cell / 2.0,
                    rect.top() + g.pac.y as f32 * cell + cell / 2.0,
                );
                painter.circle_filled(pc, cell * 0.44, egui::Color32::from_rgb(250, 215, 60));
                let d = g.pac_dir;
                let tip = egui::pos2(pc.x + d.x as f32 * cell * 0.5, pc.y + d.y as f32 * cell * 0.5);
                let perp = egui::vec2(-d.y as f32, d.x as f32) * cell * 0.34;
                painter.add(egui::Shape::convex_polygon(
                    vec![pc, tip + perp, tip - perp],
                    egui::Color32::from_rgb(10, 10, 18),
                    egui::Stroke::NONE,
                ));
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("◀").clicked() {
                        self.game.want_dir = Vec2i { x: -1, y: 0 };
                    }
                    if ui.button("▲").clicked() {
                        self.game.want_dir = Vec2i { x: 0, y: -1 };
                    }
                    if ui.button("▼").clicked() {
                        self.game.want_dir = Vec2i { x: 0, y: 1 };
                    }
                    if ui.button("▶").clicked() {
                        self.game.want_dir = Vec2i { x: 1, y: 0 };
                    }
                });
            });
        });
    }
}

fn main() {
    let a = args();
    let seed: u64 = flag_value(&a, "--seed").and_then(|v| v.parse().ok()).unwrap_or(11);
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("pacman-gui — Pac-Man egui (WASD/panah). --smoke [--seed N] simulasi tanpa jendela.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut game = Game::new(seed);
        // gerakkan ke kanan terus dengan sesekali belok mengikuti pola sederhana
        let turn_cycle: [(i32, i32); 8] = [(1, 0), (1, 0), (0, 1), (0, 1), (-1, 0), (-1, 0), (0, -1), (0, -1)];
        for t in 0..120usize {
            let (dx, dy) = turn_cycle[t / 10 % 8];
            game.want_dir = Vec2i { x: dx, y: dy };
            game.step();
            if game.over || game.won {
                break;
            }
        }
        println!(
            "smoke: {} tick, skor {}, nyawa {}, sisa titik {}, menang={} kalah={}",
            game.ticks,
            game.score,
            game.lives,
            game.dots_left,
            game.won,
            game.over
        );
        return;
    }
    let app = PacApp {
        game: Game::new(seed),
        playing: false,
        last_tick: Instant::now(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([640.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Pac-Man", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eats_and_moves() {
        let mut g = Game::new(5);
        let before = g.dots_left;
        for _ in 0..10 {
            g.step();
        }
        assert!(g.dots_left <= before);
        assert!(g.ticks >= 1);
        assert_eq!(g.width(), 15);
    }
}
