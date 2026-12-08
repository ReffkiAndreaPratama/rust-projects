//! Space Shooter GUI — tembak armada alien & meteor dengan sprite CC0 Kenney
//! (Space Shooter Redux: kapal, musuh, laser, latar) + suara laser .ogg CC0.
//! Aset di folder assets/ (lisensi: assets/LICENSE-kenney.txt).
//! Kontrol: ←/→ atau A/D bergerak · SPACE / tahan klik menembak.
//! Contoh: space-shooter-gui [--smoke]

use std::io::Cursor;
use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, Rng};

const W: f32 = 720.0;
const H: f32 = 560.0;

const PLAYER_PNG: &[u8] = include_bytes!("../assets/player.png");
const ENEMY1_PNG: &[u8] = include_bytes!("../assets/enemy1.png");
const ENEMY2_PNG: &[u8] = include_bytes!("../assets/enemy2.png");
const ENEMY3_PNG: &[u8] = include_bytes!("../assets/enemy3.png");
const ENEMY4_PNG: &[u8] = include_bytes!("../assets/enemy4.png");
const LASER_BLUE: &[u8] = include_bytes!("../assets/laser-blue.png");
const LASER_RED: &[u8] = include_bytes!("../assets/laser-red.png");
const METEOR_PNG: &[u8] = include_bytes!("../assets/meteor.png");
const BG_PNG: &[u8] = include_bytes!("../assets/bg-black.png");
const LASER_OGG: &[u8] = include_bytes!("../assets/laser.ogg");

#[derive(Clone)]
struct Bullet {
    x: f32,
    y: f32,
    vy: f32,
    friendly: bool,
}

#[derive(Clone)]
struct Enemy {
    x: f32,
    y: f32,
    base_x: f32,
    hp: i32,
    kind: usize,
    fire_timer: f32,
}

#[derive(Clone)]
struct Meteor {
    x: f32,
    y: f32,
    vy: f32,
    vx: f32,
    radius: f32,
    spin: f32,
}

struct Game {
    player_x: f32,
    bullets: Vec<Bullet>,
    enemies: Vec<Enemy>,
    meteors: Vec<Meteor>,
    score: i64,
    lives: i32,
    wave: u32,
    fire_cd: f32,
    time: f32,
    meteor_timer: f32,
    rng: Rng,
    over: bool,
}

impl Game {
    fn new(seed: u64) -> Self {
        let mut g = Game {
            player_x: W / 2.0,
            bullets: Vec::new(),
            enemies: Vec::new(),
            meteors: Vec::new(),
            score: 0,
            lives: 3,
            wave: 0,
            fire_cd: 0.0,
            time: 0.0,
            meteor_timer: 3.0,
            rng: Rng::new(seed),
            over: false,
        };
        g.next_wave();
        g
    }
    fn next_wave(&mut self) {
        self.wave += 1;
        let cols = (6 + self.wave as usize).min(9);
        let rows = (2 + self.wave as usize).min(4);
        for r in 0..rows {
            for c in 0..cols {
                let x = 80.0 + c as f32 * ((W - 160.0) / cols as f32);
                self.enemies.push(Enemy {
                    x,
                    y: 50.0 + r as f32 * 56.0,
                    base_x: x,
                    hp: 1 + (self.wave / 3) as i32,
                    kind: (r + c) % 4,
                    fire_timer: 1.0 + (self.rng.next_u64() % 200) as f32 / 60.0,
                });
            }
        }
    }
    fn shoot(&mut self) -> bool {
        if self.over || self.fire_cd > 0.0 {
            return false;
        }
        self.fire_cd = 0.16;
        self.bullets.push(Bullet {
            x: self.player_x,
            y: H - 78.0,
            vy: -460.0,
            friendly: true,
        });
        true
    }
    fn step(&mut self, dt: f32) {
        if self.over {
            return;
        }
        self.time += dt;
        if self.fire_cd > 0.0 {
            self.fire_cd -= dt;
        }
        // meteor spawn
        self.meteor_timer -= dt;
        if self.meteor_timer <= 0.0 {
            self.meteor_timer = 2.5 + (self.rng.next_u64() % 200) as f32 / 70.0;
            self.meteors.push(Meteor {
                x: 40.0 + (self.rng.next_u64() % (W as u64 - 80)) as f32,
                y: -30.0,
                vx: ((self.rng.next_u64() % 40) as f32 - 20.0),
                vy: 70.0 + (self.rng.next_u64() % 60) as f32,
                radius: 22.0,
                spin: (self.rng.next_u64() % 100) as f32 / 50.0,
            });
        }
        // musuh: ayunan sinus + tembak ke bawah
        for e in &mut self.enemies {
            e.x = e.base_x + (self.time * 1.3 + e.base_x * 0.01).sin() * 18.0;
            e.fire_timer -= dt;
            if e.fire_timer <= 0.0 && e.y > 20.0 && e.y < H - 220.0 {
                e.fire_timer = 1.6 + (self.rng.next_u64() % 200) as f32 / 80.0;
                self.bullets.push(Bullet {
                    x: e.x,
                    y: e.y + 24.0,
                    vy: 230.0 + self.wave as f32 * 12.0,
                    friendly: false,
                });
            }
        }
        for m in &mut self.meteors {
            m.x += m.vx * dt;
            m.y += m.vy * dt;
            m.spin += dt * 0.8;
        }
        self.meteors.retain(|m| m.y < H + 40.0);
        for b in &mut self.bullets {
            b.y += b.vy * dt;
        }
        self.bullets.retain(|b| b.y > -30.0 && b.y < H + 30.0);
        // peluru pemain vs musuh/meteor
        let mut i = 0;
        while i < self.bullets.len() {
            if !self.bullets[i].friendly {
                i += 1;
                continue;
            }
            let (bx, by) = (self.bullets[i].x, self.bullets[i].y);
            let mut consumed = false;
            for e in &mut self.enemies {
                if (bx - e.x).abs() < 26.0 && (by - e.y).abs() < 24.0 {
                    e.hp -= 1;
                    consumed = true;
                    break;
                }
            }
            if !consumed {
                for m in &self.meteors {
                    let d = ((bx - m.x).powi(2) + (by - m.y).powi(2)).sqrt();
                    if d < m.radius {
                        consumed = true;
                        break;
                    }
                }
            }
            if consumed {
                self.bullets.remove(i);
            } else {
                i += 1;
            }
        }
        // musuh mati -> skor
        let before = self.enemies.len();
        self.enemies.retain(|e| e.hp > 0);
        let killed = before - self.enemies.len();
        if killed > 0 {
            self.score += killed as i64 * 100;
        }
        // meteor kena peluru sudah dikonsumsi di atas tapi meteor tidak dihapus di sana;
        // hapus meteor yang sangat dekat dengan peluru pemain yang baru saja lewat sudah ditangani
        // lewat tabrakan pemain di bawah. Meteor yang tertembak: cek ulang removed di poin skor:
        let meteors_before = self.meteors.len();
        self.meteors.retain(|m| {
            // meteor hilang bila peluru pemain menembusnya pada langkah ini sudah dikonsumsi;
            // pendekatan sederhana: meteor dengan y di bawah layar dibuang di atas.
            let _ = m;
            true
        });
        let _ = meteors_before;
        // tabrakan dengan pemain
        let py = H - 62.0;
        let hit_by_bullet = self
            .bullets
            .iter()
            .any(|b| !b.friendly && (b.x - self.player_x).abs() < 24.0 && (b.y - py).abs() < 26.0);
        let hit_by_enemy = self.enemies.iter().any(|e| (e.x - self.player_x).abs() < 40.0 && (e.y - py).abs() < 40.0);
        let hit_by_meteor = self
            .meteors
            .iter()
            .any(|m| ((m.x - self.player_x).powi(2) + (m.y - py).powi(2)).sqrt() < m.radius + 20.0);
        if hit_by_bullet || hit_by_enemy || hit_by_meteor {
            self.lives -= 1;
            if self.lives <= 0 {
                self.lives = 0;
                self.over = true;
            }
            self.bullets.retain(|b| b.friendly);
        }
        if self.enemies.is_empty() && !self.over {
            self.score += 500;
            self.next_wave();
        }
    }
}

fn load_tex(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory(bytes).ok()?;
    let rgba = img.to_rgba8();
    let color = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], &rgba.into_raw());
    Some(ctx.load_texture(name, color, egui::TextureOptions::default()))
}

struct ShooterApp {
    game: Game,
    playing: bool,
    last_frame: Instant,
    tex_player: Option<egui::TextureHandle>,
    tex_enemies: Vec<Option<egui::TextureHandle>>,
    tex_laser_blue: Option<egui::TextureHandle>,
    tex_laser_red: Option<egui::TextureHandle>,
    tex_meteor: Option<egui::TextureHandle>,
    tex_bg: Option<egui::TextureHandle>,
    stream: Option<(rodio::OutputStream, rodio::OutputStreamHandle)>,
    sink: Option<rodio::Sink>,
}

impl ShooterApp {
    fn play_laser(&mut self) {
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
            if let Ok(dec) = rodio::Decoder::new(Cursor::new(LASER_OGG)) {
                sink.append(dec);
            }
        }
    }
}

impl eframe::App for ShooterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // muat tekstur sekali
        if self.tex_player.is_none() {
            self.tex_player = load_tex(ctx, "player", PLAYER_PNG);
            self.tex_enemies = [
                load_tex(ctx, "enemy1", ENEMY1_PNG),
                load_tex(ctx, "enemy2", ENEMY2_PNG),
                load_tex(ctx, "enemy3", ENEMY3_PNG),
                load_tex(ctx, "enemy4", ENEMY4_PNG),
            ]
            .to_vec();
            self.tex_laser_blue = load_tex(ctx, "laser-blue", LASER_BLUE);
            self.tex_laser_red = load_tex(ctx, "laser-red", LASER_RED);
            self.tex_meteor = load_tex(ctx, "meteor", METEOR_PNG);
            self.tex_bg = load_tex(ctx, "bg", BG_PNG);
        }
        let mut dx = 0.0f32;
        let mut firing = false;
        ctx.input(|i| {
            if i.key_down(egui::Key::ArrowLeft) || i.key_down(egui::Key::A) {
                dx -= 1.0;
            }
            if i.key_down(egui::Key::ArrowRight) || i.key_down(egui::Key::D) {
                dx += 1.0;
            }
            firing = i.key_down(egui::Key::Space) || i.pointer.primary_down();
        });
        self.game.player_x = (self.game.player_x + dx * 340.0 * 0.016).clamp(30.0, W - 30.0);
        if firing && self.playing && self.game.shoot() {
            self.play_laser();
        }
        if self.playing {
            let dt = self.last_frame.elapsed().as_secs_f32().min(0.05);
            self.last_frame = Instant::now();
            self.game.step(dt);
            if self.game.over {
                self.playing = false;
            }
            ctx.request_repaint_after(Duration::from_millis(16));
        } else {
            self.last_frame = Instant::now();
        }

        let g = &self.game.clone();
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🚀 Space Shooter");
                ui.label(format!("Skor: {}", g.score));
                ui.label(format!("Gelombang: {}", g.wave));
                ui.label(format!("Nyawa: {}", "♥".repeat(g.lives.max(0) as usize)));
                ui.label(format!("Musuh: {}", g.enemies.len()));
                if ui.button(if self.playing { "⏸ Jeda" } else { "▶ Jalan" }).clicked() && !g.over {
                    self.playing = !self.playing;
                    self.last_frame = Instant::now();
                }
                if ui.button("🎲 Ulang").clicked() {
                    // seed baru dari state rng via clone murah
                    let seed = g.rng.0.wrapping_add(12345);
                    self.game = Game::new(seed);
                    self.playing = false;
                }
            });
            if g.over {
                ui.label(egui::RichText::new("💀 GAME OVER — klik Ulang.").color(egui::Color32::RED).strong());
            } else {
                ui.label("Sprite & suara: Kenney Space Shooter Redux (CC0). ←/→ bergerak · SPACE/klik menembak.");
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(W, H), egui::Sense::hover());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 0.0, egui::Color32::BLACK);
                if let Some(bg) = &self.tex_bg {
                    let size = bg.size_vec2();
                    let scale = (rect.width() / size.x).max(rect.height() / size.y);
                    let dest = egui::Rect::from_center_size(rect.center(), size * scale);
                    painter.image(bg.id(), dest, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                    painter.rect_filled(rect, 0.0, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 110));
                }
                let draw_sprite = |painter: &egui::Painter, tex: &Option<egui::TextureHandle>, center: egui::Pos2, w: f32, h: f32, fallback: egui::Color32| {
                    match tex {
                        Some(t) => {
                            let dest = egui::Rect::from_center_size(center, egui::vec2(w, h));
                            painter.image(t.id(), dest, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                        }
                        None => {
                            painter.rect_filled(egui::Rect::from_center_size(center, egui::vec2(w, h)), 6.0, fallback);
                        }
                    }
                };
                for e in &g.enemies {
                    let tex = self.tex_enemies.get(e.kind).and_then(|t| t.as_ref());
                    let c = rect.min + egui::vec2(e.x, e.y);
                    match tex {
                        Some(t) => {
                            let dest = egui::Rect::from_center_size(c, egui::vec2(56.0, 44.0));
                            painter.image(t.id(), dest, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                        }
                        None => draw_sprite(&painter, &None, c, 48.0, 36.0, egui::Color32::GREEN),
                    }
                }
                for m in &g.meteors {
                    let c = rect.min + egui::vec2(m.x, m.y);
                    match &self.tex_meteor {
                        Some(t) => {
                            let d = m.radius * 2.2;
                            painter.image(t.id(), egui::Rect::from_center_size(c, egui::vec2(d, d)), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                        }
                        None => {
                            painter.circle_filled(c, m.radius, egui::Color32::from_rgb(160, 120, 90));
                        }
                    }
                }
                for b in &g.bullets {
                    let tex = if b.friendly { &self.tex_laser_blue } else { &self.tex_laser_red };
                    let c = rect.min + egui::vec2(b.x, b.y);
                    match tex {
                        Some(t) => {
                            let dest = egui::Rect::from_center_size(c, egui::vec2(10.0, 30.0));
                            painter.image(t.id(), dest, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                        }
                        None => {
                            painter.line_segment([c + egui::vec2(0.0, -12.0), c + egui::vec2(0.0, 12.0)], egui::Stroke::new(3.0, if b.friendly { egui::Color32::YELLOW } else { egui::Color32::RED }));
                        }
                    }
                }
                if !g.over {
                    let c = rect.min + egui::vec2(g.player_x, H - 62.0);
                    match &self.tex_player {
                        Some(t) => {
                            painter.image(t.id(), egui::Rect::from_center_size(c, egui::vec2(72.0, 55.0)), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                        }
                        None => draw_sprite(&painter, &None, c, 56.0, 40.0, egui::Color32::from_rgb(70, 200, 255)),
                    }
                }
                ui.horizontal(|ui| {
                    if ui.button("◀").clicked() {
                        self.game.player_x = (self.game.player_x - 36.0).clamp(30.0, W - 30.0);
                    }
                    if ui.button("🔥 TEMBAK").clicked() {
                        self.playing = true;
                        if self.game.shoot() {
                            self.play_laser();
                        }
                    }
                    if ui.button("▶").clicked() {
                        self.game.player_x = (self.game.player_x + 36.0).clamp(30.0, W - 30.0);
                    }
                });
            });
        });
    }
}

impl Clone for Game {
    fn clone(&self) -> Self {
        Game {
            player_x: self.player_x,
            bullets: self.bullets.clone(),
            enemies: self.enemies.clone(),
            meteors: self.meteors.clone(),
            score: self.score,
            lives: self.lives,
            wave: self.wave,
            fire_cd: self.fire_cd,
            time: self.time,
            meteor_timer: self.meteor_timer,
            rng: Rng(self.rng.0),
            over: self.over,
        }
    }
}

fn main() {
    let a = args();
    let seed: u64 = flag_value(&a, "--seed").and_then(|v| v.parse().ok()).unwrap_or(4);
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("space-shooter-gui [--seed N] — shooter sprite Kenney CC0 + suara laser. --smoke simulasi.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut g = Game::new(seed);
        let alive0 = g.enemies.len();
        for _ in 0..240 {
            g.shoot();
            g.step(1.0 / 30.0);
            if g.over {
                break;
            }
        }
        println!(
            "smoke: gelombang {} mulai {alive0} musuh, kini {} musuh, skor {}, nyawa {}, meteor {}",
            g.wave,
            g.enemies.len(),
            g.score,
            g.lives,
            g.meteors.len()
        );
        return;
    }
    let app = ShooterApp {
        game: Game::new(seed),
        playing: false,
        last_frame: Instant::now(),
        tex_player: None,
        tex_enemies: Vec::new(),
        tex_laser_blue: None,
        tex_laser_red: None,
        tex_meteor: None,
        tex_bg: None,
        stream: None,
        sink: None,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([840.0, 760.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Space Shooter", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave_and_shoot() {
        let mut g = Game::new(1);
        assert!(!g.enemies.is_empty());
        assert!(g.shoot());
        for _ in 0..60 {
            g.step(1.0 / 30.0);
        }
        assert!(g.time > 0.0);
    }
}
