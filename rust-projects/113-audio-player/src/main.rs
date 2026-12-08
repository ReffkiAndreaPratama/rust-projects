//! Audio Player GUI — putar WAV/MP3/FLAC/OGG dari folder dengan playlist.
//! Memakai `rodio` untuk pemutaran. Contoh: audio-player [folder-musik]

use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::fs;
use std::io::BufReader;
use std::path::PathBuf;
use std::time::Duration;
use tools_shared::{args, format_size};

const EXTS: [&str; 5] = ["wav", "mp3", "flac", "ogg", "m4a"];

fn scan(folder: &std::path::Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = match fs::read_dir(folder) {
        Ok(rd) => rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| EXTS.contains(&e.to_ascii_lowercase().as_str()))
                    .unwrap_or(false)
            })
            .collect(),
        Err(_) => Vec::new(),
    };
    v.sort();
    v
}

struct PlayerApp {
    folder: String,
    tracks: Vec<PathBuf>,
    selected: Option<usize>,
    stream: Option<(OutputStream, OutputStreamHandle)>,
    sink: Option<Sink>,
    volume: f32,
    status: String,
}

impl PlayerApp {
    fn new(folder: String) -> Self {
        let stream = match OutputStream::try_default() {
            Ok(pair) => Some(pair),
            Err(e) => {
                eprintln!("peringatan: tidak ada perangkat audio ({e})");
                None
            }
        };
        let mut app = PlayerApp {
            folder,
            tracks: Vec::new(),
            selected: None,
            stream,
            sink: None,
            volume: 0.8,
            status: String::new(),
        };
        app.refresh();
        app
    }
    fn refresh(&mut self) {
        self.tracks = scan(std::path::Path::new(&self.folder));
        if self.tracks.is_empty() {
            self.status = format!("Tidak ada file audio ({}) di {}", EXTS.join("/"), self.folder);
        } else {
            self.status = format!("{} trek di {}", self.tracks.len(), self.folder);
        }
    }
    fn play_selected(&mut self) {
        let Some(idx) = self.selected else {
            self.status = "Pilih trek dulu.".into();
            return;
        };
        let Some(path) = self.tracks.get(idx).cloned() else { return };
        let Some((_, handle)) = &self.stream else {
            self.status = "Tidak ada perangkat audio.".into();
            return;
        };
        self.sink = None;
        match Sink::try_new(handle) {
            Ok(sink) => {
                let file = match fs::File::open(&path) {
                    Ok(f) => f,
                    Err(e) => {
                        self.status = format!("Gagal membuka file: {e}");
                        return;
                    }
                };
                match Decoder::new(BufReader::new(file)) {
                    Ok(decoder) => {
                        sink.set_volume(self.volume);
                        sink.append(decoder);
                        sink.play();
                        self.sink = Some(sink);
                        self.status = format!("Memutar: {}", path.file_name().unwrap_or_default().to_string_lossy());
                    }
                    Err(e) => self.status = format!("Format tidak didukung/gagal decode: {e}"),
                }
            }
            Err(e) => self.status = format!("Gagal membuat sink audio: {e}"),
        }
    }
    fn toggle_pause(&mut self) {
        if let Some(sink) = &self.sink {
            if sink.is_paused() {
                sink.play();
                self.status = "Dilanjutkan.".into();
            } else {
                sink.pause();
                self.status = "Dijeda.".into();
            }
        }
    }
    fn stop(&mut self) {
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        self.status = "Berhenti.".into();
    }
    fn move_selection(&mut self, delta: i32) {
        if self.tracks.is_empty() {
            return;
        }
        let cur = self.selected.unwrap_or(0) as i32;
        let next = (cur + delta).rem_euclid(self.tracks.len() as i32) as usize;
        self.selected = Some(next);
    }
}

impl eframe::App for PlayerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.folder).desired_width(420.0).hint_text("folder musik"));
                if ui.button("Muat folder").clicked() {
                    self.refresh();
                }
            });
            ui.label(&self.status);
        });
        egui::TopBottomPanel::bottom("controls").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("⏮ Sebelumnya").clicked() {
                    self.move_selection(-1);
                }
                if ui.button("▶ Putar").clicked() {
                    self.play_selected();
                }
                if ui.button("⏸ Jeda/Lanjut").clicked() {
                    self.toggle_pause();
                }
                if ui.button("⏹ Stop").clicked() {
                    self.stop();
                }
                if ui.button("Berikutnya ⏭").clicked() {
                    self.move_selection(1);
                }
                ui.label("Volume:");
                if ui.add(egui::Slider::new(&mut self.volume, 0.0..=1.0)).changed() {
                    if let Some(sink) = &self.sink {
                        sink.set_volume(self.volume);
                    }
                }
            });
            if let Some(sink) = &self.sink {
                let pos = sink.get_pos().as_secs_f64();
                ui.label(format!("Posisi: {pos:.0} dtk"));
            }
            ctx.request_repaint_after(Duration::from_millis(500));
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Playlist");
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, p) in self.tracks.clone().iter().enumerate() {
                    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    let size = fs::metadata(p).map(|m| format_size(m.len())).unwrap_or_default();
                    let label = if self.selected == Some(i) {
                        format!("▶ {name}  ({size})")
                    } else {
                        format!("{name}  ({size})")
                    };
                    if ui.button(label).clicked() {
                        self.selected = Some(i);
                    }
                }
                if self.tracks.is_empty() {
                    ui.label("Folder ini tidak berisi wav/mp3/flac/ogg/m4a.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let folder = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| ".".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("audio-player [folder] — pemutar audio GUI (wav/mp3/flac/ogg). --smoke untuk tes pindai.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let tracks = scan(std::path::Path::new(&folder));
        println!("smoke: {} trek audio di {folder}", tracks.len());
        for t in tracks.iter().take(5) {
            println!("  {}", t.display());
        }
        return;
    }
    let app = PlayerApp::new(folder);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([820.0, 600.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Audio Player",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
