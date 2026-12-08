//! DNS Tool GUI — query DNS via Google Public DNS JSON API (HTTPS).
//! Contoh: dns-tool [domain] [--smoke]

use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value, http_get};

const TYPES: [(&str, u32); 8] = [
    ("A", 1),
    ("AAAA", 28),
    ("CNAME", 5),
    ("MX", 15),
    ("NS", 2),
    ("TXT", 16),
    ("SOA", 6),
    ("ANY", 255),
];

#[derive(Clone)]
struct Record {
    name: String,
    rtype: String,
    ttl: i64,
    data: String,
}

fn query_dns(domain: &str, rtype_code: u32) -> Result<Vec<Record>, String> {
    let url = format!(
        "https://dns.google/resolve?name={}&type={}",
        domain.trim(),
        rtype_code
    );
    let text = http_get(&url)?;
    let v = parse(&text).map_err(|e| e.to_string())?;
    let type_name = |code: i64| -> String {
        TYPES
            .iter()
            .find(|(_, c)| *c as i64 == code)
            .map(|(n, _)| n.to_string())
            .unwrap_or_else(|| code.to_string())
    };
    let mut out: Vec<Record> = Vec::new();
    if let Some(JsonValue::Arr(items)) = v.get("Answer") {
        for it in items {
            out.push(Record {
                name: it.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                rtype: it
                    .get("type")
                    .and_then(|x| x.as_f64())
                    .map(|n| type_name(n as i64))
                    .unwrap_or_default(),
                ttl: it.get("TTL").and_then(|x| x.as_f64()).unwrap_or(0.0) as i64,
                data: it.get("data").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            });
        }
    }
    Ok(out)
}

struct DnsApp {
    domain: String,
    type_idx: usize,
    records: Vec<Record>,
    status: String,
}

impl DnsApp {
    fn query(&mut self) {
        match query_dns(self.domain.trim(), TYPES[self.type_idx].1) {
            Ok(records) => {
                self.status = format!("{} record {} ditemukan.", records.len(), TYPES[self.type_idx].0);
                self.records = records;
            }
            Err(e) => self.status = format!("Query gagal: {e}"),
        }
    }
}

impl eframe::App for DnsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.domain).desired_width(340.0).hint_text("example.com"));
                egui::ComboBox::from_label("Tipe")
                    .selected_text(TYPES[self.type_idx].0)
                    .show_ui(ui, |ui| {
                        for (i, (name, _)) in TYPES.iter().enumerate() {
                            ui.selectable_value(&mut self.type_idx, i, *name);
                        }
                    });
                if ui.button("🔍 Query").clicked() {
                    self.query();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("dns").striped(true).show(ui, |ui| {
                    for h in ["Nama", "Tipe", "TTL (detik)", "Data"] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    for r in &self.records {
                        ui.label(&r.name);
                        ui.label(&r.rtype);
                        ui.label(r.ttl.to_string());
                        ui.label(&r.data);
                        ui.end_row();
                    }
                });
                if self.records.is_empty() {
                    ui.label("Tidak ada record (atau belum query).");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let domain = flag_value(&a, "--domain")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "example.com".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("dns-tool [domain] — query DNS via Google DoH JSON. --smoke [domain] [tipe].");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let rtype = flag_value(&a, "--type")
            .and_then(|t| TYPES.iter().find(|(n, _)| n.eq_ignore_ascii_case(&t)).map(|(_, c)| *c))
            .unwrap_or(1);
        match query_dns(&domain, rtype) {
            Ok(records) => {
                println!("smoke: {} record untuk {domain}", records.len());
                if let Some(first) = records.first() {
                    println!("  {} {} {}", first.name, first.rtype, first.data);
                }
            }
            Err(e) => println!("smoke: gagal query: {e}"),
        }
        return;
    }
    let mut app = DnsApp {
        domain,
        type_idx: 0,
        records: Vec::new(),
        status: String::new(),
    };
    app.query();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 620.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "DNS Tool",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
