//! Earthquake Monitor GUI — gempa terkini Indonesia dari BMKG
//! (autogempa & gempaterkini JSON publik). Contoh: earthquake-monitor-gui [--smoke]

use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, has_flag, http_get};

#[derive(Clone)]
struct Quake {
    tanggal: String,
    jam: String,
    magnitude: f64,
    depth: String,
    region: String,
    potensi: String,
    lat: f64,
    lon: f64,
}

fn parse_coord(s: &str) -> f64 {
    let t = s.trim();
    let lower = t.to_ascii_lowercase();
    let num: f64 = t
        .split_whitespace()
        .next()
        .unwrap_or("")
        .parse()
        .unwrap_or(0.0);
    if lower.contains("ls") || lower.contains("bb") {
        -num.abs()
    } else {
        num
    }
}

fn quake_from(v: &JsonValue) -> Quake {
    let get = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    Quake {
        tanggal: get("Tanggal"),
        jam: get("Jam"),
        magnitude: v.get("Magnitude").and_then(|x| x.as_str()).and_then(|s| s.parse().ok()).unwrap_or(0.0),
        depth: get("Kedalaman"),
        region: get("Wilayah"),
        potensi: get("Potensi"),
        lat: parse_coord(&get("Lintang")),
        lon: parse_coord(&get("Bujur")),
    }
}

fn fetch_latest() -> Result<Quake, String> {
    let body = http_get("https://data.bmkg.go.id/DataMKG/TEWS/autogempa.json")?;
    let v = parse(&body).map_err(|e| format!("JSON BMKG tidak valid: {e}"))?;
    let gempa = v
        .get("Infogempa")
        .and_then(|i| i.get("gempa"))
        .ok_or("struktur Infogempa.gempa tidak ditemukan")?;
    Ok(quake_from(gempa))
}

fn fetch_recent() -> Result<Vec<Quake>, String> {
    let body = http_get("https://data.bmkg.go.id/DataMKG/TEWS/gempaterkini.json")?;
    let v = parse(&body).map_err(|e| format!("JSON BMKG tidak valid: {e}"))?;
    match v.get("Infogempa").and_then(|i| i.get("gempa")) {
        Some(JsonValue::Arr(items)) => Ok(items.iter().map(quake_from).collect()),
        _ => Err("struktur Infogempa.gempa[] tidak ditemukan".into()),
    }
}

fn mag_color(m: f64) -> egui::Color32 {
    if m >= 6.0 {
        egui::Color32::RED
    } else if m >= 5.0 {
        egui::Color32::from_rgb(255, 140, 60)
    } else if m >= 4.0 {
        egui::Color32::from_rgb(240, 200, 80)
    } else {
        egui::Color32::LIGHT_GRAY
    }
}

struct QuakeApp {
    quakes: Vec<Quake>,
    selected: Option<usize>,
    status: String,
}

impl QuakeApp {
    fn refresh(&mut self) {
        match fetch_recent() {
            Ok(v) => {
                self.status = format!("{} gempa terkini dari BMKG.", v.len());
                self.quakes = v;
                self.selected = if self.quakes.is_empty() { None } else { Some(0) };
            }
            Err(e) => {
                // coba endpoint autogempa sebagai fallback
                match fetch_latest() {
                    Ok(q) => {
                        self.status = format!("Hanya gempa terbaru tersedia ({e})");
                        self.quakes = vec![q];
                        self.selected = Some(0);
                    }
                    Err(e2) => self.status = format!("Gagal mengambil data BMKG: {e} / {e2}"),
                }
            }
        }
    }
}

impl eframe::App for QuakeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🌋 Earthquake Monitor (BMKG)");
                if ui.button("↻ Muat ulang").clicked() {
                    self.refresh();
                }
            });
            ui.label(&self.status);
        });
        egui::SidePanel::left("quakes").default_width(520.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, q) in self.quakes.clone().iter().enumerate() {
                    let selected = self.selected == Some(i);
                    if ui.selectable_label(
                        selected,
                        format!("M{:.1} — {} {}", q.magnitude, q.tanggal, q.jam),
                    )
                    .clicked()
                    {
                        self.selected = Some(i);
                    }
                }
                if self.quakes.is_empty() {
                    ui.label("Belum ada data — klik Muat ulang.");
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.selected.and_then(|i| self.quakes.get(i)) {
                Some(q) => {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.label(egui::RichText::new(format!("M {:.1}", q.magnitude)).size(28.0).strong().color(mag_color(q.magnitude)));
                        egui::Grid::new("quake").striped(true).show(ui, |ui| {
                            let row = |ui: &mut egui::Ui, k: &str, v: &str| {
                                ui.label(egui::RichText::new(k).strong());
                                ui.label(v);
                                ui.end_row();
                            };
                            row(ui, "Waktu", &format!("{} {}", q.tanggal, q.jam));
                            row(ui, "Kedalaman", &q.depth);
                            row(ui, "Wilayah", &q.region);
                            row(ui, "Koordinat", &format!("{:.3}, {:.3} (LS/BT bila negatif LS)", q.lat, q.lon));
                            row(ui, "Potensi", &q.potensi);
                        });
                        ui.separator();
                        let maps_url = format!("https://www.openstreetmap.org/?mlat={:.5}&mlon={:.5}#map=8/{:.5}/{:.5}", q.lat, q.lon, q.lat, q.lon);
                        if ui.button("🗺 Buka di OpenStreetMap (salin URL)").clicked() {
                            ctx.copy_text(maps_url.clone());
                            self.status = format!("URL peta disalin: {maps_url}");
                        }
                    });
                }
                None => {
                    ui.label("Muat data untuk melihat detail gempa.");
                }
            }
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("earthquake-monitor-gui — gempa BMKG terkini (autogempa+gempaterkini). --smoke tes ambil data.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match fetch_latest() {
            Ok(q) => println!(
                "smoke: M{:.1} {} {} kedalaman {} wilayah={} koordinat {}",
                q.magnitude, q.tanggal, q.jam, q.depth, q.region, q.lat
            ),
            Err(e) => println!("smoke: autogempa gagal: {e}"),
        }
        match fetch_recent() {
            Ok(v) => println!("smoke: {} gempa di daftar terkini", v.len()),
            Err(e) => println!("smoke: gempaterkini gagal: {e}"),
        }
        return;
    }
    let mut app = QuakeApp {
        quakes: Vec::new(),
        selected: None,
        status: String::new(),
    };
    app.refresh();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1080.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Earthquake Monitor", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coord_signs() {
        assert!((parse_coord("5.12 LS") + 5.12).abs() < 1e-9);
        assert!((parse_coord("119.50 BT") - 119.50).abs() < 1e-9);
    }
}
