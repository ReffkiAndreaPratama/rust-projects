//! Regex Studio GUI — uji pola regex secara live dengan highlight & capture groups.
//! Contoh: regex-studio [--smoke]

use tools_shared::args;

#[derive(Clone)]
struct MatchInfo {
    start: usize,
    end: usize,
    text: String,
    groups: Vec<Option<String>>,
}

struct RegexApp {
    pattern: String,
    text: String,
    matches: Vec<MatchInfo>,
    error: String,
    last_pattern: String,
    last_text: String,
}

impl RegexApp {
    fn recompute(&mut self) {
        if self.pattern == self.last_pattern && self.text == self.last_text {
            return;
        }
        self.last_pattern = self.pattern.clone();
        self.last_text = self.text.clone();
        self.matches.clear();
        self.error.clear();
        if self.pattern.is_empty() {
            return;
        }
        match regex::Regex::new(&self.pattern) {
            Ok(re) => {
                for cap in re.captures_iter(&self.text) {
                    let m = cap.get(0).unwrap();
                    self.matches.push(MatchInfo {
                        start: m.start(),
                        end: m.end(),
                        text: m.as_str().to_string(),
                        groups: cap.iter().map(|g| g.map(|x| x.as_str().to_string())).collect(),
                    });
                }
            }
            Err(e) => self.error = format!("Pola tidak valid: {e}"),
        }
    }
}

impl eframe::App for RegexApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.recompute();
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Pola:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.pattern)
                        .desired_width(520.0)
                        .font(egui::FontId::monospace(14.0))
                        .hint_text("\\d+"),
                );
            });
            if !self.error.is_empty() {
                ui.label(egui::RichText::new(&self.error).color(egui::Color32::RED));
            } else {
                ui.label(format!("{} kecocokan", self.matches.len()));
            }
        });
        egui::SidePanel::right("groups").default_width(360.0).show(ctx, |ui| {
            ui.heading("Kecocokan & grup");
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, m) in self.matches.iter().enumerate() {
                    ui.label(egui::RichText::new(format!("#{} [{}, {}) {:?}", i + 1, m.start, m.end, m.text)).strong());
                    for (gi, g) in m.groups.iter().enumerate() {
                        ui.label(format!("  ${gi} = {:?}", g.as_deref().unwrap_or("(tidak ikut)")));
                    }
                    ui.separator();
                }
                if self.matches.is_empty() && self.error.is_empty() {
                    ui.label("Tidak ada kecocokan.");
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Teks (kecocokan disorot)");
            // segmen teks dengan highlight
            ui.horizontal_wrapped(|ui| {
                let bytes = self.text.as_bytes();
                let mut at = 0usize;
                let segs: Vec<(usize, usize, bool)> = {
                    let mut v: Vec<(usize, usize, bool)> = Vec::new();
                    for m in &self.matches {
                        if m.start > at {
                            v.push((at, m.start, false));
                        }
                        v.push((m.start, m.end, true));
                        at = m.end;
                    }
                    if at < self.text.len() {
                        v.push((at, self.text.len(), false));
                    }
                    if v.is_empty() {
                        v.push((0, self.text.len(), false));
                    }
                    v
                };
                for (s, e, hl) in segs {
                    let slice = &self.text[s..e];
                    let _ = bytes;
                    if hl {
                        ui.label(
                            egui::RichText::new(slice)
                                .background_color(egui::Color32::from_rgb(120, 90, 20))
                                .color(egui::Color32::WHITE),
                        );
                    } else {
                        ui.label(slice);
                    }
                }
            });
            ui.separator();
            ui.label("Teks uji:");
            ui.add(
                egui::TextEdit::multiline(&mut self.text)
                    .desired_width(f32::INFINITY)
                    .desired_rows(8)
                    .font(egui::FontId::monospace(13.0)),
            );
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("regex-studio — studio regex GUI (live highlight + capture groups). --smoke untuk tes.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match regex::Regex::new(r"(\w+)@(\w+)") {
            Ok(re) => {
                let n = re.captures_iter("kirim ke tama@mail.id dan a@b.co").count();
                println!("smoke: pola email menemukan {n} kecocokan");
            }
            Err(e) => println!("smoke: pola gagal: {e}"),
        }
        return;
    }
    let app = RegexApp {
        pattern: r"(\w+)@(\w+)".into(),
        text: "Kirim ke tama@mail.id dan juga ke admin@web.id hari ini.".into(),
        matches: Vec::new(),
        error: String::new(),
        last_pattern: String::new(),
        last_text: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1020.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Regex Studio",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
