//! GIF Player GUI — putar animasi GIF frame demi frame dengan kontrol transport.
//! Contoh: gif-player [animasi.gif] [--smoke]

use image::AnimationDecoder;
use std::io::Cursor;
use std::time::{Duration, Instant};
use tools_shared::args;

struct GifData {
    frames: Vec<(Vec<u8>, u32, u32, u32)>, // rgba raw, w, h, delay_ms
}

fn load_gif(path: &str) -> Result<GifData, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("gagal membaca GIF: {e}"))?;
    let decoder = image::codecs::gif::GifDecoder::new(Cursor::new(bytes))
        .map_err(|e| format!("bukan GIF yang valid: {e}"))?;
    let mut frames: Vec<(Vec<u8>, u32, u32, u32)> = Vec::new();
    for frame in decoder.into_frames() {
        let frame = frame.map_err(|e| format!("frame GIF rusak: {e}"))?;
        let delay_ms = {
            let (num, den) = frame.delay().numer_denom_ms();
            let ms = num / den.max(1);
            if ms == 0 { 100 } else { ms }
        };
        let buf = frame.into_buffer();
        let (w, h) = (buf.width(), buf.height());
        frames.push((buf.into_raw(), w, h, delay_ms));
    }
    if frames.is_empty() {
        return Err("GIF tidak punya frame".into());
    }
    Ok(GifData { frames })
}

struct GifApp {
    path: String,
    gif: Option<GifData>,
    frame_idx: usize,
    playing: bool,
    loop_play: bool,
    textures: Vec<Option<egui::TextureHandle>>,
    last_change: Instant,
    status: String,
}

impl GifApp {
    fn load(&mut self, ctx: &egui::Context) {
        match load_gif(&self.path) {
            Ok(gif) => {
                self.status = format!("{} frame dimuat dari {}", gif.frames.len(), self.path);
                self.textures = vec![None; gif.frames.len()];
                self.gif = Some(gif);
                self.frame_idx = 0;
                self.playing = true;
                self.last_change = Instant::now();
                self.ensure_texture(ctx);
            }
            Err(e) => self.status = e,
        }
    }
    fn ensure_texture(&mut self, ctx: &egui::Context) {
        let Some(gif) = &self.gif else { return };
        if self.frame_idx >= gif.frames.len() || self.textures[self.frame_idx].is_some() {
            return;
        }
        let (raw, w, h, _) = &gif.frames[self.frame_idx];
        let color = egui::ColorImage::from_rgba_unmultiplied([*w as usize, *h as usize], raw);
        let tex = ctx.load_texture(format!("gif-frame-{}", self.frame_idx), color, egui::TextureOptions::default());
        self.textures[self.frame_idx] = Some(tex);
    }
    fn tick(&mut self) {
        let Some(gif) = &self.gif else { return };
        if !self.playing || gif.frames.is_empty() {
            return;
        }
        let delay = gif.frames[self.frame_idx].3.max(10) as u64;
        if self.last_change.elapsed() >= Duration::from_millis(delay) {
            self.last_change = Instant::now();
            if self.frame_idx + 1 < gif.frames.len() {
                self.frame_idx += 1;
            } else if self.loop_play {
                self.frame_idx = 0;
            } else {
                self.playing = false;
            }
        }
    }
}

impl eframe::App for GifApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.tick();
        self.ensure_texture(ctx);
        if self.playing {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(380.0).hint_text("animasi.gif"));
                if ui.button("Buka").clicked() {
                    self.load(ctx);
                }
                if ui.button("⏮").clicked() {
                    self.frame_idx = 0;
                }
                if ui.button(if self.playing { "⏸ Jeda" } else { "▶ Putar" }).clicked() {
                    self.playing = !self.playing;
                    self.last_change = Instant::now();
                }
                if ui.button("⏭").clicked() {
                    if let Some(gif) = &self.gif {
                        self.frame_idx = (self.frame_idx + 1) % gif.frames.len().max(1);
                    }
                }
                ui.checkbox(&mut self.loop_play, "Ulang (loop)");
            });
            ui.label(&self.status);
            if let Some(gif) = &self.gif {
                ui.label(format!(
                    "Frame {}/{} · delay {} ms",
                    self.frame_idx + 1,
                    gif.frames.len(),
                    gif.frames[self.frame_idx].3
                ));
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(tex) = self.textures.get(self.frame_idx).and_then(|t| t.as_ref()) {
                let size = tex.size_vec2();
                let avail = ui.available_size();
                let scale = (avail.x / size.x).min(avail.y / size.y).min(1.2);
                ui.add(egui::Image::new((tex.id(), size * scale)));
            } else {
                ui.label("Buka file GIF untuk memutar animasinya di sini.");
            }
        });
    }
}

fn main() {
    let a = args();
    let path = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| "animasi.gif".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("gif-player [animasi.gif] — pemutar GIF GUI. --smoke untuk tes decode.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match load_gif(&path) {
            Ok(g) => println!(
                "smoke: {} frame, frame pertama {}x{} delay {}ms",
                g.frames.len(),
                g.frames[0].1,
                g.frames[0].2,
                g.frames[0].3
            ),
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = GifApp {
        path,
        gif: None,
        frame_idx: 0,
        playing: false,
        loop_play: true,
        textures: Vec::new(),
        last_change: Instant::now(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([820.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "GIF Player",
        options,
        Box::new(move |_cc| {
            app.load(&_cc.egui_ctx);
            Ok(Box::new(app))
        }),
    );
}
