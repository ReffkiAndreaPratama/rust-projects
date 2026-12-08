//! WHOIS/RDAP GUI — lookup domain atau IP lewat RDAP publik (rdap.org),
//! tampilkan registrar/status, tanggal penting, dan nameserver.
//! Contoh: whois-gui [example.com] [--smoke]

use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value, has_flag, http_get};

#[derive(Clone)]
struct RdapInfo {
    title: String,
    status: Vec<String>,
    events: Vec<(String, String)>,
    nameservers: Vec<String>,
    registrar_note: String,
}

fn kind_of_query(q: &str) -> &'static str {
    let q = q.trim();
    let is_ip = q.split('.').count() == 4 && q.chars().all(|c| c.is_ascii_digit() || c == '.');
    if is_ip { "ip" } else { "domain" }
}

fn rdap_query(query: &str) -> Result<RdapInfo, String> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return Err("query kosong".into());
    }
    let kind = kind_of_query(&q);
    let url = format!("https://rdap.org/{kind}/{q}");
    let text = http_get(&url)?;
    let v = parse(&text).map_err(|e| format!("respons RDAP bukan JSON: {e}"))?;
    let title = v
        .get("ldhName")
        .and_then(|x| x.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| q.clone());
    let status: Vec<String> = match v.get("status") {
        Some(JsonValue::Arr(a)) => a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect(),
        _ => Vec::new(),
    };
    let mut events: Vec<(String, String)> = Vec::new();
    if let Some(JsonValue::Arr(a)) = v.get("events") {
        for e in a {
            let action = e.get("eventAction").and_then(|x| x.as_str()).unwrap_or("?");
            let date = e.get("eventDate").and_then(|x| x.as_str()).unwrap_or("?");
            events.push((action.to_string(), date.to_string()));
        }
    }
    let mut nameservers: Vec<String> = Vec::new();
    if let Some(JsonValue::Arr(a)) = v.get("nameservers") {
        for ns in a {
            if let Some(name) = ns.get("ldhName").and_then(|x| x.as_str()) {
                nameservers.push(name.to_string());
            }
        }
    }
    // catatan entitas (registrar biasanya di remarks/entities — ambil judul entitas pertama)
    let mut registrar_note = String::new();
    if let Some(JsonValue::Arr(entities)) = v.get("entities") {
        for ent in entities {
            if let Some(handle) = ent.get("handle").and_then(|x| x.as_str()) {
                registrar_note = format!("Entitas pertama: {handle}");
                break;
            }
        }
    }
    Ok(RdapInfo {
        title,
        status,
        events,
        nameservers,
        registrar_note,
    })
}

struct WhoisApp {
    query: String,
    info: Option<RdapInfo>,
    status: String,
}

impl WhoisApp {
    fn lookup(&mut self) {
        match rdap_query(&self.query) {
            Ok(info) => {
                self.status = format!(
                    "{} ter-resolve lewat RDAP ({} event, {} nameserver)",
                    info.title,
                    info.events.len(),
                    info.nameservers.len()
                );
                self.info = Some(info);
            }
            Err(e) => {
                self.info = None;
                self.status = format!("Lookup gagal: {e}");
            }
        }
    }
}

impl eframe::App for WhoisApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let _ = ctx;
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🔎 WHOIS / RDAP Lookup");
                ui.add(egui::TextEdit::singleline(&mut self.query).desired_width(360.0).hint_text("example.com / 1.1.1.1"));
                if ui.button("Lookup").clicked() {
                    self.lookup();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                match &self.info {
                    None => {
                        ui.label("Masukkan domain atau alamat IP lalu klik Lookup.");
                    }
                    Some(info) => {
                        ui.label(egui::RichText::new(&info.title).size(20.0).strong());
                        if !info.registrar_note.is_empty() {
                            ui.label(&info.registrar_note);
                        }
                        ui.separator();
                        ui.heading("Status");
                        if info.status.is_empty() {
                            ui.label("(tidak dilaporkan)");
                        }
                        for s in &info.status {
                            ui.label(format!("• {s}"));
                        }
                        ui.heading("Tanggal penting");
                        if info.events.is_empty() {
                            ui.label("(tidak dilaporkan)");
                        }
                        for (action, date) in &info.events {
                            ui.label(format!("{} — {}", action, date));
                        }
                        ui.heading("Nameserver");
                        if info.nameservers.is_empty() {
                            ui.label("(tidak dilaporkan / bukan domain)");
                        }
                        for ns in &info.nameservers {
                            ui.label(egui::RichText::new(ns).monospace());
                        }
                    }
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let query = flag_value(&a, "--query")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "example.com".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("whois-gui [domain|ip] — lookup RDAP publik. --smoke [domain] tes lookup nyata.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match rdap_query(&query) {
            Ok(info) => {
                println!("smoke: {} status={:?}", info.title, info.status);
                for (action, date) in info.events.iter().take(4) {
                    println!("  {action}: {date}");
                }
                println!("  nameserver: {:?}", info.nameservers.iter().take(3).collect::<Vec<_>>());
            }
            Err(e) => println!("smoke: gagal lookup {query}: {e}"),
        }
        return;
    }
    let mut app = WhoisApp {
        query: query.clone(),
        info: None,
        status: String::new(),
    };
    app.lookup();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([880.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("WHOIS Lookup", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_detection() {
        assert_eq!(kind_of_query("1.1.1.1"), "ip");
        assert_eq!(kind_of_query("example.com"), "domain");
        assert_eq!(kind_of_query("8.8.8.8"), "ip");
    }
}
