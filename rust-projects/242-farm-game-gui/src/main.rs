//! Farm Game GUI — bertani dengan tile CC0 Kenney Tiny Farm:
//! pilih alat (tabur/siram/panen), klik petak. Koin dari panen, hari berganti.
//! Sprite tanaman dari tilemappacked 12×11 (assets/tilemap-packed.png).
//! Contoh: farm-game-gui [--smoke]

use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, Rng};

const TILEMAP_PNG: &[u8] = include_bytes!("../assets/tilemap-packed.png");
const COLS: usize = 8;
const ROWS: usize = 5;
const CELL: f32 = 56.0;

// indeks tile hasil inspeksi visual tilemappacked (12 kolom)
const TILE_SEEDLING: usize = 4 + 1 * 12;
const TILE_GROWING: usize = 4 + 2 * 12;
const TILE_MATURE: usize = 4 + 3 * 12;
const TILE_FARMER: usize = 0 + 10 * 12;
const TILE_BARN_COL: usize = 7;
const TILE_BARN_ROW: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Plot {
    Empty,
    Stage0,
    Stage1,
    Mature,
}

#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Seed,
    Water,
    Harvest,
}

struct Game {
    plots: Vec<Plot>,
    watered: Vec<bool>,
    coins: i64,
    day: u32,
    harvested: usize,
    rng: Rng,
}

impl Game {
    fn new(seed: u64) -> Self {
        Game {
            plots: vec![Plot::Empty; COLS * ROWS],
            watered: vec![false; COLS * ROWS],
            coins: 60,
            day: 1,
            harvested: 0,
            rng: Rng::new(seed),
        }
    }
    fn idx(&self, x: usize, y: usize) -> usize {
        y * COLS + x
    }
    fn apply(&mut self, tool: Tool, x: usize, y: usize) -> Result<String, String> {
        if x >= COLS || y >= ROWS {
            return Err("petak di luar lahan".into());
        }
        let i = self.idx(x, y);
        match tool {
            Tool::Seed => {
                if self.plots[i] != Plot::Empty {
                    return Err("petak sudah tertanami".into());
                }
                if self.coins < 10 {
                    return Err("koin tidak cukup untuk bibit (10)".into());
                }
                self.coins -= 10;
                self.plots[i] = Plot::Stage0;
                self.watered[i] = false;
                Ok("Bibit ditanam. Siram untuk menumbuhkan.".into())
            }
            Tool::Water => {
                if self.plots[i] == Plot::Empty {
                    return Err("tidak ada tanaman untuk disiram".into());
                }
                if self.watered[i] {
                    return Err("sudah disiram hari ini".into());
                }
                self.watered[i] = true;
                Ok("Disiram. Tanaman tumbuh semalam / saat berganti hari.".into())
            }
            Tool::Harvest => {
                if self.plots[i] != Plot::Mature {
                    return Err("belum matang — siram & ganti hari sampai siap".into());
                }
                self.plots[i] = Plot::Empty;
                self.watered[i] = false;
                self.coins += 35;
                self.harvested += 1;
                Ok("Panen! +35 koin".into())
            }
        }
    }
    fn next_day(&mut self) {
        self.day += 1;
        for i in 0..self.plots.len() {
            if self.watered[i] {
                self.plots[i] = match self.plots[i] {
                    Plot::Stage0 => Plot::Stage1,
                    Plot::Stage1 => Plot::Mature,
                    other => other,
                };
            }
            self.watered[i] = false;
        }
    }
}

fn load_tex(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory(TILEMAP_PNG).ok()?;
    let rgba = img.to_rgba8();
    let color = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], &rgba.into_raw());
    Some(ctx.load_texture("farm-tilemap", color, egui::TextureOptions::default()))
}

fn tile_uv(index: usize) -> egui::Rect {
    let col = (index % 12) as f32;
    let row = (index / 12) as f32;
    egui::Rect::from_min_max(
        egui::pos2(col / 12.0, row / 11.0),
        egui::pos2((col + 1.0) / 12.0, (row + 1.0) / 11.0),
    )
}

struct FarmApp {
    game: Game,
    tool: Tool,
    tex: Option<egui::TextureHandle>,
    last_click: Instant,
    status: String,
}

impl eframe::App for FarmApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.tex.is_none() {
            self.tex = load_tex(ctx);
        }
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🚜 Farm Game");
                ui.label(format!("🪙 {} koin", self.game.coins));
                ui.label(format!("📅 Hari {}", self.game.day));
                ui.label(format!("🧺 Panen: {}", self.game.harvested));
                ui.label("Alat:");
                if ui.selectable_label(self.tool == Tool::Seed, "🌱 Tabur (10🪙)").clicked() {
                    self.tool = Tool::Seed;
                }
                if ui.selectable_label(self.tool == Tool::Water, "💧 Siram").clicked() {
                    self.tool = Tool::Water;
                }
                if ui.selectable_label(self.tool == Tool::Harvest, "🧺 Panen (+35🪙)").clicked() {
                    self.tool = Tool::Harvest;
                }
                if ui.button("🌙 Hari berikutnya").clicked() {
                    self.game.next_day();
                    self.status = format!("Hari {} — tanaman yang disiram tumbuh.", self.game.day);
                }
                if ui.button("🎲 Ulang").clicked() {
                    self.game = Game::new(self.game.rng.0.wrapping_add(3));
                }
            });
            ui.label(&self.status);
            ui.label("Klik petak lahan dengan alat terpilih. Sprite: Kenney Tiny Farm (CC0).");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(COLS as f32 * CELL, ROWS as f32 * CELL), egui::Sense::click());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(90, 160, 75));
                for y in 0..ROWS {
                    for x in 0..COLS {
                        let dest = egui::Rect::from_min_size(
                            rect.min + egui::vec2(x as f32 * CELL, y as f32 * CELL),
                            egui::vec2(CELL, CELL),
                        );
                        painter.rect_filled(dest.shrink(2.0), 5.0, egui::Color32::from_rgb(122, 84, 48));
                        match self.game.plots[self.game.idx(x, y)] {
                            Plot::Empty => {
                                painter.rect_stroke(dest.shrink(6.0), 4.0, egui::Stroke::new(1.5, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 60)));
                            }
                            stage => {
                                let tile = match stage {
                                    Plot::Stage0 => TILE_SEEDLING,
                                    Plot::Stage1 => TILE_GROWING,
                                    Plot::Mature => TILE_MATURE,
                                    Plot::Empty => unreachable!(),
                                };
                                match &self.tex {
                                    Some(t) => {
                                        painter.image(t.id(), dest.shrink(4.0), tile_uv(tile), egui::Color32::WHITE);
                                    }
                                    None => {
                                        painter.circle_filled(dest.center(), 12.0, egui::Color32::GREEN);
                                    }
                                }
                                if self.game.watered[self.game.idx(x, y)] {
                                    painter.circle_filled(dest.right_top() + egui::vec2(-10.0, 10.0), 5.0, egui::Color32::from_rgb(90, 170, 255));
                                }
                            }
                        }
                    }
                }
                if resp.clicked() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let cx = ((pos.x - rect.left()) / CELL).floor() as i32;
                        let cy = ((pos.y - rect.top()) / CELL).floor() as i32;
                        if cx >= 0 && cy >= 0 && (cx as usize) < COLS && (cy as usize) < ROWS
                            && self.last_click.elapsed() >= Duration::from_millis(120)
                        {
                            self.last_click = Instant::now();
                            let tool = self.tool;
                            self.status = match self.game.apply(tool, cx as usize, cy as usize) {
                                Ok(m) => m,
                                Err(e) => e,
                            };
                        }
                    }
                }
                ui.horizontal(|ui| {
                    // petani dekoratif dari tilemap (crop via painter pada rect hasil alokasi)
                    if let Some(t) = &self.tex {
                        let (frekt, _) = ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
                        let _ = ui.painter_at(frekt).image(t.id(), frekt, tile_uv(TILE_FARMER), egui::Color32::WHITE);
                    }
                    ui.label("Petani kecilmu menyemangati dari samping ladang. Tabur → siram → ganti hari → panen.");
                });
                let _ = TILE_BARN_COL;
                let _ = TILE_BARN_ROW;
            });
        });
    }
}

fn main() {
    let a = args();
    let seed: u64 = flag_value(&a, "--seed").and_then(|v| v.parse().ok()).unwrap_or(41);
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("farm-game-gui [--seed N] — bertani dengan tile Kenney Tiny Farm CC0. --smoke simulasi tanam-siram-panen.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut g = Game::new(seed);
        let coins0 = g.coins;
        println!("smoke: tabur -> {:?}", g.apply(Tool::Seed, 1, 1));
        println!("smoke: siram -> {:?}", g.apply(Tool::Water, 1, 1));
        g.next_day();
        g.next_day();
        // siram lagi lalu ganti hari agar matang bila perlu
        let _ = g.apply(Tool::Water, 1, 1);
        g.next_day();
        let harvest = g.apply(Tool::Harvest, 1, 1);
        println!(
            "smoke: hari {}, koin {coins0}->{}, panen={}, hasil panen={:?}",
            g.day, g.coins, g.harvested, harvest
        );
        return;
    }
    let app = FarmApp {
        game: Game::new(seed),
        tool: Tool::Seed,
        tex: None,
        last_click: Instant::now(),
        status: "Pilih alat Tabur lalu klik petak lahan.".into(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([760.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Farm Game", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grow_cycle() {
        let mut g = Game::new(1);
        g.apply(Tool::Seed, 0, 0).unwrap();
        g.apply(Tool::Water, 0, 0).unwrap();
        g.next_day();
        g.apply(Tool::Water, 0, 0).unwrap();
        g.next_day();
        assert_eq!(g.plots[0], Plot::Mature);
        g.apply(Tool::Harvest, 0, 0).unwrap();
        assert_eq!(g.harvested, 1);
        assert_eq!(g.coins, 60 - 10 + 35);
    }
}
