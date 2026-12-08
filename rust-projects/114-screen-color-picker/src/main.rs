//! Screen Color Picker GUI (Windows) — ambil warna piksel di posisi kursor
//! secara langsung via Win32 (GetCursorPos + GetPixel), salin sebagai HEX/RGB.
//! Contoh: screen-color-picker [--smoke]

use std::time::Duration;
use tools_shared::args;

#[cfg(windows)]
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[cfg(windows)]
extern "system" {
    fn GetCursorPos(point: *mut Point) -> i32;
    fn GetDC(hwnd: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
    fn ReleaseDC(hwnd: *mut std::ffi::c_void, dc: *mut std::ffi::c_void) -> i32;
    fn GetPixel(dc: *mut std::ffi::c_void, x: i32, y: i32) -> u32;
}

#[cfg(windows)]
fn cursor_color() -> Option<(u8, u8, u8)> {
    unsafe {
        let mut pt = Point { x: 0, y: 0 };
        if GetCursorPos(&mut pt) == 0 {
            return None;
        }
        let dc = GetDC(std::ptr::null_mut());
        if dc.is_null() {
            return None;
        }
        let color = GetPixel(dc, pt.x, pt.y);
        ReleaseDC(std::ptr::null_mut(), dc);
        if color == u32::MAX {
            return None;
        }
        // COLORREF: 0x00BBGGRR
        Some((
            (color & 0xff) as u8,
            ((color >> 8) & 0xff) as u8,
            ((color >> 16) & 0xff) as u8,
        ))
    }
}

#[cfg(not(windows))]
fn cursor_color() -> Option<(u8, u8, u8)> {
    None
}

#[cfg(windows)]
fn cursor_pos() -> Option<(i32, i32)> {
    unsafe {
        let mut pt = Point { x: 0, y: 0 };
        if GetCursorPos(&mut pt) == 0 {
            None
        } else {
            Some((pt.x, pt.y))
        }
    }
}

#[cfg(not(windows))]
fn cursor_pos() -> Option<(i32, i32)> {
    None
}

struct PickerApp {
    frozen: bool,
    frozen_color: Option<(u8, u8, u8)>,
    status: String,
}

impl eframe::App for PickerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.frozen {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
        let current = if self.frozen {
            self.frozen_color
        } else {
            cursor_color()
        };
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🎨 Screen Color Picker");
            ui.label("Arahkan kursor ke warna yang mau diambil di layar mana pun.");
            match current {
                Some((r, g, b)) => {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(420.0, 150.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, egui::Rounding::same(10.0), egui::Color32::from_rgb(r, g, b));
                    let hex = format!("#{r:02X}{g:02X}{b:02X}");
                    ui.label(egui::RichText::new(&hex).size(26.0).strong());
                    ui.label(format!("RGB({r}, {g}, {b})"));
                    if let Some((x, y)) = cursor_pos() {
                        if !self.frozen {
                            ui.label(format!("Posisi kursor: ({x}, {y})"));
                        }
                    }
                    ui.horizontal(|ui| {
                        if ui.button(format!("Salin {hex}")).clicked() {
                            ctx.copy_text(hex.clone());
                            self.status = format!("{hex} disalin ke clipboard.");
                        }
                        if ui.button("Salin RGB").clicked() {
                            ctx.copy_text(format!("rgb({r}, {g}, {b})"));
                            self.status = "rgb(...) disalin ke clipboard.".into();
                        }
                    });
                }
                None => {
                    ui.label("Tidak bisa membaca piksel (hanya didukung di Windows).");
                }
            }
            ui.horizontal(|ui| {
                let label = if self.frozen { "▶ Lanjut mengikuti kursor" } else { "⏸ Bekukan warna ini" };
                if ui.button(label).clicked() {
                    if self.frozen {
                        self.frozen = false;
                        self.frozen_color = None;
                    } else {
                        self.frozen_color = cursor_color();
                        self.frozen = true;
                    }
                }
            });
            ui.label(&self.status);
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("screen-color-picker — ambil warna piksel di kursor (Windows). --smoke untuk tes baca piksel.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match (cursor_pos(), cursor_color()) {
            (Some((x, y)), Some((r, g, b))) => {
                println!("smoke: kursor ({x},{y}) warna #{r:02X}{g:02X}{b:02X}")
            }
            _ => println!("smoke: tidak bisa membaca piksel (non-Windows?)"),
        }
        return;
    }
    let app = PickerApp {
        frozen: false,
        frozen_color: None,
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([520.0, 420.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Screen Color Picker",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
