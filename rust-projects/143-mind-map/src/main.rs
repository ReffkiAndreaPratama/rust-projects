//! Mind Map GUI — kanvas node & konektor yang bisa diseret, tersimpan JSON.
//! Seret node untuk memindah. Mode Hubungkan: klik node asal lalu node tujuan.
//! Contoh: mind-map [--smoke]

use std::fs;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value};

#[derive(Clone)]
struct Node {
    id: u64,
    text: String,
    x: f32, // 0..1 relatif kanvas
    y: f32,
}

struct MindApp {
    file: String,
    nodes: Vec<Node>,
    edges: Vec<(u64, u64)>,
    selected: Option<u64>,
    connect_mode: bool,
    connect_from: Option<u64>,
    drag_id: Option<u64>,
    new_text: String,
    status: String,
}

impl MindApp {
    fn load(file: &str) -> Self {
        let mut app = MindApp {
            file: file.to_string(),
            nodes: Vec::new(),
            edges: Vec::new(),
            selected: None,
            connect_mode: false,
            connect_from: None,
            drag_id: None,
            new_text: String::new(),
            status: String::new(),
        };
        if let Ok(text) = fs::read_to_string(file) {
            if let Ok(v) = parse(&text) {
                if let Some(JsonValue::Arr(items)) = v.get("nodes") {
                    for it in items {
                        app.nodes.push(Node {
                            id: it.get("id").and_then(|x| x.as_f64()).unwrap_or(0.0) as u64,
                            text: it.get("text").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                            x: it.get("x").and_then(|x| x.as_f64()).unwrap_or(0.5) as f32,
                            y: it.get("y").and_then(|x| x.as_f64()).unwrap_or(0.5) as f32,
                        });
                    }
                }
                if let Some(JsonValue::Arr(items)) = v.get("edges") {
                    for it in items {
                        if let JsonValue::Arr(pair) = it {
                            if pair.len() == 2 {
                                app.edges.push((
                                    pair[0].as_f64().unwrap_or(0.0) as u64,
                                    pair[1].as_f64().unwrap_or(0.0) as u64,
                                ));
                            }
                        }
                    }
                }
            }
        }
        if app.nodes.is_empty() {
            app.nodes = vec![
                Node { id: 1, text: "Ide utama".into(), x: 0.5, y: 0.5 },
                Node { id: 2, text: "Cabang A".into(), x: 0.25, y: 0.3 },
                Node { id: 3, text: "Cabang B".into(), x: 0.75, y: 0.3 },
                Node { id: 4, text: "Detail".into(), x: 0.25, y: 0.72 },
            ];
            app.edges = vec![(1, 2), (1, 3), (2, 4)];
            app.status = "Contoh peta dimuat — simpan untuk menyimpan ke file.".into();
        }
        app
    }
    fn persist(&self) {
        let nodes = JsonValue::Arr(
            self.nodes
                .iter()
                .map(|n| {
                    JsonValue::Obj(vec![
                        ("id".into(), JsonValue::Num(n.id as f64)),
                        ("text".into(), JsonValue::Str(n.text.clone())),
                        ("x".into(), JsonValue::Num(n.x as f64)),
                        ("y".into(), JsonValue::Num(n.y as f64)),
                    ])
                })
                .collect(),
        );
        let edges = JsonValue::Arr(
            self.edges
                .iter()
                .map(|(a, b)| JsonValue::Arr(vec![JsonValue::Num(*a as f64), JsonValue::Num(*b as f64)]))
                .collect(),
        );
        let root = JsonValue::Obj(vec![("nodes".into(), nodes), ("edges".into(), edges)]);
        let _ = fs::write(&self.file, root.to_pretty(0));
    }
    fn next_id(&self) -> u64 {
        self.nodes.iter().map(|n| n.id).max().unwrap_or(0) + 1
    }
    fn node_pos(&self, id: u64) -> Option<(f32, f32)> {
        self.nodes.iter().find(|n| n.id == id).map(|n| (n.x, n.y))
    }
}

impl eframe::App for MindApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.new_text).desired_width(220.0).hint_text("Node baru..."));
                if ui.button("＋ Node").clicked() {
                    let text = self.new_text.trim().to_string();
                    if !text.is_empty() {
                        let id = self.next_id();
                        let off = (self.nodes.len() % 5) as f32 * 0.06;
                        self.nodes.push(Node {
                            id,
                            text,
                            x: (0.5 + off).min(0.92),
                            y: (0.55f32).min(0.92),
                        });
                        self.new_text.clear();
                        self.persist();
                    }
                }
                let mut cm = self.connect_mode;
                if ui.checkbox(&mut cm, "Mode hubungkan").changed() {
                    self.connect_mode = cm;
                    self.connect_from = None;
                }
                if let Some(sel) = self.selected {
                    if ui.button("🗑 Hapus node").clicked() {
                        self.nodes.retain(|n| n.id != sel);
                        self.edges.retain(|(a, b)| *a != sel && *b != sel);
                        self.selected = None;
                        self.persist();
                    }
                }
                if ui.button("💾 Simpan").clicked() {
                    self.persist();
                    self.status = format!("Tersimpan ke {} ({} node, {} konektor)", self.file, self.nodes.len(), self.edges.len());
                }
            });
            ui.label(&self.status);
            if self.connect_mode {
                ui.label(match self.connect_from {
                    Some(id) => format!("Klik node tujuan untuk menghubungkan dari node {id}..."),
                    None => "Klik node asal untuk mulai menghubungkan.".to_string(),
                });
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let avail = ui.available_size();
            let (rect, resp) = ui.allocate_exact_size(avail, egui::Sense::click_and_drag());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, egui::Rounding::ZERO, egui::Color32::from_rgb(22, 24, 30));

            let to_screen = |nx: f32, ny: f32| {
                egui::pos2(rect.min.x + nx * rect.width(), rect.min.y + ny * rect.height())
            };
            // konektor
            for &(a, b) in &self.edges {
                if let (Some(pa), Some(pb)) = (self.node_pos(a), self.node_pos(b)) {
                    painter.line_segment(
                        [to_screen(pa.0, pa.1), to_screen(pb.0, pb.1)],
                        egui::Stroke::new(2.0, egui::Color32::from_rgb(110, 150, 220)),
                    );
                }
            }
            // node-node
            let mut clicked_node: Option<u64> = None;
            for node in self.nodes.clone() {
                let c = to_screen(node.x, node.y);
                let radius = 42.0f32;
                let fill = if self.selected == Some(node.id) {
                    egui::Color32::from_rgb(70, 120, 200)
                } else if self.connect_from == Some(node.id) {
                    egui::Color32::from_rgb(200, 140, 60)
                } else {
                    egui::Color32::from_rgb(52, 64, 92)
                };
                painter.circle_filled(c, radius, fill);
                painter.circle_stroke(c, radius, egui::Stroke::new(1.5, egui::Color32::LIGHT_GRAY));
                painter.text(
                    c,
                    egui::Align2::CENTER_CENTER,
                    node.text.chars().take(14).collect::<String>(),
                    egui::FontId::proportional(14.0),
                    egui::Color32::WHITE,
                );
                let _ = clicked_node;
            }

            // interaksi pointer
            if resp.is_pointer_button_down_on() {
                if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                    if rect.contains(pos) {
                        let nx = (pos.x - rect.min.x) / rect.width();
                        let ny = (pos.y - rect.min.y) / rect.height();
                        // hit test node terdekat dalam radius layar
                        let hit = self.nodes.iter().find(|n| {
                            let c = to_screen(n.x, n.y);
                            (c - pos).length() <= 46.0
                        }).map(|n| n.id);
                        match hit {
                            Some(id) => {
                                if self.connect_mode {
                                    match self.connect_from {
                                        None => self.connect_from = Some(id),
                                        Some(from) if from != id => {
                                            if !self.edges.contains(&(from, id)) && !self.edges.contains(&(id, from)) {
                                                self.edges.push((from, id));
                                                self.persist();
                                            }
                                            self.connect_from = None;
                                        }
                                        _ => {}
                                    }
                                } else {
                                    self.selected = Some(id);
                                    self.drag_id = Some(id);
                                    if let Some(node) = self.nodes.iter_mut().find(|n| n.id == id) {
                                        node.x = nx.clamp(0.0, 1.0);
                                        node.y = ny.clamp(0.0, 1.0);
                                    }
                                }
                            }
                            None => {
                                if !self.connect_mode {
                                    self.selected = None;
                                }
                            }
                        }
                    }
                }
            } else {
                if self.drag_id.take().is_some() {
                    self.persist();
                }
            }
            let _ = resp;
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "mindmap.json".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("mind-map — peta pikiran GUI (seret node). --smoke untuk tes muat.");
        return;
    }
    let app = MindApp::load(&file);
    if a.iter().any(|x| x == "--smoke") {
        println!(
            "smoke: {} node, {} konektor di {file}",
            app.nodes.len(),
            app.edges.len()
        );
        return;
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1020.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Mind Map",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
