//! Image Gallery GUI — galeri thumbnail dengan preview besar.
//! Terinspirasi Eye of GNOME / gthumb. Klik thumbnail untuk melihat besar.
//! Contoh: image-gallery [folder]

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use tools_shared::{args, format_size};

const EXTS: [&str; 7] = ["jpg", "jpeg", "png", "gif", "bmp", "webp", "ppm"];

fn is_image(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

struct GalleryApp {
    folder: PathBuf,
    images: Vec<PathBuf>,
    filter: String,
    cache: HashMap<String, egui::TextureHandle>,
    preview: Option<egui::TextureHandle>,
    selected: Option<PathBuf>,
    status: String,
}

impl GalleryApp {
    fn new(folder: PathBuf) -> Self {
        let mut app = GalleryApp {
            folder,
            images: Vec::new(),
            filter: String::new(),
            cache: HashMap::new(),
            preview: None,
            selected: None,
            status: String::new(),
        };
        app.refresh();
        app
    }
    fn refresh(&mut self) {
        let mut v: Vec<PathBuf> = match fs::read_dir(&self.folder) {
            Ok(rd) => rd.flatten().map(|e| e.path()).filter(|p| is_image(p)).collect(),
            Err(_) => Vec::new(),
        };
        v.sort();
        self.images = v;
    }
    fn texture_for(&mut self, ctx: &egui::Context, path: &Path, size: u32) -> Option<egui::TextureHandle> {
        let key = format!("{}:{size}", path.display());
        if let Some(t) = self.cache.get(&key) {
            return Some(t.clone());
        }
        let img = image::open(path).ok()?;
        let thumb = img.thumbnail(size, size);
        let rgb = thumb.to_rgb8();
        let (w, h) = (rgb.width(), rgb.height());
        let color = egui::ColorImage::from_rgb([w as usize, h as usize], &rgb.into_raw());
        let tex = ctx.load_texture(&key, color, egui::TextureOptions::default());
        self.cache.insert(key, tex.clone());
        Some(tex)
    }
}

impl eframe::App for GalleryApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("📁 {}", self.folder.display()));
                if ui.button("↻ Segarkan").clicked() {
                    self.cache.clear();
                    self.preview = None;
                    self.refresh();
                }
                ui.label("Filter:");
                ui.add(egui::TextEdit::singleline(&mut self.filter).desired_width(160.0));
                ui.label(format!("{} gambar", self.images.len()));
            });
        });
        egui::TopBottomPanel::bottom("preview").show(ctx, |ui| {
            if let Some(tex) = &self.preview {
                let size = tex.size_vec2();
                let max_h = 320.0;
                let scale = (max_h / size.y).min(1.0);
                ui.horizontal(|ui| {
                    ui.add(egui::Image::new((tex.id(), size * scale)));
                    if let Some(sel) = &self.selected {
                        let sz = fs::metadata(sel).map(|m| m.len()).unwrap_or(0);
                        ui.label(format!("{}\n{}", sel.display(), format_size(sz)));
                    }
                });
            } else {
                ui.label("Klik thumbnail untuk melihat pratinjau besar.");
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let filtered: Vec<PathBuf> = self
                .images
                .iter()
                .filter(|p| {
                    self.filter.is_empty()
                        || p.file_name()
                            .map(|n| n.to_string_lossy().to_ascii_lowercase().contains(&self.filter.to_ascii_lowercase()))
                            .unwrap_or(false)
                })
                .cloned()
                .collect();
            if filtered.is_empty() {
                ui.label("Tidak ada gambar di folder ini (jpg/png/gif/bmp/webp/ppm).");
                return;
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for path in filtered.iter().take(120) {
                        if let Some(tex) = self.texture_for(ctx, path, 160) {
                            let name = path
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            let resp = ui.add(egui::Button::image(egui::Image::new((tex.id(), egui::vec2(140.0, 140.0)))));
                            if resp.clicked() {
                                self.selected = Some(path.clone());
                                self.preview = self.texture_for(ctx, path, 900);
                                self.status = name.clone();
                            }
                            ui.label(name.chars().take(14).collect::<String>());
                        }
                    }
                });
            });
        });
    }
}

fn main() {
    let a = args();
    let folder = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into());
            let pics = PathBuf::from(&home).join("Pictures");
            if pics.is_dir() { pics } else { PathBuf::from(".") }
        });
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("image-gallery [folder] — galeri GUI (inspirasi Eye of GNOME). --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let app = GalleryApp::new(folder.clone());
        let first_ok = app.images.first().map(|p| image::open(p).is_ok()).unwrap_or(false);
        println!("smoke: {} gambar di {}, decode pertama ok={first_ok}", app.images.len(), folder.display());
        return;
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Image Gallery",
        options,
        Box::new(move |_cc| Ok(Box::new(GalleryApp::new(folder.clone())))),
    );
}
