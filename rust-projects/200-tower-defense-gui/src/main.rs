//! Tower Defense GUI — tahan gelombang musuh yang berjalan di jalur berkelok.
//! Jenis menara: Panah (cepat), Meriam (area), Beku (melambatkan).
//! Klik sel kosong untuk membangun; klik menara untuk info/jual. Uang dari kill.
//! Contoh: tower-defense-gui [--smoke]

use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, Rng};

const FIELD_W: f32 = 800.0;
const FIELD_H: f32 = 520.0;
const CELL: f32 = 40.0;
const COLS: usize = 20;
const ROWS: usize = 13;

// jalur: titik tengah sel (kolom, baris) -> koordinat piksel
const WAYPOINT_CELLS: [(f32, f32); 7] = [
    (-0.5, 2.5),
    (5.5, 2.5),
    (5.5, 9.5),
    (11.5, 9.5),
    (11.5, 4.5),
    (16.5, 4.5),
    (20.5, 4.5),
];

fn cell_center(cx: f32, cy: f32) -> (f32, f32) {
    (cx * CELL + CELL / 2.0, cy * CELL + CELL / 2.0)
}

#[derive(Clone, Copy, PartialEq)]
enum TowerKind {
    Arrow,
    Cannon,
    Frost,
}

struct TowerDef {
    name: &'static str,
    cost: i64,
    range: f32,
    damage: f64,
    cooldown: f32,
    color: (u8, u8, u8),
}

fn tower_def(kind: TowerKind) -> TowerDef {
    match kind {
        TowerKind::Arrow => TowerDef { name: "Panah", cost: 50, range: 120.0, damage: 12.0, cooldown: 0.45, color: (120, 210, 255) },
        TowerKind::Cannon => TowerDef { name: "Meriam", cost: 120, range: 105.0, damage: 45.0, cooldown: 1.4, color: (255, 170, 90) },
        TowerKind::Frost => TowerDef { name: "Beku", cost: 80, range: 110.0, damage: 4.0, cooldown: 0.8, color: (170, 240, 255) },
    }
}

#[derive(Clone)]
struct Tower {
    kind: TowerKind,
    cx: usize,
    cy: usize,
    cd: f32,
}

#[derive(Clone)]
struct Enemy {
    hp: f64,
    max_hp: f64,
    speed: f32,       // piksel/detik dasar
    slow_factor: f32, // 1 = normal, <1 melambat
    slow_timer: f32,
    dist: f32,        // jarak tempuh sepanjang jalur
    reward: i64,
}

#[derive(Clone)]
struct Projectile {
    x: f32,
    y: f32,
    target_dist: f32, // dist musuh saat ditembak (homing sederhana via posisi terakhir disimpan di tx,ty)
    tx: f32,
    ty: f32,
    damage: f64,
    kind: TowerKind,
    enemy_idx: usize,
}

fn path_points() -> Vec<(f32, f32)> {
    WAYPOINT_CELLS.iter().map(|&(cx, cy)| cell_center(cx, cy)).collect()
}

fn path_length() -> f32 {
    let pts = path_points();
    pts.windows(2).map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt()).sum()
}

fn pos_at_dist(dist: f32) -> (f32, f32) {
    let pts = path_points();
    let mut remaining = dist.max(0.0);
    for w in pts.windows(2) {
        let seg_len = ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt();
        if remaining <= seg_len {
            let t = if seg_len > 0.0 { remaining / seg_len } else { 0.0 };
            return (w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t);
        }
        remaining -= seg_len;
    }
    *pts.last().unwrap_or(&(FIELD_W, FIELD_H / 2.0))
}

fn on_path_cell(cx: usize, cy: usize) -> bool {
    // tandai sel yang dilewati jalur (perkiraan: titik tengah sel dekat garis jalur)
    let (px, py) = cell_center(cx as f32, cy as f32);
    let pts = path_points();
    for w in pts.windows(2) {
        // jarak titik ke segmen
        let (x1, y1) = w[0];
        let (x2, y2) = w[1];
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len2 = dx * dx + dy * dy;
        let t = if len2 > 0.0 { (((px - x1) * dx + (py - y1) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
        let qx = x1 + dx * t;
        let qy = y1 + dy * t;
        if (px - qx).powi(2) + (py - qy).powi(2) <= (CELL * 0.55).powi(2) {
            return true;
        }
    }
    false
}

struct TdGame {
    towers: Vec<Tower>,
    enemies: Vec<Enemy>,
    projectiles: Vec<Projectile>,
    money: i64,
    lives: i32,
    wave: u32,
    spawn_left: u32,
    spawn_timer: f32,
    rng: Rng,
    over: bool,
    kills: usize,
}

impl Clone for TdGame {
    fn clone(&self) -> Self {
        TdGame {
            towers: self.towers.clone(),
            enemies: self.enemies.clone(),
            projectiles: self.projectiles.clone(),
            money: self.money,
            lives: self.lives,
            wave: self.wave,
            spawn_left: self.spawn_left,
            spawn_timer: self.spawn_timer,
            rng: Rng(self.rng.0),
            over: self.over,
            kills: self.kills,
        }
    }
}

impl TdGame {
    fn new(seed: u64) -> Self {
        TdGame {
            towers: Vec::new(),
            enemies: Vec::new(),
            projectiles: Vec::new(),
            money: 180,
            lives: 20,
            wave: 0,
            spawn_left: 0,
            spawn_timer: 0.0,
            rng: Rng::new(seed),
            over: false,
            kills: 0,
        }
    }
    fn start_wave(&mut self) {
        if self.spawn_left > 0 || self.over {
            return;
        }
        self.wave += 1;
        self.spawn_left = 8 + self.wave * 2;
        self.spawn_timer = 0.0;
    }
    fn place(&mut self, kind: TowerKind, cx: usize, cy: usize) -> Result<String, String> {
        if cx >= COLS || cy >= ROWS {
            return Err("sel di luar arena".into());
        }
        if on_path_cell(cx, cy) {
            return Err("tidak bisa membangun di jalur musuh".into());
        }
        if self.towers.iter().any(|t| t.cx == cx && t.cy == cy) {
            return Err("sel sudah ada menara".into());
        }
        let def = tower_def(kind);
        if self.money < def.cost {
            return Err(format!("uang tidak cukup (perlu {} koin)", def.cost));
        }
        self.money -= def.cost;
        self.towers.push(Tower { kind, cx, cy, cd: 0.0 });
        Ok(format!("{} dibangun di ({cx},{cy})", def.name))
    }
    fn sell(&mut self, cx: usize, cy: usize) -> Result<String, String> {
        if let Some(pos) = self.towers.iter().position(|t| t.cx == cx && t.cy == cy) {
            let t = self.towers.remove(pos);
            let refund = tower_def(t.kind).cost * 7 / 10;
            self.money += refund;
            Ok(format!("Menara dijual +{} koin", refund))
        } else {
            Err("tidak ada menara di sel itu".into())
        }
    }
    fn spawn_enemy(&mut self) {
        let hp = 30.0 * (1.0 + (self.wave as f64 - 1.0) * 0.45) + (self.rng.next_u64() % 10) as f64;
        self.enemies.push(Enemy {
            hp,
            max_hp: hp,
            speed: 42.0 + (self.rng.next_u64() % 16) as f32,
            slow_factor: 1.0,
            slow_timer: 0.0,
            dist: 0.0,
            reward: 8 + (self.wave as i64) / 2,
        });
    }
    fn step(&mut self, dt: f32) {
        if self.over {
            return;
        }
        // spawn
        if self.spawn_left > 0 {
            self.spawn_timer -= dt;
            if self.spawn_timer <= 0.0 {
                self.spawn_timer = 0.8;
                self.spawn_left -= 1;
                self.spawn_enemy();
            }
        }
        let total_len = path_length();
        // gerak musuh
        let mut i = 0;
        while i < self.enemies.len() {
            let slow = if self.enemies[i].slow_timer > 0.0 { self.enemies[i].slow_factor } else { 1.0 };
            self.enemies[i].slow_timer = (self.enemies[i].slow_timer - dt).max(0.0);
            self.enemies[i].dist += self.enemies[i].speed * slow * dt;
            if self.enemies[i].hp <= 0.0 {
                self.money += self.enemies[i].reward;
                self.kills += 1;
                self.enemies.remove(i);
                continue;
            }
            if self.enemies[i].dist >= total_len {
                self.enemies.remove(i);
                self.lives -= 1;
                if self.lives <= 0 {
                    self.over = true;
                    return;
                }
                continue;
            }
            i += 1;
        }
        // menara menembak: target musuh terjauh dalam jangkauan
        for ti in 0..self.towers.len() {
            self.towers[ti].cd -= dt;
            if self.towers[ti].cd > 0.0 {
                continue;
            }
            let (kind, cx, cy) = (self.towers[ti].kind, self.towers[ti].cx, self.towers[ti].cy);
            let def = tower_def(kind);
            let (tx, ty) = cell_center(cx as f32, cy as f32);
            let mut best: Option<usize> = None;
            let mut best_dist = -1.0f32;
            for (ei, e) in self.enemies.iter().enumerate() {
                let (ex, ey) = pos_at_dist(e.dist);
                let d = ((ex - tx).powi(2) + (ey - ty).powi(2)).sqrt();
                if d <= def.range && e.dist > best_dist {
                    best_dist = e.dist;
                    best = Some(ei);
                }
            }
            if let Some(ei) = best {
                let (ex, ey) = pos_at_dist(self.enemies[ei].dist);
                self.towers[ti].cd = def.cooldown;
                self.projectiles.push(Projectile {
                    x: tx,
                    y: ty,
                    target_dist: self.enemies[ei].dist,
                    tx: ex,
                    ty: ey,
                    damage: def.damage,
                    kind,
                    enemy_idx: ei,
                });
            }
        }
        // proyektil bergerak ke posisi target saat ditembak (cukup cepat)
        let mut pi = 0;
        while pi < self.projectiles.len() {
            let p = &mut self.projectiles[pi];
            let dx = p.tx - p.x;
            let dy = p.ty - p.y;
            let d = (dx * dx + dy * dy).sqrt();
            let step = 520.0 * dt;
            if d <= step.max(1.0) {
                let (kind, damage, tx, ty) = (p.kind, p.damage, p.tx, p.ty);
                self.projectiles.remove(pi);
                self.apply_hit(kind, damage, tx, ty);
                continue;
            }
            p.x += dx / d * step;
            p.y += dy / d * step;
            pi += 1;
        }
    }
    fn apply_hit(&mut self, kind: TowerKind, damage: f64, tx: f32, ty: f32) {
        match kind {
            TowerKind::Cannon => {
                for e in &mut self.enemies {
                    let (ex, ey) = pos_at_dist(e.dist);
                    let d = ((ex - tx).powi(2) + (ey - ty).powi(2)).sqrt();
                    if d <= 62.0 {
                        e.hp -= damage * (1.0 - d as f64 / 62.0 * 0.5);
                    }
                }
            }
            TowerKind::Frost => {
                let mut best: Option<usize> = None;
                let mut best_d = f32::MAX;
                for (ei, e) in self.enemies.iter().enumerate() {
                    let (ex, ey) = pos_at_dist(e.dist);
                    let d = ((ex - tx).powi(2) + (ey - ty).powi(2)).sqrt();
                    if d < best_d {
                        best_d = d;
                        best = Some(ei);
                    }
                }
                if let Some(ei) = best {
                    if best_d <= 30.0 {
                        self.enemies[ei].hp -= damage;
                        self.enemies[ei].slow_factor = 0.45;
                        self.enemies[ei].slow_timer = 1.6;
                    }
                }
            }
            TowerKind::Arrow => {
                let mut best: Option<usize> = None;
                let mut best_d = f32::MAX;
                for (ei, e) in self.enemies.iter().enumerate() {
                    let (ex, ey) = pos_at_dist(e.dist);
                    let d = ((ex - tx).powi(2) + (ey - ty).powi(2)).sqrt();
                    if d < best_d {
                        best_d = d;
                        best = Some(ei);
                    }
                }
                if let Some(ei) = best {
                    if best_d <= 30.0 {
                        self.enemies[ei].hp -= damage;
                    }
                }
            }
        }
    }
}

struct TdApp {
    game: TdGame,
    selected_kind: TowerKind,
    playing: bool,
    speed: f32,
    last_frame: Instant,
    hover_cell: Option<(usize, usize)>,
    status: String,
}

impl eframe::App for TdApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.playing && !self.game.over {
            let dt = self.last_frame.elapsed().as_secs_f32().min(0.05) * self.speed;
            self.last_frame = Instant::now();
            self.game.step(dt);
            ctx.request_repaint_after(Duration::from_millis(33));
        } else {
            self.last_frame = Instant::now();
        }
        let money = self.game.money;
        let lives_now = self.game.lives;
        let wave_now = self.game.wave;
        let kills_now = self.game.kills;
        let is_over = self.game.over;
        let mut do_start = false;
        let mut do_reset = false;
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🏰 Tower Defense");
                ui.label(format!("💰 {money} koin"));
                ui.label(format!("♥ Nyawa: {lives_now}"));
                ui.label(format!("Gelombang: {wave_now}"));
                ui.label(format!("Kill: {kills_now}"));
                if ui.button(if self.playing { "⏸ Jeda" } else { "▶ Jalan" }).clicked() && !is_over {
                    self.playing = !self.playing;
                    self.last_frame = Instant::now();
                }
                if ui.button("🌊 Gelombang berikut").clicked() {
                    do_start = true;
                }
                if ui.button("🎲 Ulang").clicked() {
                    do_reset = true;
                }
                ui.label("Kecepatan:");
                for s in [1.0f32, 2.0] {
                    if ui.selectable_label(self.speed == s, format!("{s:.0}x")).clicked() {
                        self.speed = s;
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Menara:");
                for kind in [TowerKind::Arrow, TowerKind::Cannon, TowerKind::Frost] {
                    let def = tower_def(kind);
                    if ui.selectable_label(self.selected_kind == kind, format!("{} ({}🪙)", def.name, def.cost)).clicked() {
                        self.selected_kind = kind;
                    }
                }
                ui.label(&self.status);
            });
            if is_over {
                ui.label(egui::RichText::new("💀 Kalah — klik Ulang untuk mencoba lagi.").color(egui::Color32::RED).strong());
            } else {
                ui.label("Klik sel kosong untuk membangun. Klik menara yang ada untuk menjualnya (refund 70%).");
            }
        });
        if do_reset {
            self.game = TdGame::new(9);
            self.playing = false;
        }
        if do_start {
            self.game.start_wave();
            self.playing = true;
            self.last_frame = Instant::now();
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            let g = self.game.clone();
            ui.vertical_centered(|ui| {
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(FIELD_W, FIELD_H), egui::Sense::click());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(26, 34, 24));
                // grid
                for cx in 0..=COLS {
                    let x = rect.left() + cx as f32 * CELL;
                    painter.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 18)));
                }
                for cy in 0..=ROWS {
                    let y = rect.top() + cy as f32 * CELL;
                    painter.line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)], egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 18)));
                }
                // jalur
                let pts = path_points();
                for w in pts.windows(2) {
                    painter.line_segment(
                        [rect.min + egui::vec2(w[0].0, w[0].1), rect.min + egui::vec2(w[1].0, w[1].1)],
                        egui::Stroke::new(CELL * 0.82, egui::Color32::from_rgb(150, 120, 80)),
                    );
                }
                // hover preview
                if let Some(pos) = resp.hover_pos() {
                    let cx = ((pos.x - rect.left()) / CELL).floor() as i32;
                    let cy = ((pos.y - rect.top()) / CELL).floor() as i32;
                    if cx >= 0 && cy >= 0 && (cx as usize) < COLS && (cy as usize) < ROWS {
                        self.hover_cell = Some((cx as usize, cy as usize));
                        let (hx, hy) = cell_center(cx as f32, cy as f32);
                        let def = tower_def(self.selected_kind);
                        painter.circle_stroke(
                            rect.min + egui::vec2(hx, hy),
                            def.range,
                            egui::Stroke::new(1.5, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 90)),
                        );
                    } else {
                        self.hover_cell = None;
                    }
                }
                // menara
                for t in &g.towers {
                    let (tx, ty) = cell_center(t.cx as f32, t.cy as f32);
                    let c = rect.min + egui::vec2(tx, ty);
                    let def = tower_def(t.kind);
                    let r = egui::Rect::from_center_size(c, egui::vec2(30.0, 30.0));
                    painter.rect_filled(r, 5.0, egui::Color32::from_rgb(def.color.0, def.color.1, def.color.2));
                    painter.circle_filled(c, 7.0, egui::Color32::from_rgb(20, 20, 20));
                }
                // musuh
                for e in &g.enemies {
                    let (ex, ey) = pos_at_dist(e.dist);
                    let p = rect.min + egui::vec2(ex, ey);
                    let col = if e.slow_timer > 0.0 { egui::Color32::from_rgb(140, 210, 255) } else { egui::Color32::from_rgb(230, 80, 80) };
                    painter.circle_filled(p, 12.0, col);
                    let frac = (e.hp / e.max_hp).clamp(0.0, 1.0) as f32;
                    let bar_w = 26.0;
                    painter.rect_filled(egui::Rect::from_min_size(p + egui::vec2(-bar_w / 2.0, -20.0), egui::vec2(bar_w * frac, 4.0)), 2.0, egui::Color32::GREEN);
                }
                // proyektil
                for p in &g.projectiles {
                    painter.circle_filled(rect.min + egui::vec2(p.x, p.y), 4.0, egui::Color32::from_rgb(255, 240, 160));
                }
                if resp.clicked() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let cx = ((pos.x - rect.left()) / CELL).floor() as i32;
                        let cy = ((pos.y - rect.top()) / CELL).floor() as i32;
                        if cx >= 0 && cy >= 0 && (cx as usize) < COLS && (cy as usize) < ROWS {
                            let (cxu, cyu) = (cx as usize, cy as usize);
                            if self.game.towers.iter().any(|t| t.cx == cxu && t.cy == cyu) {
                                self.status = match self.game.sell(cxu, cyu) {
                                    Ok(m) => m,
                                    Err(e) => e,
                                };
                            } else {
                                let kind = self.selected_kind;
                                self.status = match self.game.place(kind, cxu, cyu) {
                                    Ok(m) => m,
                                    Err(e) => e,
                                };
                            }
                        }
                    }
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let seed: u64 = flag_value(&a, "--seed").and_then(|v| v.parse().ok()).unwrap_or(9);
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("tower-defense-gui [--seed N] — tahan gelombang musuh dengan 3 jenis menara. --smoke simulasi.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut g = TdGame::new(seed);
        let placed = g.place(TowerKind::Arrow, 3, 4);
        println!("smoke: bangun menara panah -> {placed:?}, koin tersisa {}", g.money);
        g.start_wave();
        for _ in 0..600 {
            g.step(0.05);
            if g.over {
                break;
            }
        }
        println!(
            "smoke: gelombang {} selesai sebagian — kill {}, nyawa {}, musuh hidup {}, koin {}",
            g.wave,
            g.kills,
            g.lives,
            g.enemies.len(),
            g.money
        );
        return;
    }
    let app = TdApp {
        game: TdGame::new(seed),
        selected_kind: TowerKind::Arrow,
        playing: false,
        speed: 1.0,
        last_frame: Instant::now(),
        hover_cell: None,
        status: "Bangun menara lalu klik Gelombang berikut.".into(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([920.0, 760.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Tower Defense", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn place_and_fight() {
        let mut g = TdGame::new(4);
        assert!(g.place(TowerKind::Arrow, 3, 4).is_ok());
        assert!(g.place(TowerKind::Arrow, 5, 2).is_err()); // di jalur
        g.start_wave();
        for _ in 0..400 {
            g.step(0.05);
        }
        assert!(g.kills > 0 || g.lives < 20);
    }
}
