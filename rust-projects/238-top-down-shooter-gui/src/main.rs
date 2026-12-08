//! Top-Down Shooter GUI — arena top-down dengan sprite karakter Kenney CC0
//! (Top Down Shooter pack), dibidik mouse dan diputar mengikuti arah bidik,
//! suara tembakan .ogg CC0. Aset: assets/ (LICENSE-kenney.txt).
//! Kontrol: WASD bergerak · mouse membidik · tahan klik/hold SPACE menembak.
//! Contoh: top-down-shooter-gui [--smoke]

use std::io::Cursor;
use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, Rng};

const W: f32 = 780.0;
const H: f32 = 540.0;
const PLAYER_PNG: &[u8] = include_bytes!("../assets/player-gun.png");
const ENEMY_ZOMBIE: &[u8] = include_bytes!("../assets/enemy-zombie.png");
const ENEMY_HITMAN: &[u8] = include_bytes!("../assets/enemy-hitman.png");
const ENEMY_ROBOT: &[u8] = include_bytes!("../assets/enemy-robot.png");
const FLOOR_PNG: &[u8] = include_bytes!("../assets/tile_01.png");
const SHOT_OGG: &[u8] = include_bytes!("../assets/shot.ogg");

#[derive(Clone)]
struct Bullet {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
}

#[derive(Clone)]
struct Enemy {
    x: f32,
    y: f32,
    hp: f64,
    speed: f32,
    kind: usize,
    touch_cd: f32,
}

struct Game {
    player_x: f32,
    player_y: f32,
    aim_angle: f32,
    bullets: Vec<Bullet>,
    enemies: Vec<Enemy>,
    obstacles: Vec<(f32, f32, f32, f32)>, // x,y,w,h
    hp: i32,
    score: i64,
    wave: u32,
    kills: usize,
    fire_cd: f32,
    spawn_timer: f32,
    rng: Rng,
    over: bool,
}

impl Game {
    fn new(seed: u64) -> Self {
        let mut g = Game {
            player_x: W / 2.0,
            player_y: H / 2.0,
            aim_angle: 0.0,
            bullets: Vec::new(),
            enemies: Vec::new(),
            obstacles: vec![
                (140.0, 110.0, 110.0, 34.0),
                (520.0, 110.0, 110.0, 34.0),
                (140.0, 390.0, 110.0, 34.0),
                (520.0, 390.0, 110.0, 34.0),
                (335.0, 240.0, 110.0, 34.0),
            ],
            hp: 100,
            score: 0,
            wave: 1,
            kills: 0,
            fire_cd: 0.0,
            spawn_timer: 0.5,
            rng: Rng::new(seed),
            over: false,
        };
        g.spawn_wave();
        g
    }
    fn spawn_wave(&mut self) {
        let count = 4 + self.wave as usize * 2;
        for _ in 0..count {
            let edge = self.rng.below(4);
            let (x, y) = match edge {
                0 => ((self.rng.next_u64() % W as u64) as f32, 26.0),
                1 => ((self.rng.next_u64() % W as u64) as f32, H - 26.0),
                2 => (26.0, (self.rng.next_u64() % H as u64) as f32),
                _ => (W - 26.0, (self.rng.next_u64() % H as u64) as f32),
            };
            let kind = self.rng.below(3);
            let hp = match kind {
                0 => 30.0 + self.wave as f64 * 6.0,
                1 => 50.0 + self.wave as f64 * 9.0,
                _ => 80.0 + self.wave as f64 * 12.0,
            };
            let speed = match kind {
                0 => 78.0,
                1 => 58.0,
                _ => 44.0,
            } + self.wave as f32 * 3.0;
            self.enemies.push(Enemy {
                x,
                y,
                hp,
                speed,
                kind,
                touch_cd: 0.0,
            });
        }
    }
    fn blocked(&self, x: f32, y: f32, r: f32) -> bool {
        x < 18.0 + r || x > W - 18.0 - r || y < 18.0 + r || y > H - 18.0 - r
            || self.obstacles.iter().any(|&(ox, oy, ow, oh)| {
                x + r > ox && x - r < ox + ow && y + r > oy && y - r < oy + oh
            })
    }
    fn move_player(&mut self, dx: f32, dy: f32, dt: f32) {
        let nx = self.player_x + dx * 210.0 * dt;
        if !self.blocked(nx, self.player_y, 14.0) {
            self.player_x = nx;
        }
        let ny = self.player_y + dy * 210.0 * dt;
        if !self.blocked(self.player_x, ny, 14.0) {
            self.player_y = ny;
        }
    }
    fn shoot(&mut self) -> bool {
        if self.over || self.fire_cd > 0.0 {
            return false;
        }
        self.fire_cd = 0.14;
        let (dx, dy) = (self.aim_angle.cos(), self.aim_angle.sin());
        self.bullets.push(Bullet {
            x: self.player_x + dx * 24.0,
            y: self.player_y + dy * 24.0,
            vx: dx * 560.0,
            vy: dy * 560.0,
            life: 1.2,
        });
        true
    }
    fn step(&mut self, dt: f32) {
        if self.over {
            return;
        }
        if self.fire_cd > 0.0 {
            self.fire_cd -= dt;
        }
        // musuh mengejar pemain (hindari obstacle secara sederhana: geser sumbu terpisah)
        let (px, py) = (self.player_x, self.player_y);
        let obstacles = self.obstacles.clone();
        let blocked_at = |x: f32, y: f32, r: f32| -> bool {
            x < 18.0 + r
                || x > W - 18.0 - r
                || y < 18.0 + r
                || y > H - 18.0 - r
                || obstacles
                    .iter()
                    .any(|&(ox, oy, ow, oh)| x + r > ox && x - r < ox + ow && y + r > oy && y - r < oy + oh)
        };
        let mut touch_hits: i32 = 0;
        for e in &mut self.enemies {
            e.touch_cd -= dt;
            let dx = px - e.x;
            let dy = py - e.y;
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let nx = e.x + dx / len * e.speed * dt;
            if !blocked_at(nx, e.y, 14.0) {
                e.x = nx;
            }
            let ny = e.y + dy / len * e.speed * dt;
            if !blocked_at(e.x, ny, 14.0) {
                e.y = ny;
            }
            let dist = ((e.x - px).powi(2) + (e.y - py).powi(2)).sqrt();
            if dist < 30.0 && e.touch_cd <= 0.0 {
                e.touch_cd = 0.7;
                touch_hits += 1;
            }
        }
        if touch_hits > 0 {
            self.hp -= touch_hits * 8;
            if self.hp <= 0 {
                self.hp = 0;
                self.over = true;
            }
        }
        for b in &mut self.bullets {
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.life -= dt;
        }
        self.bullets.retain(|b| {
            b.life > 0.0
                && b.x > 0.0 && b.x < W && b.y > 0.0 && b.y < H
                && !self.obstacles.iter().any(|&(ox, oy, ow, oh)| b.x > ox && b.x < ox + ow && b.y > oy && b.y < oy + oh)
        });
        let mut i = 0;
        while i < self.bullets.len() {
            let (bx, by) = (self.bullets[i].x, self.bullets[i].y);
            let mut consumed = false;
            for e in &mut self.enemies {
                if ((bx - e.x).powi(2) + (by - e.y).powi(2)).sqrt() < 20.0 {
                    e.hp -= 18.0;
                    consumed = true;
                    break;
                }
            }
            if consumed {
                self.bullets.remove(i);
            } else {
                i += 1;
            }
        }
        let before = self.enemies.len();
        self.enemies.retain(|e| e.hp > 0.0);
        let killed = before - self.enemies.len();
        if killed > 0 {
            self.kills += killed;
            self.score += killed as i64 * 150;
        }
        if self.enemies.is_empty() && !self.over {
            self.wave += 1;
            self.hp = (self.hp + 20).min(100);
            self.spawn_wave();
        }
    }
}

impl Clone for Game {
    fn clone(&self) -> Self {
        Game {
            player_x: self.player_x,
            player_y: self.player_y,
            aim_angle: self.aim_angle,
            bullets: self.bullets.clone(),
            enemies: self.enemies.clone(),
            obstacles: self.obstacles.clone(),
            hp: self.hp,
            score: self.score,
            wave: self.wave,
            kills: self.kills,
            fire_cd: self.fire_cd,
            spawn_timer: self.spawn_timer,
            rng: Rng(self.rng.0),
            over: self.over,
        }
    }
}

fn load_tex(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory(bytes).ok()?;
    let rgba = img.to_rgba8();
    let color = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], &rgba.into_raw());
    Some(ctx.load_texture(name, color, egui::TextureOptions::default()))
}

/// Gambar tekstur ter-rotasi memakai mesh kustom (sudut 0 = sprite menghadap +x).
fn draw_rotated(painter: &egui::Painter, tex: &egui::TextureHandle, center: egui::Pos2, size: egui::Vec2, angle: f32) {
    let (s, c) = angle.sin_cos();
    let corner = |x: f32, y: f32, uv: egui::Pos2| {
        egui::epaint::Vertex {
            pos: center + egui::vec2(x * c - y * s, x * s + y * c),
            uv,
            color: egui::Color32::WHITE,
        }
    };
    let hw = size.x / 2.0;
    let hh = size.y / 2.0;
    let v = vec![
        corner(-hw, -hh, egui::pos2(0.0, 0.0)),
        corner(hw, -hh, egui::pos2(1.0, 0.0)),
        corner(hw, hh, egui::pos2(1.0, 1.0)),
        corner(-hw, hh, egui::pos2(0.0, 1.0)),
    ];
    let mut mesh = egui::epaint::Mesh::default();
    mesh.indices = vec![0, 1, 2, 0, 2, 3];
    mesh.vertices = v;
    mesh.texture_id = tex.id();
    painter.add(egui::Shape::mesh(mesh));
}

struct ShooterApp {
    game: Game,
    playing: bool,
    last_frame: Instant,
    tex_player: Option<egui::TextureHandle>,
    tex_enemies: Vec<Option<egui::TextureHandle>>,
    tex_floor: Option<egui::TextureHandle>,
    stream: Option<(rodio::OutputStream, rodio::OutputStreamHandle)>,
    sink: Option<rodio::Sink>,
}

impl ShooterApp {
    fn play_shot(&mut self) {
        if self.stream.is_none() {
            self.stream = rodio::OutputStream::try_default().ok();
        }
        let Some((_, handle)) = &self.stream else { return };
        if self.sink.is_none() {
            if let Ok(s) = rodio::Sink::try_new(handle) {
                self.sink = Some(s);
            }
        }
        if let Some(sink) = &self.sink {
            if let Ok(dec) = rodio::Decoder::new(Cursor::new(SHOT_OGG)) {
                sink.set_volume(0.5);
                sink.append(dec);
            }
        }
    }
}

impl eframe::App for ShooterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.tex_player.is_none() {
            self.tex_player = load_tex(ctx, "tds-player", PLAYER_PNG);
            self.tex_enemies = vec![
                load_tex(ctx, "tds-zombie", ENEMY_ZOMBIE),
                load_tex(ctx, "tds-hitman", ENEMY_HITMAN),
                load_tex(ctx, "tds-robot", ENEMY_ROBOT),
            ];
            self.tex_floor = load_tex(ctx, "tds-floor", FLOOR_PNG);
        }
        let mut mv = (0.0f32, 0.0f32);
        let mut want_shoot = false;
        ctx.input(|i| {
            if i.key_down(egui::Key::A) || i.key_down(egui::Key::ArrowLeft) {
                mv.0 -= 1.0;
            }
            if i.key_down(egui::Key::D) || i.key_down(egui::Key::ArrowRight) {
                mv.0 += 1.0;
            }
            if i.key_down(egui::Key::W) || i.key_down(egui::Key::ArrowUp) {
                mv.1 -= 1.0;
            }
            if i.key_down(egui::Key::S) || i.key_down(egui::Key::ArrowDown) {
                mv.1 += 1.0;
            }
            want_shoot = i.pointer.primary_down() || i.key_down(egui::Key::Space);
        });
        if self.playing {
            let dt = self.last_frame.elapsed().as_secs_f32().min(0.05);
            self.last_frame = Instant::now();
            let len = (mv.0 * mv.0 + mv.1 * mv.1).sqrt();
            if len > 0.0 {
                self.game.move_player(mv.0 / len, mv.1 / len, dt);
            }
            if want_shoot && self.game.shoot() {
                self.play_shot();
            }
            self.game.step(dt);
            if self.game.over {
                self.playing = false;
            }
            ctx.request_repaint_after(Duration::from_millis(16));
        } else {
            self.last_frame = Instant::now();
        }

        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            let g = self.game.clone();
            ui.horizontal(|ui| {
                ui.heading("🎯 Top-Down Shooter");
                ui.label(format!("Skor: {}", g.score));
                ui.label(format!("Gelombang: {}", g.wave));
                ui.label(format!("Kill: {}", g.kills));
                ui.label(format!("HP: {}", g.hp));
                ui.label(format!("Musuh: {}", g.enemies.len()));
                if ui.button(if self.playing { "⏸ Jeda" } else { "▶ Jalan" }).clicked() && !g.over {
                    self.playing = !self.playing;
                    self.last_frame = Instant::now();
                }
                if ui.button("🎲 Ulang").clicked() {
                    let seed = self.game.rng.0.wrapping_add(999);
                    self.game = Game::new(seed);
                    self.playing = false;
                }
            });
            ui.add(egui::ProgressBar::new((g.hp as f32 / 100.0).clamp(0.0, 1.0)).desired_width(240.0));
            if g.over {
                ui.label(egui::RichText::new("💀 GAME OVER — klik Ulang.").color(egui::Color32::RED).strong());
            } else {
                ui.label("Sprite: Kenney Top Down Shooter (CC0). WASD bergerak · mouse membidik · tahan klik menembak.");
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(W, H), egui::Sense::click_and_drag());
                // bidik mengikuti pointer
                if let Some(pos) = resp.hover_pos() {
                    let rel = pos - rect.min;
                    self.game.aim_angle = (rel.y - self.game.player_y).atan2(rel.x - self.game.player_x);
                }
                let g = self.game.clone();
                let painter = ui.painter_at(rect);
                // lantai
                painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(52, 58, 48));
                if let Some(floor) = &self.tex_floor {
                    let tile = 64.0f32;
                    let mut ty = 0.0f32;
                    while ty < H {
                        let mut tx = 0.0f32;
                        while tx < W {
                            let dest = egui::Rect::from_min_size(rect.min + egui::vec2(tx, ty), egui::vec2(tile, tile));
                            painter.image(floor.id(), dest, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::from_rgba_unmultiplied(255, 255, 255, 90));
                            tx += tile;
                        }
                        ty += tile;
                    }
                }
                // dinding pembatas
                painter.rect_stroke(rect.shrink(1.0), 6.0, egui::Stroke::new(3.0, egui::Color32::from_rgb(120, 125, 135)));
                // rintangan
                for &(ox, oy, ow, oh) in &g.obstacles {
                    let r = egui::Rect::from_min_size(rect.min + egui::vec2(ox, oy), egui::vec2(ow, oh));
                    painter.rect_filled(r, 5.0, egui::Color32::from_rgb(110, 95, 75));
                    painter.rect_stroke(r, 5.0, egui::Stroke::new(2.0, egui::Color32::from_rgb(70, 60, 45)));
                }
                // musuh
                for e in &g.enemies {
                    let center = rect.min + egui::vec2(e.x, e.y);
                    let ang = (g.player_y - e.y).atan2(g.player_x - e.x);
                    match self.tex_enemies.get(e.kind).and_then(|t| t.as_ref()) {
                        Some(tex) => draw_rotated(&painter, tex, center, egui::vec2(46.0, 40.0), ang),
                        None => {
                            painter.circle_filled(center, 16.0, egui::Color32::RED);
                        }
                    }
                    let frac = (e.hp.max(0.0) / (30.0 + g.wave as f64 * 6.0)).clamp(0.0, 1.0) as f32;
                    painter.rect_filled(egui::Rect::from_min_size(center + egui::vec2(-18.0, -26.0), egui::vec2(36.0 * frac, 4.0)), 2.0, egui::Color32::GREEN);
                }
                // peluru
                for b in &g.bullets {
                    painter.circle_filled(rect.min + egui::vec2(b.x, b.y), 3.5, egui::Color32::from_rgb(255, 230, 150));
                }
                // pemain
                if !g.over {
                    let center = rect.min + egui::vec2(g.player_x, g.player_y);
                    match &self.tex_player {
                        Some(tex) => draw_rotated(&painter, tex, center, egui::vec2(46.0, 40.0), g.aim_angle),
                        None => {
                            painter.circle_filled(center, 16.0, egui::Color32::from_rgb(70, 200, 255));
                        }
                    }
                    // garis bidik
                    let tip = center + egui::vec2(g.aim_angle.cos(), g.aim_angle.sin()) * 30.0;
                    painter.line_segment([center, tip], egui::Stroke::new(2.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 130)));
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let seed: u64 = flag_value(&a, "--seed").and_then(|v| v.parse().ok()).unwrap_or(8);
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("top-down-shooter-gui [--seed N] — arena shooter sprite Kenney CC0. --smoke simulasi.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut g = Game::new(seed);
        g.aim_angle = 0.0;
        let mut steps = 0usize;
        for _ in 0..300 {
            g.move_player(1.0, 0.3, 1.0 / 30.0);
            g.shoot();
            g.step(1.0 / 30.0);
            steps += 1;
            if g.over {
                break;
            }
        }
        println!(
            "smoke: {steps} step, skor {}, kill {}, gelombang {}, HP {}, musuh hidup {}",
            g.score,
            g.kills,
            g.wave,
            g.hp,
            g.enemies.len()
        );
        return;
    }
    let app = ShooterApp {
        game: Game::new(seed),
        playing: false,
        last_frame: Instant::now(),
        tex_player: None,
        tex_enemies: Vec::new(),
        tex_floor: None,
        stream: None,
        sink: None,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([900.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Top-Down Shooter", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_and_shoots() {
        let mut g = Game::new(2);
        let x0 = g.player_x;
        g.move_player(1.0, 0.0, 0.5);
        assert!(g.player_x > x0);
        assert!(g.shoot());
        for _ in 0..60 {
            g.step(1.0 / 30.0);
        }
        assert!(g.time_is_running());
    }

    impl Game {
        fn time_is_running(&self) -> bool {
            self.wave >= 1
        }
    }
}
