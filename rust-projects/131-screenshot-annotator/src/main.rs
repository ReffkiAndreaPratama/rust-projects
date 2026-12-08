//! Screenshot Annotator (Windows) — tangkap layar via GDI BitBlt, gambar
//! anotasi (coretan) di atasnya, simpan sebagai PNG.
//! Contoh: screenshot-annotator [--smoke]

use image::{DynamicImage, ImageBuffer, Rgba};
use std::ffi::c_void;
use tools_shared::args;

#[cfg(windows)]
#[repr(C)]
struct BitmapInfoHeader {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

#[cfg(windows)]
#[repr(C)]
struct BitmapInfo {
    bmi_header: BitmapInfoHeader,
    bmi_colors: [u32; 1],
}

#[cfg(windows)]
extern "system" {
    fn GetDC(hwnd: *mut c_void) -> *mut c_void;
    fn ReleaseDC(hwnd: *mut c_void, dc: *mut c_void) -> i32;
    fn CreateCompatibleDC(dc: *mut c_void) -> *mut c_void;
    fn CreateCompatibleBitmap(dc: *mut c_void, w: i32, h: i32) -> *mut c_void;
    fn SelectObject(dc: *mut c_void, obj: *mut c_void) -> *mut c_void;
    fn BitBlt(dest: *mut c_void, x: i32, y: i32, w: i32, h: i32, src: *mut c_void, sx: i32, sy: i32, rop: u32) -> i32;
    fn GetDIBits(dc: *mut c_void, bmp: *mut c_void, start: u32, lines: u32, bits: *mut c_void, info: *mut BitmapInfo, usage: u32) -> u32;
    fn DeleteObject(obj: *mut c_void) -> i32;
    fn DeleteDC(dc: *mut c_void) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
}

const SRCCOPY: u32 = 0x00CC_0020;
const DIB_RGB_COLORS: u32 = 0;

#[cfg(windows)]
fn capture_screen() -> Result<ImageBuffer<Rgba<u8>, Vec<u8>>, String> {
    unsafe {
        let w = GetSystemMetrics(0);
        let h = GetSystemMetrics(1);
        if w <= 0 || h <= 0 {
            return Err("tidak bisa membaca ukuran layar".into());
        }
        let (w_u, h_u) = (w as u32, h as u32);
        let screen_dc = GetDC(std::ptr::null_mut());
        if screen_dc.is_null() {
            return Err("GetDC gagal".into());
        }
        let mem_dc = CreateCompatibleDC(screen_dc);
        if mem_dc.is_null() {
            ReleaseDC(std::ptr::null_mut(), screen_dc);
            return Err("CreateCompatibleDC gagal".into());
        }
        let bmp = CreateCompatibleBitmap(screen_dc, w, h);
        if bmp.is_null() {
            DeleteDC(mem_dc);
            ReleaseDC(std::ptr::null_mut(), screen_dc);
            return Err("CreateCompatibleBitmap gagal".into());
        }
        let old = SelectObject(mem_dc, bmp);
        let ok = BitBlt(mem_dc, 0, 0, w, h, screen_dc, 0, 0, SRCCOPY);
        if ok == 0 {
            SelectObject(mem_dc, old);
            DeleteObject(bmp);
            DeleteDC(mem_dc);
            ReleaseDC(std::ptr::null_mut(), screen_dc);
            return Err("BitBlt gagal".into());
        }
        let mut info = BitmapInfo {
            bmi_header: BitmapInfoHeader {
                bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                bi_width: w,
                bi_height: -h, // top-down
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: 0,
                bi_size_image: 0,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            },
            bmi_colors: [0],
        };
        let mut bgra = vec![0u8; (w_u * h_u * 4) as usize];
        let got = GetDIBits(
            mem_dc,
            bmp,
            0,
            h_u,
            bgra.as_mut_ptr() as *mut c_void,
            &mut info,
            DIB_RGB_COLORS,
        );
        SelectObject(mem_dc, old);
        DeleteObject(bmp);
        DeleteDC(mem_dc);
        ReleaseDC(std::ptr::null_mut(), screen_dc);
        if got == 0 {
            return Err("GetDIBits gagal".into());
        }
        // BGRA -> RGBA
        let mut rgba = ImageBuffer::new(w_u, h_u);
        for (i, px) in bgra.chunks_exact(4).enumerate() {
            let (x, y) = ((i as u32) % w_u, (i as u32) / w_u);
            rgba.put_pixel(x, y, Rgba([px[2], px[1], px[0], 255]));
        }
        Ok(rgba)
    }
}

#[cfg(not(windows))]
fn capture_screen() -> Result<ImageBuffer<Rgba<u8>, Vec<u8>>, String> {
    Err("screenshot hanya didukung di Windows di versi ini".into())
}

fn stamp(pix: &mut ImageBuffer<Rgba<u8>, Vec<u8>>, cx: i32, cy: i32, radius: i32, color: Rgba<u8>) {
    let (w, h) = (pix.width() as i32, pix.height() as i32);
    for y in (cy - radius)..=(cy + radius) {
        for x in (cx - radius)..=(cx + radius) {
            if x < 0 || y < 0 || x >= w || y >= h {
                continue;
            }
            if (x - cx) * (x - cx) + (y - cy) * (y - cy) <= radius * radius {
                pix.put_pixel(x as u32, y as u32, color);
            }
        }
    }
}

fn draw_segment(pix: &mut ImageBuffer<Rgba<u8>, Vec<u8>>, from: (i32, i32), to: (i32, i32), radius: i32, color: Rgba<u8>) {
    let steps = ((to.0 - from.0).abs().max((to.1 - from.1).abs())).max(1);
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let x = (from.0 as f64 + (to.0 - from.0) as f64 * t).round() as i32;
        let y = (from.1 as f64 + (to.1 - from.1) as f64 * t).round() as i32;
        stamp(pix, x, y, radius, color);
    }
}

struct ShotApp {
    base: Option<ImageBuffer<Rgba<u8>, Vec<u8>>>,
    strokes: Vec<Vec<(i32, i32)>>,
    current: Option<Vec<(i32, i32)>>,
    texture: Option<egui::TextureHandle>,
    version: u64,
    shown_version: u64,
    color: (u8, u8, u8),
    brush: f32,
    save_path: String,
    status: String,
}

impl ShotApp {
    fn combined(&self) -> Option<ImageBuffer<Rgba<u8>, Vec<u8>>> {
        let mut img = self.base.clone()?;
        let col = Rgba([self.color.0, self.color.1, self.color.2, 255]);
        let radius = (self.brush / 2.0).round() as i32;
        let mut all: Vec<Vec<(i32, i32)>> = self.strokes.clone();
        if let Some(cur) = &self.current {
            all.push(cur.clone());
        }
        for stroke in &all {
            for w in stroke.windows(2) {
                draw_segment(&mut img, w[0], w[1], radius, col);
            }
            if let Some(last) = stroke.last() {
                stamp(&mut img, last.0, last.1, radius, col);
            }
        }
        Some(img)
    }
    fn capture(&mut self) {
        match capture_screen() {
            Ok(img) => {
                self.status = format!("Tangkapan {}x{} berhasil.", img.width(), img.height());
                self.base = Some(img);
                self.strokes.clear();
                self.current = None;
                self.version += 1;
            }
            Err(e) => self.status = format!("Gagal menangkap layar: {e}"),
        }
    }
}

impl eframe::App for ShotApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("📸 Tangkap layar").clicked() {
                    self.capture();
                }
                if ui.button("↩ Urungkan goresan").clicked() {
                    self.strokes.pop();
                    self.version += 1;
                }
                if ui.button("🧹 Bersihkan anotasi").clicked() {
                    self.strokes.clear();
                    self.version += 1;
                }
                ui.add(egui::TextEdit::singleline(&mut self.save_path).desired_width(180.0).hint_text("hasil.png"));
                if ui.button("💾 Simpan PNG").clicked() {
                    match self.combined() {
                        Some(img) => match img.save(&self.save_path) {
                            Ok(()) => self.status = format!("Tersimpan ke {}", self.save_path),
                            Err(e) => self.status = format!("Gagal menyimpan: {e}"),
                        },
                        None => self.status = "Tangkap layar dulu.".into(),
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.add(egui::Slider::new(&mut self.color.0, 0..=255).text("R"));
                ui.add(egui::Slider::new(&mut self.color.1, 0..=255).text("G"));
                ui.add(egui::Slider::new(&mut self.color.2, 0..=255).text("B"));
                ui.add(egui::Slider::new(&mut self.brush, 1.0..=30.0).text("Kuas"));
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.base.is_none() {
                ui.label("Klik Tangkap layar untuk mengambil gambar desktop, lalu gambar anotasi di atasnya.");
                return;
            }
            if self.texture.is_none() || self.shown_version != self.version {
                if let Some(img) = self.combined() {
                    let (w, h) = (img.width(), img.height());
                    let thumb = DynamicImage::ImageRgba8(img).thumbnail(1100, 800);
                    let rgb = thumb.to_rgb8();
                    let color = egui::ColorImage::from_rgb([rgb.width() as usize, rgb.height() as usize], &rgb.into_raw());
                    self.texture = Some(ctx.load_texture(format!("shot-{w}x{h}"), color, egui::TextureOptions::default()));
                    self.shown_version = self.version;
                }
            }
            let Some(tex) = self.texture.clone() else { return };
            let size = tex.size_vec2();
            let avail = ui.available_size();
            let scale = (avail.x / size.x).min(avail.y / size.y).min(1.0);
            let shown = size * scale;
            let resp = ui.add(egui::Image::new((tex.id(), shown)));
            let rect = resp.rect;
            if resp.is_pointer_button_down_on() {
                if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                    if rect.contains(pos) {
                        let (bw, bh) = (
                            self.base.as_ref().map(|b| b.width()).unwrap_or(1) as f32,
                            self.base.as_ref().map(|b| b.height()).unwrap_or(1) as f32,
                        );
                        let ix = ((pos.x - rect.min.x) / scale * (bw / size.x)) as i32;
                        let iy = ((pos.y - rect.min.y) / scale * (bh / size.y)) as i32;
                        let cur = self.current.get_or_insert_with(Vec::new);
                        cur.push((ix, iy));
                        self.version += 1;
                    }
                }
            } else if self.current.is_some() {
                if let Some(stroke) = self.current.take() {
                    if stroke.len() > 1 {
                        self.strokes.push(stroke);
                    }
                }
            }
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("screenshot-annotator — tangkap layar (Windows) + anotasi + simpan PNG. --smoke untuk tes tangkap.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match capture_screen() {
            Ok(img) => println!("smoke: layar tertangkap {}x{}", img.width(), img.height()),
            Err(e) => println!("smoke: tangkapan gagal: {e}"),
        }
        return;
    }
    let app = ShotApp {
        base: None,
        strokes: Vec::new(),
        current: None,
        texture: None,
        version: 0,
        shown_version: u64::MAX,
        color: (230, 50, 50),
        brush: 6.0,
        save_path: "tangakapan.png".into(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1040.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Screenshot Annotator",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
