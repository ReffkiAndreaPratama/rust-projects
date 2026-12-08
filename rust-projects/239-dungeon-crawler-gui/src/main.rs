//! Dungeon Crawler GUI — jelajahi dungeon tile dengan sprite CC0 Kenney
//! Tiny Dungeon (tilemappacked 12×11): pahlawan, slime/tengkorak/makhluk,
//! peti tujuan & ramuan. Serang dengan SPACE ke arah hadap terakhir.
//! Aset: assets/tilemap-packed.png + LICENSE-kenney.txt.
//! Contoh: dungeon-crawler-gui [--smoke]

use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, Rng};

const TILEMAP_PNG: &[u8] = include_bytes!("../assets/tilemap-packed.png");
const MAP_W: usize = 20;
const MAP_H: usize = 13;
const CELL: f32 = 40.0;

// indeks tile pada tilemappacked 12 kolom (baris*12+kolom), dari inspeksi visual sheet
const TILE_FLOOR: usize = 2 + 4 * 12; // lantai tanah terang (baris 4)
const TILE_WALL: usize = 4 + 3 * 12; // dinding bata abu (baris 3)
const TILE_HERO: usize = 2 + 9 * 12; // pemuda (baris 9)
const TILE_SLIME: usize = 0 + 10 * 12; // slime hijau
const TILE_SKELETON: usize = 1 + 10 * 12; // tengkorak kekar
const TILE_BEAST: usize = 2 + 10 * 12; // makhluk merah
const TILE_CHEST: usize = 5 + 8 * 12; // peti (baris 8)
const TILE_POTION: usize = 9 + 10 * 12; // ramuan merah

const MAP_STR: [&str; MAP_H] = [
    "####################",
    "#....#......#......#",
    "#.P..#..E...#..C...#",
    "#....######.#..#.#.#",
    "#.##.......#...#.#.#",
    "#.#..#..##......#..#",
    "#...#..#..##.##.##.#",
    "#.E....#......#...#",
    "#.######.######.#.#",
    "#......#.#......#.#",
    "#..E...#.#.##.##...#",
    "#..$...#........$..#",
    "####################",
];

#[derive(Clone, Copy, PartialEq)]
enum TileKind {
    Floor,
    Wall,
}

#[derive(Clone)]
struct Enemy {
    x: i32,
    y: i32,
    kind: usize,
    hp: i32,
}

struct Game {
    walls: Vec<TileKind>,
    player: (i32, i32),
    facing: (i32, i32),
    enemies: Vec<Enemy>,
    chest: (i32, i32),
    potions: Vec<(i32, i32)>,
    hp: i32,
    score: i64,
    floor_level: u32,
    enemy_timer: f32,
    rng: Rng,
    over: bool,
    won: bool,
}

impl Game {
    fn new(seed: u64) -> Self {
        let mut g = Game {
            walls: vec![TileKind::Floor; MAP_W * MAP_H],
            player: (1, 1),
            facing: (1, 0),
            enemies: Vec::new(),
            chest: (18, 2),
            potions: Vec::new(),
            hp: 30,
            score: 0,
            floor_level: 1,
            enemy_timer: 0.0,
            rng: Rng::new(seed),
            over: false,
            won: false,
        };
        g.load_level();
        g
    }
    fn idx(&self, x: i32, y: i32) -> usize {
        y as usize * MAP_W + x as usize
    }
    fn load_level(&mut self) {
        self.enemies.clear();
        self.potions.clear();
        for (y, row) in MAP_STR.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                let i = self.idx(x as i32, y as i32);
                match ch {
                    '#' => self.walls[i] = TileKind::Wall,
                    'P' => {
                        self.player = (x as i32, y as i32);
                        self.walls[i] = TileKind::Floor;
                    }
                    'E' => {
                        self.walls[i] = TileKind::Floor;
                        let kind = self.rng.below(3);
                        self.enemies.push(Enemy {
                            x: x as i32,
                            y: y as i32,
                            kind,
                            hp: 1 + kind as i32 + (self.floor_level / 2) as i32,
                        });
                    }
                    'C' => {
                        self.chest = (x as i32, y as i32);
                        self.walls[i] = TileKind::Floor;
                    }
                    '$' => {
                        self.potions.push((x as i32, y as i32));
                        self.walls[i] = TileKind::Floor;
                    }
                    _ => self.walls[i] = TileKind::Floor,
                }
            }
        }
    }
    fn is_wall(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x as usize >= MAP_W || y as usize >= MAP_H {
            return true;
        }
        self.walls[self.idx(x, y)] == TileKind::Wall
    }
    fn try_move(&mut self, dx: i32, dy: i32) {
        if self.over || self.won {
            return;
        }
        self.facing = (dx, dy);
        let (nx, ny) = (self.player.0 + dx, self.player.1 + dy);
        if !self.is_wall(nx, ny) {
            self.player = (nx, ny);
        }
        self.check_pickups();
    }
    fn check_pickups(&mut self) {
        if self.player == self.chest {
            self.score += 500;
            self.won = true;
            return;
        }
        if let Some(pos) = self.potions.iter().position(|&p| p == self.player) {
            self.potions.remove(pos);
            self.hp = (self.hp + 8).min(40);
            self.score += 25;
        }
    }
    fn attack(&mut self) {
        if self.over || self.won {
            return;
        }
        let tx = self.player.0 + self.facing.0;
        let ty = self.player.1 + self.facing.1;
        // serang juga musuh tepat di sel hadap; bila kosong, coba musuh di sel pemain (tempel)
        let mut target: Option<usize> = self.enemies.iter().position(|e| e.x == tx && e.y == ty);
        if target.is_none() {
            target = self.enemies.iter().position(|e| e.x == self.player.0 && e.y == self.player.1);
        }
        if let Some(i) = target {
            self.enemies[i].hp -= 1;
            if self.enemies[i].hp <= 0 {
                self.enemies.remove(i);
                self.score += 100;
            }
        }
    }
    fn step_enemies(&mut self, dt: f32) {
        if self.over || self.won {
            return;
        }
        self.enemy_timer += dt;
        if self.enemy_timer < 0.45 {
            return;
        }
        self.enemy_timer = 0.0;
        let (px, py) = self.player;
        let walls = self.walls.clone();
        let wall_at = |x: i32, y: i32| -> bool {
            if x < 0 || y < 0 || x as usize >= MAP_W || y as usize >= MAP_H {
                true
            } else {
                walls[y as usize * MAP_W + x as usize] == TileKind::Wall
            }
        };
        let mut touch_hits: i32 = 0;
        for e in &mut self.enemies {
            let dx = (px - e.x).signum();
            let dy = (py - e.y).signum();
            let options = [(dx, 0), (0, dy), (-dx, 0), (0, -dy)];
            for (mx, my) in options {
                if mx == 0 && my == 0 {
                    continue;
                }
                let (nx, ny) = (e.x + mx, e.y + my);
                if !wall_at(nx, ny) {
                    e.x = nx;
                    e.y = ny;
                    break;
                }
            }
            if e.x == px && e.y == py {
                touch_hits += 1;
            }
        }
        if touch_hits > 0 {
            self.hp -= touch_hits * 2;
            if self.hp <= 0 {
                self.hp = 0;
                self.over = true;
            }
        }
    }
    fn next_floor(&mut self) {
        self.floor_level += 1;
        self.won = false;
        self.hp = (self.hp + 10).min(40);
        self.load_level();
    }
}

impl Clone for Game {
    fn clone(&self) -> Self {
        Game {
            walls: self.walls.clone(),
            player: self.player,
            facing: self.facing,
            enemies: self.enemies.clone(),
            chest: self.chest,
            potions: self.potions.clone(),
            hp: self.hp,
            score: self.score,
            floor_level: self.floor_level,
            enemy_timer: self.enemy_timer,
            rng: Rng(self.rng.0),
            over: self.over,
            won: self.won,
        }
    }
}

fn load_tex(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory(TILEMAP_PNG).ok()?;
    let rgba = img.to_rgba8();
    let color = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], &rgba.into_raw());
    Some(ctx.load_texture("dungeon-tilemap", color, egui::TextureOptions::default()))
}

fn tile_uv(index: usize) -> egui::Rect {
    let col = (index % 12) as f32;
    let row = (index / 12) as f32;
    egui::Rect::from_min_max(
        egui::pos2(col / 12.0, row / 11.0),
        egui::pos2((col + 1.0) / 12.0, (row + 1.0) / 11.0),
    )
}

struct DungeonApp {
    game: Game,
    playing: bool,
    last_frame: Instant,
    tex: Option<egui::TextureHandle>,
    move_cd: f32,
}

impl eframe::App for DungeonApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.tex.is_none() {
            self.tex = load_tex(ctx);
        }
        let mut dir: Option<(i32, i32)> = None;
        let mut do_attack = false;
        ctx.input(|i| {
            if i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::A) {
                dir = Some((-1, 0));
            } else if i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::D) {
                dir = Some((1, 0));
            } else if i.key_pressed(egui::Key::ArrowUp) || i.key_pressed(egui::Key::W) {
                dir = Some((0, -1));
            } else if i.key_pressed(egui::Key::ArrowDown) || i.key_pressed(egui::Key::S) {
                dir = Some((0, 1));
            }
            if i.key_pressed(egui::Key::Space) {
                do_attack = true;
            }
        });
        if self.playing {
            let dt = self.last_frame.elapsed().as_secs_f32().min(0.05);
            self.last_frame = Instant::now();
            self.move_cd -= dt;
            if let Some((dx, dy)) = dir {
                if self.move_cd <= 0.0 {
                    self.game.try_move(dx, dy);
                    self.move_cd = 0.14;
                }
            }
            if do_attack {
                self.game.attack();
            }
            self.game.step_enemies(dt);
            if self.game.over {
                self.playing = false;
            }
            ctx.request_repaint_after(Duration::from_millis(50));
        } else {
            self.last_frame = Instant::now();
        }

        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("⚔️ Dungeon Crawler");
                ui.label(format!("Lantai: {}", self.game.floor_level));
                ui.label(format!("Skor: {}", self.game.score));
                ui.label(format!("HP: {}", self.game.hp));
                ui.label(format!("Musuh: {}", self.game.enemies.len()));
                if ui.button(if self.playing { "⏸ Jeda" } else { "▶ Jalan" }).clicked() && !self.game.over {
                    self.playing = !self.playing;
                    self.last_frame = Instant::now();
                }
                if ui.button("🎲 Ulang").clicked() {
                    self.game = Game::new(31);
                    self.playing = false;
                }
                if self.game.won && ui.button("⬇ Lantai berikutnya").clicked() {
                    self.game.next_floor();
                }
            });
            if self.game.over {
                ui.label(egui::RichText::new("💀 GAME OVER — klik Ulang.").color(egui::Color32::RED).strong());
            } else if self.game.won {
                ui.label(egui::RichText::new("🏆 Peti ditemukan! Klik Lantai berikutnya.").color(egui::Color32::GREEN).strong());
            } else {
                ui.label("WASD/panah bergerak · SPACE menyerang ke arah hadap · capai peti 🧰 · sprite: Kenney Tiny Dungeon (CC0).");
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(MAP_W as f32 * CELL, MAP_H as f32 * CELL), egui::Sense::hover());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 4.0, egui::Color32::BLACK);
                let draw_tile = |painter: &egui::Painter, x: i32, y: i32, tile: usize, fallback: egui::Color32| {
                    let dest = egui::Rect::from_min_size(
                        rect.min + egui::vec2(x as f32 * CELL, y as f32 * CELL),
                        egui::vec2(CELL, CELL),
                    );
                    match &self.tex {
                        Some(t) => {
                            painter.image(t.id(), dest, tile_uv(tile), egui::Color32::WHITE);
                        }
                        None => {
                            painter.rect_filled(dest, 3.0, fallback);
                        }
                    }
                };
                for y in 0..MAP_H as i32 {
                    for x in 0..MAP_W as i32 {
                        let tl = if self.game.is_wall(x, y) { TILE_WALL } else { TILE_FLOOR };
                        draw_tile(&painter, x, y, tl, if self.game.is_wall(x, y) { egui::Color32::GRAY } else { egui::Color32::from_rgb(120, 90, 60) });
                    }
                }
                for &(px, py) in &self.game.potions.clone() {
                    draw_tile(&painter, px, py, TILE_POTION, egui::Color32::RED);
                }
                draw_tile(&painter, self.game.chest.0, self.game.chest.1, TILE_CHEST, egui::Color32::from_rgb(200, 160, 60));
                for e in self.game.enemies.clone() {
                    let tile = match e.kind % 3 {
                        0 => TILE_SLIME,
                        1 => TILE_SKELETON,
                        _ => TILE_BEAST,
                    };
                    draw_tile(&painter, e.x, e.y, tile, egui::Color32::GREEN);
                }
                draw_tile(&painter, self.game.player.0, self.game.player.1, TILE_HERO, egui::Color32::from_rgb(70, 200, 255));
                ui.horizontal(|ui| {
                    if ui.button("◀").clicked() {
                        self.game.try_move(-1, 0);
                    }
                    if ui.button("▲").clicked() {
                        self.game.try_move(0, -1);
                    }
                    if ui.button("⚔ Serang").clicked() {
                        self.game.attack();
                    }
                    if ui.button("▼").clicked() {
                        self.game.try_move(0, 1);
                    }
                    if ui.button("▶").clicked() {
                        self.game.try_move(1, 0);
                    }
                });
            });
        });
    }
}

fn main() {
    let a = args();
    let seed: u64 = flag_value(&a, "--seed").and_then(|v| v.parse().ok()).unwrap_or(31);
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("dungeon-crawler-gui [--seed N] — roguelike tile Kenney Tiny Dungeon CC0. --smoke simulasi.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut g = Game::new(seed);
        let enemies0 = g.enemies.len();
        // jalan sederhana ke kanan/bawah bergantian + serang
        for step in 0..120usize {
            let dir = [(1, 0), (0, 1), (-1, 0), (0, -1)][step / 12 % 4];
            g.try_move(dir.0, dir.1);
            if step % 3 == 0 {
                g.attack();
            }
            g.step_enemies(0.5);
            if g.over || g.won {
                break;
            }
        }
        println!(
            "smoke: lantai {} mulai {enemies0} musuh, kini {} musuh, skor {}, HP {}, posisi {:?}, menang={}",
            g.floor_level,
            g.enemies.len(),
            g.score,
            g.hp,
            g.player,
            g.won
        );
        return;
    }
    let app = DungeonApp {
        game: Game::new(seed),
        playing: false,
        last_frame: Instant::now(),
        tex: None,
        move_cd: 0.0,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([920.0, 700.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Dungeon Crawler", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_and_fights() {
        let mut g = Game::new(2);
        let start = g.player;
        g.try_move(1, 0);
        g.try_move(0, 1);
        assert_ne!(g.player, start);
        for _ in 0..20 {
            g.step_enemies(0.5);
        }
        assert!(g.hp <= 30);
    }
}
