//! Music Library GUI — pindai folder musik, baca metadata via ffprobe
//! (judul/artis/durasi), cari, dan putar trek terpilih (rodio).
//! Contoh: music-library-gui [folder-musik] [--smoke]

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Command;
use tools_shared::json::parse;
use tools_shared::{args, format_size, has_flag, walk_files};

const AUDIO_EXTS: [&str; 6] = ["mp3", "wav", "ogg", "flac", "m4a", "aac"];

#[derive(Clone)]
struct Track {
    path: PathBuf,
    title: String,
    artist: String,
    duration: f64,
    size: u64,
}

fn probe_track(path: &Path) -> Track {
    let fallback_title = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "tanpa judul".into());
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let out = Command::new("ffprobe")
        .args([
            "-v", "error", "-show_format", "-of", "json",
            &path.display().to_string(),
        ])
        .output();
    let (mut title, mut artist, mut duration) = (fallback_title, "-".to_string(), 0.0f64);
    if let Ok(out) = out {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout).into_owned();
            if let Ok(v) = parse(&text) {
                if let Some(fmt) = v.get("format") {
                    duration = fmt
                        .get("duration")
                        .and_then(|x| x.as_str())
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(0.0);
                    if let Some(tags) = fmt.get("tags") {
                        if let Some(t) = tags.get("title").and_then(|x| x.as_str()) {
                            if !t.trim().is_empty() {
                                title = t.trim().to_string();
                            }
                        }
                        if let Some(a) = tags.get("artist").and_then(|x| x.as_str()) {
                            if !a.trim().is_empty() {
                                artist = a.trim().to_string();
                            }
                        }
                    }
                }
            }
        }
    }
    Track {
        path: path.to_path_buf(),
        title,
        artist,
        duration,
        size,
    }
}

fn scan_folder(folder: &Path) -> Vec<Track> {
    let mut files: Vec<PathBuf> = walk_files(folder)
        .into_iter()
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .map(|e| AUDIO_EXTS.contains(&e.to_ascii_lowercase().as_str()))
                .unwrap_or(false)
        })
        .collect();
    files.sort();
    files.iter().map(|p| probe_track(p)).collect()
}

fn fmt_dur(sec: f64) -> String {
    let s = sec.round() as i64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

struct LibraryApp {
    folder: String,
    tracks: Vec<Track>,
    search: String,
    selected: Option<usize>,
    stream: Option<(rodio::OutputStream, rodio::OutputStreamHandle)>,
    sink: Option<rodio::Sink>,
    status: String,
}

impl LibraryApp {
    fn rescan(&mut self) {
        self.tracks = scan_folder(Path::new(self.folder.trim()));
        self.status = format!("{} trek ditemukan di {}", self.tracks.len(), self.folder.trim());
    }
    fn play_selected(&mut self) {
        let Some(i) = self.selected else {
            self.status = "Pilih trek dulu.".into();
            return;
        };
        let Some(track) = self.tracks.get(i).cloned() else { return };
        if self.stream.is_none() {
            self.stream = rodio::OutputStream::try_default().ok();
        }
        let Some((_, handle)) = &self.stream else {
            self.status = "Tidak ada perangkat audio.".into();
            return;
        };
        if self.sink.is_none() {
            match rodio::Sink::try_new(handle) {
                Ok(s) => self.sink = Some(s),
                Err(e) => {
                    self.status = format!("Audio tidak tersedia: {e}");
                    return;
                }
            }
        }
        match std::fs::read(&track.path) {
            Ok(bytes) => match rodio::Decoder::new(Cursor::new(bytes)) {
                Ok(dec) => {
                    if let Some(sink) = &self.sink {
                        sink.stop();
                        sink.append(dec);
                        self.status = format!("Memutar: {} — {}", track.artist, track.title);
                    }
                }
                Err(e) => self.status = format!("Format tidak bisa diputar rodio: {e}"),
            },
            Err(e) => self.status = format!("Gagal membaca file: {e}"),
        }
    }
    fn stop(&mut self) {
        if let Some(sink) = &self.sink {
            sink.stop();
        }
        self.status = "Berhenti.".into();
    }
}

impl eframe::App for LibraryApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let _ = ctx;
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🎵 Music Library");
                ui.add(egui::TextEdit::singleline(&mut self.folder).desired_width(360.0).hint_text("folder-musik"));
                if ui.button("🔍 Pindai folder").clicked() {
                    self.rescan();
                }
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(180.0));
            });
            ui.horizontal(|ui| {
                if ui.button("▶ Putar terpilih").clicked() {
                    self.play_selected();
                }
                if ui.button("⏹ Stop").clicked() {
                    self.stop();
                }
                ui.label(&self.status);
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let needle = self.search.to_ascii_lowercase();
            let total_dur: f64 = self.tracks.iter().map(|t| t.duration).sum();
            ui.label(format!(
                "{} trek · total durasi {}",
                self.tracks.len(),
                fmt_dur(total_dur)
            ));
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("tracks").striped(true).show(ui, |ui| {
                    for h in ["Judul", "Artis", "Durasi", "Ukuran"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for (i, t) in self.tracks.clone().iter().enumerate() {
                        if !needle.is_empty()
                            && !t.title.to_ascii_lowercase().contains(&needle)
                            && !t.artist.to_ascii_lowercase().contains(&needle)
                        {
                            continue;
                        }
                        let selected = self.selected == Some(i);
                        if ui.selectable_label(selected, &t.title).clicked() {
                            self.selected = Some(i);
                        }
                        ui.label(&t.artist);
                        ui.label(fmt_dur(t.duration));
                        ui.label(format_size(t.size));
                        ui.end_row();
                    }
                });
                if self.tracks.is_empty() {
                    ui.label("Belum ada trek — pindai folder berisi mp3/wav/ogg/flac/m4a.");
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
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("music-library-gui [folder] — pindai metadata musik (ffprobe) + putar. --smoke tes scan folder temp.");
        return;
    }
    if has_flag(&a, "--smoke") {
        if Path::new(&folder).is_dir() && scan_folder(Path::new(&folder)).len() > 0 {
            let tracks = scan_folder(Path::new(&folder));
            println!("smoke: {} trek di {folder}", tracks.len());
            for t in tracks.iter().take(4) {
                println!("  {} — {} ({})", t.artist, t.title, fmt_dur(t.duration));
            }
            return;
        }
        // buat mp3 uji berisi nada via ffmpeg lalu pindai
        let tmp = std::env::temp_dir().join("batch12-music-smoke");
        let _ = std::fs::create_dir_all(&tmp);
        let src = tmp.join("nada-uji.mp3");
        let out = Command::new("ffmpeg")
            .args([
                "-y", "-f", "lavfi", "-i", "sine=frequency=440:duration=2",
                "-metadata", "title=Nada Uji", "-metadata", "artist=Batch12",
                "-c:a", "libmp3lame", "-b:a", "128k", &src.display().to_string(),
            ])
            .output();
        match out {
            Ok(o) if o.status.success() => {
                let tracks = scan_folder(&tmp);
                println!("smoke: {} trek di folder uji", tracks.len());
                if let Some(t) = tracks.first() {
                    println!("  {} — {} ({})", t.artist, t.title, fmt_dur(t.duration));
                }
            }
            _ => println!("smoke: ffmpeg gagal membuat mp3 uji (folder {folder} juga tak terbaca)"),
        }
        let _ = std::fs::remove_dir_all(&tmp);
        return;
    }
    let mut app = LibraryApp {
        folder: folder.clone(),
        tracks: Vec::new(),
        search: String::new(),
        selected: None,
        stream: None,
        sink: None,
        status: String::new(),
    };
    if Path::new(&folder).is_dir() {
        app.rescan();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1060.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Music Library", options, Box::new(move |_cc| Ok(Box::new(app))));
}
