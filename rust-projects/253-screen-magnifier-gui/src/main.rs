//! Screen Magnifier GUI (Windows) — tangkap layar via GDI BitBlt,
//! tampilkan penuh dan potongan zoom mengikuti posisi kursor di atasnya.
//! Contoh: screen-magnifier-gui [--smoke]  (smoke: tangkap 1 frame layar)

use image::{DynamicImage, ImageBuffer, Rgba};
use std::ffi::c_void;
use std::time::{Duration, Instant};
use tools_shared::{args, has_flag};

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
                bi_height: -h,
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
        let got = GetDIBits(mem_dc, bmp, 0, h_u, bgra.as_mut_ptr() as *mut c_void, &mut info, 0);
        SelectObject(mem_dc, old);
        DeleteObject(bmp);
        DeleteDC(mem_dc);
        ReleaseDC(std::ptr::null_mut(), screen_dc);
        if got == 0 {
            return Err("GetDIBits gagal".into());
        }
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
    Err("penangkapan layar hanya didukung di Windows di versi ini".into())
}

struct MagnifierApp {
    image: Option<DynamicImage>,
    texture: Option<egui::TextureHandle>,
    zoom: f32,
    center_frac: egui::Vec2,
    auto_refresh: bool,
    last_capture: Instant,
    status: String,
}

impl MagnifierApp {
    fn capture(&mut self, ctx: &egui::Context) {
        match capture_screen() {
            Ok(img) => {
                let dynamic = DynamicImage::ImageRgba8(img);
                self.status = format!("Layar {}x{} tertangkap.", dynamic.width(), dynamic.height());
                let rgb = dynamic.to_rgb8();
                let color = egui::ColorImage::from_rgb([rgb.width() as usize, rgb.height() as usize], &rgb.into_raw());
                self.texture = Some(ctx.load_texture("magnifier-screen", color, egui::TextureOptions::default()));
                self.image = Some(dynamic);
            }
            Err(e) => self.status = format!("Gagal menangkap layar: {e}"),
        }
        self.last_capture = Instant::now();
    }
}

impl eframe::App for MagnifierApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.auto_refresh && self.last_capture.elapsed() >= Duration::from_secs(2) {
            self.capture(ctx);
            ctx.request_repaint_after(Duration::from_secs(2));
        }
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🔍 Screen Magnifier");
                if ui.button("📸 Tangkap layar").clicked() {
                    self.capture(ctx);
                }
                ui.checkbox(&mut self.auto_refresh, "Segarkan otomatis tiap 2 dtk");
                ui.add(egui::Slider::new(&mut self.zoom, 2.0..=8.0).text("Zoom"));
            });
            ui.label(&self.status);
            ui.label("Arahkan kursor ke gambar layar penuh untuk memperbesar area itu di panel bawah.");
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                match (&self.texture, &self.image) {
                    (Some(tex), Some(_img)) => {
                        let size = tex.size_vec2();
                        let avail_w = ui.available_width();
                        let scale = (avail_w / size.x).min(1.0);
                        let disp = size * scale;
                        let (rect, resp) = ui.allocate_exact_size(disp, egui::Sense::hover());
                        let painter = ui.painter_at(rect);
                        painter.image(tex.id(), rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                        if let Some(pos) = resp.hover_pos() {
                            let fx = ((pos.x - rect.left()) / disp.x).clamp(0.0, 1.0);
                            let fy = ((pos.y - rect.top()) / disp.y).clamp(0.0, 1.0);
                            self.center_frac = egui::vec2(fx, fy);
                            // kotak area zoom
                            let half = 1.0 / (2.0 * self.zoom);
                            let zoom_rect = egui::Rect::from_min_max(
                                rect.min + egui::vec2((fx - half).max(0.0) * disp.x, (fy - half).max(0.0) * disp.y),
                                rect.min + egui::vec2((fx + half).min(1.0) * disp.x, (fy + half).min(1.0) * disp.y),
                            );
                            painter.rect_stroke(zoom_rect, 2.0, egui::Stroke::new(2.0, egui::Color32::YELLOW));
                        }
                        ui.separator();
                        ui.label(format!("Perbesaran {}x di sekitar ({:.0}%, {:.0}%)", self.zoom, self.center_frac.x * 100.0, self.center_frac.y * 100.0));
                        let (zrect, _) = ui.allocate_exact_size(egui::vec2(avail_w, 340.0), egui::Sense::hover());
                        let zpainter = ui.painter_at(zrect);
                        zpainter.rect_filled(zrect, 6.0, egui::Color32::BLACK);
                        let half = 1.0 / (2.0 * self.zoom);
                        let uv = egui::Rect::from_min_max(
                            egui::pos2((self.center_frac.x - half).clamp(0.0, 1.0), (self.center_frac.y - half).clamp(0.0, 1.0)),
                            egui::pos2((self.center_frac.x + half).clamp(0.0, 1.0), (self.center_frac.y + half).clamp(0.0, 1.0)),
                        );
                        zpainter.image(tex.id(), zrect, uv, egui::Color32::WHITE);
                    }
                    _ => {
                        ui.label("Klik Tangkap layar untuk mulai.");
                    }
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("screen-magnifier-gui — tangkap layar (GDI) + zoom mengikuti kursor. --smoke tangkap 1 frame.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match capture_screen() {
            Ok(img) => println!("smoke: layar tertangkap {}x{}", img.width(), img.height()),
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = MagnifierApp {
        image: None,
        texture: None,
        zoom: 3.0,
        center_frac: egui::vec2(0.5, 0.5),
        auto_refresh: false,
        last_capture: Instant::now(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1020.0, 760.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Screen Magnifier",
        options,
        Box::new(move |cc| {
            app.capture(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    );
}
