//! Screen Recorder GUI (Windows) — rekam layar jadi GIF via GDI BitBlt.
//! Contoh: screen-recorder [--smoke]   (smoke: tangkap 3 frame & tulis GIF temp)

use image::codecs::gif::{GifEncoder, Repeat};
use image::Delay;
use image::{Frame, ImageBuffer, Rgba};
use std::ffi::c_void;
use std::fs::File;
use std::io::BufWriter;
use std::time::Duration;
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
    Err("perekaman layar hanya didukung di Windows di versi ini".into())
}

fn encode_gif(frames: &[ImageBuffer<Rgba<u8>, Vec<u8>>], delay_ms: u32, path: &str) -> Result<(), String> {
    let file = File::create(path).map_err(|e| e.to_string())?;
    let mut encoder = GifEncoder::new_with_speed(BufWriter::new(file), 30);
    encoder.set_repeat(Repeat::Infinite).map_err(|e| e.to_string())?;
    for frame in frames {
        let f = Frame::from_parts(
            frame.clone(),
            0,
            0,
            Delay::from_saturating_duration(Duration::from_millis(delay_ms as u64)),
        );
        encoder.encode_frame(f).map_err(|e| e.to_string())?;
    }
    Ok(())
}

struct RecorderApp {
    frames: Vec<ImageBuffer<Rgba<u8>, Vec<u8>>>,
    preview: Option<egui::TextureHandle>,
    preview_version: u64,
    version: u64,
    delay_ms: u32,
    save_path: String,
    status: String,
    recording: bool,
}

impl RecorderApp {
    fn record(&mut self, count: usize) {
        self.recording = true;
        self.status = format!("Merekam {count} frame…");
        let mut frames: Vec<ImageBuffer<Rgba<u8>, Vec<u8>>> = Vec::new();
        for _ in 0..count {
            match capture_screen() {
                Ok(img) => frames.push(img),
                Err(e) => {
                    self.status = format!("Gagal menangkap: {e}");
                    self.recording = false;
                    return;
                }
            }
            std::thread::sleep(Duration::from_millis(self.delay_ms as u64));
        }
        self.frames = frames;
        self.version += 1;
        self.recording = false;
        self.status = format!("{} frame terekam. Klik Simpan GIF untuk menyimpan.", self.frames.len());
    }
}

impl eframe::App for RecorderApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("⏺ Rekam 10 frame").clicked() {
                    self.record(10);
                }
                ui.add(egui::Slider::new(&mut self.delay_ms, 50..=1000).text("delay per frame (ms)"));
                ui.add(egui::TextEdit::singleline(&mut self.save_path).desired_width(200.0));
                if ui.button("💾 Simpan GIF").clicked() {
                    if self.frames.is_empty() {
                        self.status = "Rekam dulu sebelum menyimpan.".into();
                    } else {
                        match encode_gif(&self.frames, self.delay_ms, &self.save_path) {
                            Ok(()) => self.status = format!("GIF tersimpan ke {}", self.save_path),
                            Err(e) => self.status = format!("Gagal menyimpan GIF: {e}"),
                        }
                    }
                }
            });
            ui.label(&self.status);
            if self.recording {
                ui.label("Merekam… layar tidak akan diperbarui sampai selesai (beberapa detik).");
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.frames.is_empty() {
                ui.label("Tekan Rekam untuk mengambil 10 frame layar, lalu tambahkan anotasi tidak diperlukan — langsung Simpan GIF.");
                return;
            }
            if self.preview.is_none() || self.preview_version != self.version {
                if let Some(last) = self.frames.last() {
                    let thumb = image::DynamicImage::ImageRgba8(last.clone()).thumbnail(1000, 700);
                    let rgb = thumb.to_rgb8();
                    let color = egui::ColorImage::from_rgb([rgb.width() as usize, rgb.height() as usize], &rgb.into_raw());
                    self.preview = Some(ctx.load_texture("rec-prev", color, egui::TextureOptions::default()));
                    self.preview_version = self.version;
                }
            }
            if let Some(tex) = &self.preview {
                let size = tex.size_vec2();
                let avail = ui.available_size();
                let scale = (avail.x / size.x).min(avail.y / size.y).min(1.0);
                ui.add(egui::Image::new((tex.id(), size * scale)));
            }
            ui.label(format!("Frame terakhir dari {} frame terekam.", self.frames.len()));
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("screen-recorder — rekam layar (Windows GDI) menjadi GIF. --smoke: tangkap 3 frame & tulis GIF temp.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match capture_screen() {
            Ok(img) => {
                let tmp = std::env::temp_dir().join("rust-screen-rec-smoke.gif");
                let path_str = tmp.display().to_string();
                match encode_gif(
                    &vec![img.clone(), img],
                    200,
                    &path_str,
                ) {
                    Ok(()) => {
                        let size = std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
                        println!("smoke: GIF temp {size} byte di {path_str}");
                        let _ = std::fs::remove_file(&tmp);
                    }
                    Err(e) => println!("smoke: encode GIF gagal: {e}"),
                }
            }
            Err(e) => println!("smoke: tangkapan gagal: {e}"),
        }
        return;
    }
    let app = RecorderApp {
        frames: Vec::new(),
        preview: None,
        preview_version: u64::MAX,
        version: 0,
        delay_ms: 200,
        save_path: "rekaman.gif".into(),
        status: String::new(),
        recording: false,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 700.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Screen Recorder",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
