//! Icon Extractor GUI (Windows) — ekstrak ikon dari file .exe/.dll,
//! pratinjau besar, simpan PNG. Win32 ExtractIconEx + GetDIBits.
//! Contoh: icon-extractor [program.exe] [--smoke]

use image::{ImageBuffer, Rgba};
#[cfg(windows)]
use std::os::windows::ffi::OsStrExt;
use std::ffi::c_void;
use std::path::Path;
use tools_shared::args;

#[cfg(windows)]
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[cfg(windows)]
#[repr(C)]
struct IconInfo {
    f_icon: i32,
    x_hotspot: u32,
    y_hotspot: u32,
    hbm_mask: *mut c_void,
    hbm_color: *mut c_void,
}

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
    fn ExtractIconExW(
        file: *const u16,
        index: i32,
        large: *mut *mut c_void,
        small: *mut *mut c_void,
        count: u32,
    ) -> u32;
    fn DestroyIcon(icon: *mut c_void) -> i32;
    fn GetIconInfo(icon: *mut c_void, info: *mut IconInfo) -> i32;
    fn GetObjectW(obj: *mut c_void, count: i32, buffer: *mut c_void) -> i32;
    fn GetDIBits(dc: *mut c_void, bmp: *mut c_void, start: u32, lines: u32, bits: *mut c_void, info: *mut BitmapInfo, usage: u32) -> u32;
    fn GetDC(hwnd: *mut c_void) -> *mut c_void;
    fn ReleaseDC(hwnd: *mut c_void, dc: *mut c_void) -> i32;
    fn DeleteObject(obj: *mut c_void) -> i32;
}

#[cfg(windows)]
#[repr(C)]
struct Bitmap {
    bm_type: u32,
    bm_width: i32,
    bm_height: i32,
    bm_width_bytes: i32,
    bm_planes: u16,
    bm_bits_pixel: u16,
    bm_bits: *mut c_void,
}

#[cfg(windows)]
fn extract_icon(path: &str, index: i32) -> Result<ImageBuffer<Rgba<u8>, Vec<u8>>, String> {
    let wide: Vec<u16> = std::ffi::OsStr::new(path)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let mut large: *mut c_void = std::ptr::null_mut();
        let mut small: *mut c_void = std::ptr::null_mut();
        let got = ExtractIconExW(
            wide.as_ptr(),
            index,
            &mut large,
            &mut small,
            1,
        );
        if got == 0 || large.is_null() {
            if !small.is_null() {
                DestroyIcon(small);
            }
            return Err(format!("tidak bisa mengekstrak ikon indeks {index} dari {path}"));
        }
        let icon = large;
        let mut info = IconInfo {
            f_icon: 0,
            x_hotspot: 0,
            y_hotspot: 0,
            hbm_mask: std::ptr::null_mut(),
            hbm_color: std::ptr::null_mut(),
        };
        if GetIconInfo(icon, &mut info) == 0 {
            DestroyIcon(icon);
            if !small.is_null() {
                DestroyIcon(small);
            }
            return Err("GetIconInfo gagal".into());
        }
        let mut bm = Bitmap {
            bm_type: 0,
            bm_width: 0,
            bm_height: 0,
            bm_width_bytes: 0,
            bm_planes: 0,
            bm_bits_pixel: 0,
            bm_bits: std::ptr::null_mut(),
        };
        let obj_target = if !info.hbm_color.is_null() { info.hbm_color } else { info.hbm_mask };
        GetObjectW(obj_target, std::mem::size_of::<Bitmap>() as i32, &mut bm as *mut _ as *mut c_void);
        let (w, h) = (bm.bm_width.max(1) as u32, (bm.bm_height / 2).max(1) as u32);
        let mut bib = BitmapInfo {
            bmi_header: BitmapInfoHeader {
                bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                bi_width: w as i32,
                bi_height: -(h as i32),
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
        let mut bgra = vec![0u8; (w * h * 4) as usize];
        let dc = GetDC(std::ptr::null_mut());
        let lines = GetDIBits(
            dc,
            obj_target,
            0,
            h,
            bgra.as_mut_ptr() as *mut c_void,
            &mut bib,
            0,
        );
        ReleaseDC(std::ptr::null_mut(), dc);
        if !info.hbm_mask.is_null() {
            DeleteObject(info.hbm_mask);
        }
        if !info.hbm_color.is_null() {
            DeleteObject(info.hbm_color);
        }
        DestroyIcon(icon);
        if !small.is_null() {
            DestroyIcon(small);
        }
        if lines == 0 {
            return Err("GetDIBits gagal membaca ikon".into());
        }
        let mut rgba = ImageBuffer::new(w, h);
        for i in 0..(w * h) as usize {
            let (px, py) = ((i as u32) % w, (i as u32) / w);
            let (b, g, r, a) = (bgra[i * 4], bgra[i * 4 + 1], bgra[i * 4 + 2], bgra[i * 4 + 3]);
            let alpha = if a == 0 && (r != 0 || g != 0 || b != 0) { 255 } else { a };
            rgba.put_pixel(px, py, Rgba([r, g, b, alpha]));
        }
        Ok(rgba)
    }
}

#[cfg(not(windows))]
fn extract_icon(_path: &str, _index: i32) -> Result<ImageBuffer<Rgba<u8>, Vec<u8>>, String> {
    Err("ekstraksi ikon hanya didukung di Windows di versi ini".into())
}

struct IconApp {
    path: String,
    index: i32,
    image: Option<ImageBuffer<Rgba<u8>, Vec<u8>>>,
    texture: Option<egui::TextureHandle>,
    save_path: String,
    status: String,
}

impl IconApp {
    fn extract(&mut self, ctx: &egui::Context) {
        match extract_icon(self.path.trim(), self.index) {
            Ok(img) => {
                self.status = format!("Ikon {}x{} diekstrak dari {}", img.width(), img.height(), self.path);
                let rgb = image::DynamicImage::ImageRgba8(img.clone()).to_rgb8();
                let color = egui::ColorImage::from_rgb([rgb.width() as usize, rgb.height() as usize], &rgb.into_raw());
                self.texture = Some(ctx.load_texture("icon-preview", color, egui::TextureOptions::default()));
                self.image = Some(img);
            }
            Err(e) => {
                self.image = None;
                self.texture = None;
                self.status = format!("Gagal: {e}");
            }
        }
    }
}

impl eframe::App for IconApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Icon Extractor");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(420.0).hint_text("program.exe"));
                ui.label("Indeks:");
                ui.add(egui::DragValue::new(&mut self.index).range(0..=1000));
                if ui.button("Ekstrak").clicked() {
                    self.extract(ctx);
                }
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.save_path).desired_width(240.0).hint_text("ikon.png"));
                if ui.button("💾 Simpan PNG").clicked() {
                    match &self.image {
                        Some(img) => match img.save(&self.save_path) {
                            Ok(()) => self.status = format!("Tersimpan ke {}", self.save_path),
                            Err(e) => self.status = format!("Gagal menyimpan: {e}"),
                        },
                        None => self.status = "Ekstrak ikon dulu.".into(),
                    }
                }
            });
            ui.label(&self.status);
            ui.separator();
            if let Some(tex) = &self.texture {
                ui.add(egui::Image::new((tex.id(), egui::vec2(220.0, 220.0))));
                ui.label(egui::RichText::new("Pratinjau diperbesar (piksel asli).").color(egui::Color32::GRAY));
            } else {
                ui.label("Masukkan path .exe/.dll lalu klik Ekstrak.");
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
        .unwrap_or_else(|| "C:\\Windows\\System32\\notepad.exe".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("icon-extractor [file.exe] — ekstrak ikon Win32 GUI. --smoke untuk tes ekstrak.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match extract_icon(&path, 0) {
            Ok(img) => println!("smoke: ikon {}x{} dari {path}", img.width(), img.height()),
            Err(e) => println!("smoke: {e}"),
        }
        return;
    }
    let mut app = IconApp {
        path,
        index: 0,
        image: None,
        texture: None,
        save_path: "ikon.png".into(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([760.0, 560.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Icon Extractor",
        options,
        Box::new(move |_cc| {
            app.extract(&_cc.egui_ctx);
            Ok(Box::new(app))
        }),
    );
    let _ = Path::new("");
}
