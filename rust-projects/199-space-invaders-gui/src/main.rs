//! Space Invaders GUI — tembak formasi alien yang bergerak turun,
//! gelombang berikutnya makin cepat. Kontrol: ←/→ atau A/D, SPACE/ tombol TEMBAK.
//! Contoh: space-invaders-gui [--smoke]

use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, Rng};

const FIELD_W: f32 = 640.0;
const FIELD_H: f32 = 560.0;
const COLS: usize = 8;
const ROWS: usize = 5;
const ALIEN_W: f32 = 44.0;
const ALIEN_H: f32 = 30.0;
const PLAYER_Y: f32 = 500.0;

#[derive(Clone)]
struct Bullet {
    x: f32,
    y: f32,
    vy: f32,
    friendly: bool,
}

struct Game {
    player_x: f32,
    bullets: Vec<Bullet>,
    alien_offset_x: f32,
    alien_offset_y: f32,
    alien_dir: f32,
    alive: [[bool; COLS]; ROWS],
    score: i64,
    lives: i32,
    wave: u32,
    shots_fired: usize,
    alien_fire_timer: f32,
    rng: Rng,
    over: bool,
}

impl Clone for Game {
    fn clone(&self) -> Self {
        Game {
            player_x: self.player_x,
            bullets: self.bullets.clone(),
            alien_offset_x: self.alien_offset_x,
            alien_offset_y: self.alien_offset_y,
            alien_dir: self.alien_dir,
            alive: self.alive,
            score: self.score,
            lives: self.lives,
            wave: self.wave,
            shots_fired: self.shots_fired,
            alien_fire_timer: self.alien_fire_timer,
            rng: Rng(self.rng.0),
            over: self.over,
        }
    }
}

impl Game {
    fn new(seed: u64) -> Self {
        let mut g = Game {
            player_x: FIELD_W / 2.0,
            bullets: Vec::new(),
            alien_offset_x: 0.0,
            alien_offset_y: 30.0,
            alien_dir: 1.0,
            alive: [[true; COLS]; ROWS],
            score: 0,
            lives: 3,
            wave: 1,
            shots_fired: 0,
            alien_fire_timer: 0.0,
            rng: Rng::new(seed),
            over: false,
        };
        g
    }
    fn alien_pos(&self, row: usize, col: usize) -> (f32, f32) {
        let x = 60.0 + col as f32 * 64.0 + self.alien_offset_x;
        let y = 60.0 + row as f32 * 44.0 + self.alien_offset_y;
        (x, y)
    }
    fn alive_count(&self) -> usize {
        self.alive.iter().flat_map(|r| r.iter()).filter(|a| **a).count()
    }
    fn next_wave(&mut self) {
        self.wave += 1;
        self.alive = [[true; COLS]; ROWS];
        self.alien_offset_x = 0.0;
        self.alien_offset_y = 30.0 + ((self.wave - 1) as f32 * 12.0).min(120.0);
        self.alien_dir = 1.0;
        self.bullets.retain(|b| b.friendly);
    }
    fn move_player(&mut self, dx: f32) {
        self.player_x = (self.player_x + dx).clamp(24.0, FIELD_W - 24.0);
    }
    fn shoot(&mut self) {
        if self.over {
            return;
        }
        self.shots_fired += 1;
        self.bullets.push(Bullet {
            x: self.player_x,
            y: PLAYER_Y - 16.0,
            vy: -420.0,
            friendly: true,
        });
    }
    fn step_aliens(&mut self, dt: f32) {
        let speed = 26.0 + (self.wave as f32 - 1.0) * 8.0;
        self.alien_offset_x += self.alien_dir * speed * dt;
        // batas formasi
        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut max_y = f32::MIN;
        for r in 0..ROWS {
            for c in 0..COLS {
                if self.alive[r][c] {
                    let (x, y) = self.alien_pos(r, c);
                    min_x = min_x.min(x);
                    max_x = max_x.max(x + ALIEN_W);
                    max_y = max_y.max(y + ALIEN_H);
                }
            }
        }
        if min_x == f32::MAX {
            return; // semua mati (wave berikutnya diurus pemanggil)
        }
        if self.alien_dir > 0.0 && max_x > FIELD_W - 16.0 {
            self.alien_dir = -1.0;
            self.alien_offset_y += 22.0;
        } else if self.alien_dir < 0.0 && min_x < 16.0 {
            self.alien_dir = 1.0;
            self.alien_offset_y += 22.0;
        }
        if max_y >= PLAYER_Y - 10.0 {
            self.lives = 0;
            self.over = true;
        }
    }
    fn alien_shoot(&mut self, dt: f32) {
        self.alien_fire_timer -= dt;
        if self.alien_fire_timer > 0.0 {
            return;
        }
        self.alien_fire_timer = 0.7 + self.rng.next_u64() as f32 % 700.0 / 1000.0;
        // pilih kolom acak yang masih punya alien hidup di posisi bawahnya
        for _ in 0..6 {
            let col = self.rng.below(COLS);
            for r in (0..ROWS).rev() {
                if self.alive[r][col] {
                    let (x, y) = self.alien_pos(r, col);
                    self.bullets.push(Bullet {
                        x: x + ALIEN_W / 2.0,
                        y: y + ALIEN_H,
                        vy: 200.0 + self.wave as f32 * 20.0,
                        friendly: false,
                    });
                    return;
                }
            }
        }
    }
    fn update_bullets(&mut self, dt: f32) {
        for b in &mut self.bullets {
            b.y += b.vy * dt;
        }
        // peluru pemain vs alien
        let mut i = 0;
        while i < self.bullets.len() {
            if !self.bullets[i].friendly {
                i += 1;
                continue;
            }
            let (bx, by) = (self.bullets[i].x, self.bullets[i].y);
            let mut consumed = false;
            'outer: for r in 0..ROWS {
                for c in 0..COLS {
                    if !self.alive[r][c] {
                        continue;
                    }
                    let (ax, ay) = self.alien_pos(r, c);
                    if bx >= ax - 3.0 && bx <= ax + ALIEN_W + 3.0 && by >= ay - 3.0 && by <= ay + ALIEN_H + 3.0 {
                        self.alive[r][c] = false;
                        self.score += 50 + (ROWS - r) as i64 * 10;
                        consumed = true;
                        break 'outer;
                    }
                }
            }
            if consumed {
                self.bullets.remove(i);
            } else {
                i += 1;
            }
        }
        // peluru alien vs pemain: hitung kena dulu, kurangi nyawa, baru saring
        let player_hits = self
            .bullets
            .iter()
            .filter(|b| !b.friendly && b.y > PLAYER_Y - 14.0 && b.y < PLAYER_Y + 16.0 && (b.x - self.player_x).abs() < 22.0)
            .count() as i32;
        if player_hits > 0 {
            self.lives -= player_hits;
            if self.lives <= 0 {
                self.lives = 0;
                self.over = true;
            }
        }
        let px = self.player_x;
        self.bullets.retain(|b| {
            b.y > -20.0
                && b.y < FIELD_H + 20.0
                && (b.friendly || !(b.y > PLAYER_Y - 14.0 && b.y < PLAYER_Y + 16.0 && (b.x - px).abs() < 22.0))
        });
        if self.alive_count() == 0 && !self.over {
            self.next_wave();
        }
    }
    fn step(&mut self, dt: f32) {
        if self.over {
            return;
        }
        self.step_aliens(dt);
        self.alien_shoot(dt);
        self.update_bullets(dt);
    }
}

struct InvadersApp {
    game: Game,
    playing: bool,
    last_frame: Instant,
}

impl eframe::App for InvadersApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // input keyboard
        let mut dx = 0.0f32;
        ctx.input(|i| {
            if i.key_pressed(egui::Key::Space) {
                self.game.shoot();
            }
        });
        ui_keys(ctx, &mut dx);
        if dx != 0.0 {
            self.game.move_player(dx * 14.0);
        }
        if self.playing {
            let dt = self.last_frame.elapsed().as_secs_f32().min(0.05);
            self.last_frame = Instant::now();
            self.game.step(dt);
            if self.game.lives <= 0 {
                self.game.over = true;
                self.playing = false;
            }
            ctx.request_repaint_after(Duration::from_millis(16));
        } else {
            self.last_frame = Instant::now();
        }

        let score_now = self.game.score;
        let wave_now = self.game.wave;
        let lives_now = self.game.lives;
        let alive_now = self.game.alive_count();
        let is_over = self.game.over;
        let next_seed = self.game.rng_clone_seed();
        let mut do_reset = false;
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("👾 Space Invaders");
                ui.label(format!("Skor: {score_now}"));
                ui.label(format!("Gelombang: {wave_now}"));
                ui.label(format!("Nyawa: {}", "♥".repeat(lives_now.max(0) as usize)));
                ui.label(format!("Alien tersisa: {alive_now}"));
                if ui.button(if self.playing { "⏸ Jeda" } else { "▶ Jalan" }).clicked() && !is_over {
                    self.playing = !self.playing;
                    self.last_frame = Instant::now();
                }
                if ui.button("🎲 Ulang").clicked() {
                    do_reset = true;
                }
            });
            if is_over {
                ui.label(egui::RichText::new("💀 GAME OVER — klik Ulang.").color(egui::Color32::RED).strong());
            } else {
                ui.label("←/→ atau A/D bergerak · SPACE menembak.");
            }
        });
        if do_reset {
            self.game = Game::new(next_seed);
            self.playing = false;
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            let g = self.game.clone();
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(FIELD_W, FIELD_H), egui::Sense::hover());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(8, 10, 20));
                // bintang latar sederhana (posisi deterministik dari indeks)
                for i in 0..70usize {
                    let sx = ((i * 97) % 630) as f32 + 5.0;
                    let sy = ((i * 57) % 540) as f32 + 10.0;
                    painter.circle_filled(rect.min + egui::vec2(sx, sy), 1.2, egui::Color32::from_rgb(90, 100, 140));
                }
                // alien
                for r in 0..ROWS {
                    for c in 0..COLS {
                        if !g.alive[r][c] {
                            continue;
                        }
                        let (ax, ay) = g.alien_pos(r, c);
                        let p = rect.min + egui::vec2(ax, ay);
                        let col = [egui::Color32::from_rgb(120, 230, 140), egui::Color32::from_rgb(120, 200, 255), egui::Color32::from_rgb(240, 180, 90), egui::Color32::from_rgb(240, 130, 200), egui::Color32::from_rgb(200, 170, 255)][r];
                        painter.rect_filled(egui::Rect::from_min_size(p, egui::vec2(ALIEN_W, ALIEN_H)), 6.0, col);
                        painter.circle_filled(p + egui::vec2(14.0, 12.0), 3.5, egui::Color32::BLACK);
                        painter.circle_filled(p + egui::vec2(30.0, 12.0), 3.5, egui::Color32::BLACK);
                        painter.rect_filled(egui::Rect::from_min_size(p + egui::vec2(10.0, 22.0), egui::vec2(24.0, 4.0)), 2.0, egui::Color32::BLACK);
                    }
                }
                // peluru
                for b in &g.bullets {
                    let p = rect.min + egui::vec2(b.x, b.y);
                    let col = if b.friendly { egui::Color32::from_rgb(255, 240, 140) } else { egui::Color32::from_rgb(255, 120, 120) };
                    painter.line_segment([p, p + egui::vec2(0.0, if b.friendly { 10.0 } else { -10.0 })], egui::Stroke::new(3.0, col));
                }
                // pemain
                let pp = rect.min + egui::vec2(g.player_x, PLAYER_Y);
                painter.add(egui::Shape::convex_polygon(
                    vec![pp + egui::vec2(0.0, -18.0), pp + egui::vec2(-22.0, 14.0), pp + egui::vec2(22.0, 14.0)],
                    egui::Color32::from_rgb(90, 200, 255),
                    egui::Stroke::NONE,
                ));
                ui.horizontal(|ui| {
                    if ui.button("◀").clicked() {
                        self.game.move_player(-36.0);
                    }
                    if ui.button("🔥 TEMBAK").clicked() {
                        self.game.shoot();
                    }
                    if ui.button("▶").clicked() {
                        self.game.move_player(36.0);
                    }
                });
            });
        });
    }
}

fn ui_keys(ctx: &egui::Context, dx: &mut f32) {
    ctx.input(|i| {
        if i.key_down(egui::Key::ArrowLeft) || i.key_down(egui::Key::A) {
            *dx -= 1.0;
        }
        if i.key_down(egui::Key::ArrowRight) || i.key_down(egui::Key::D) {
            *dx += 1.0;
        }
    });
}

impl Game {
    fn rng_clone_seed(&self) -> u64 {
        // Rng kami tidak Clone; ambil seed dari state internal via next_u64 pada clone murah
        let mut copy = Rng(self.rng.0);
        copy.next_u64()
    }
}

fn main() {
    let a = args();
    let seed: u64 = flag_value(&a, "--seed").and_then(|v| v.parse().ok()).unwrap_or(3);
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("space-invaders-gui [--seed N] — tembak alien gelombang. --smoke simulasi tanpa jendela.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut g = Game::new(seed);
        g.shoot();
        let mut steps = 0usize;
        for _ in 0..300 {
            g.step(1.0 / 30.0);
            steps += 1;
            if g.over {
                break;
            }
        }
        println!(
            "smoke: {steps} step, skor {}, alien hidup {}, gelombang {}, tembakan {}, nyawa {}, gameover={}",
            g.score,
            g.alive_count(),
            g.wave,
            g.shots_fired,
            g.lives,
            g.over
        );
        return;
    }
    let app = InvadersApp {
        game: Game::new(seed),
        playing: false,
        last_frame: Instant::now(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([760.0, 760.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Space Invaders", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave_progresses() {
        let mut g = Game::new(7);
        // bunuh semua alien manual lalu step -> wave berikutnya
        g.alive = [[false; COLS]; ROWS];
        g.step(0.016);
        assert_eq!(g.wave, 2);
        assert_eq!(g.alive_count(), COLS * ROWS);
    }
}
