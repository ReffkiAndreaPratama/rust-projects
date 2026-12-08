//! API Client GUI — klien REST lite: method, URL, headers & body, respons JSON.
//! Terinspirasi Postman/Insomnia (versi mungil). Contoh: api-client [--smoke <url>]

use std::time::Duration;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, http_get};

const METHODS: [&str; 5] = ["GET", "POST", "PUT", "PATCH", "DELETE"];

#[derive(Clone)]
struct HistoryItem {
    label: String,
    status: String,
}

fn do_request(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: &str,
) -> (String, String) {
    let mut req = ureq::request(method, url).timeout(Duration::from_secs(20));
    for (k, v) in headers {
        req = req.set(k, v);
    }
    let result = if body.trim().is_empty() {
        req.call()
    } else {
        req.send_string(body)
    };
    match result {
        Ok(resp) => {
            let status = resp.status().to_string();
            let mut header_lines: Vec<String> = Vec::new();
            for name in resp.headers_names() {
                if let Some(v) = resp.header(&name) {
                    header_lines.push(format!("{name}: {v}"));
                }
            }
            let text = resp.into_string().unwrap_or_default();
            (status, format!("{}\n\n{}", header_lines.join("\n"), pretty_or_raw(&text)))
        }
        Err(ureq::Error::Status(code, resp)) => {
            let text = resp.into_string().unwrap_or_default();
            (code.to_string(), pretty_or_raw(&text))
        }
        Err(e) => (format!("ERROR: {e}"), String::new()),
    }
}

fn pretty_or_raw(text: &str) -> String {
    match parse(text) {
        Ok(v) => v.to_pretty(0),
        Err(_) => text.to_string(),
    }
}

fn parse_headers(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| {
            let (k, v) = l.split_once(':')?;
            let k = k.trim();
            if k.is_empty() { None } else { Some((k.to_string(), v.trim().to_string())) }
        })
        .collect()
}

struct ApiApp {
    method_idx: usize,
    url: String,
    headers_text: String,
    body: String,
    resp_status: String,
    resp_body: String,
    history: Vec<HistoryItem>,
    sending: bool,
}

impl ApiApp {
    fn send(&mut self) {
        self.sending = true;
        let (status, body) = do_request(
            METHODS[self.method_idx],
            self.url.trim(),
            &parse_headers(&self.headers_text),
            &self.body,
        );
        self.sending = false;
        self.resp_status = status.clone();
        self.resp_body = body;
        self.history
            .push(HistoryItem {
                label: format!("{} {}", METHODS[self.method_idx], self.url.trim()),
                status,
            });
    }
}

impl eframe::App for ApiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                egui::ComboBox::from_label("Method")
                    .selected_text(METHODS[self.method_idx])
                    .show_ui(ui, |ui| {
                        for (i, m) in METHODS.iter().enumerate() {
                            ui.selectable_value(&mut self.method_idx, i, *m);
                        }
                    });
                ui.add(egui::TextEdit::singleline(&mut self.url).desired_width(520.0).hint_text("https://api.contoh.com/items"));
                if ui.button("Kirim 🚀").clicked() {
                    self.send();
                }
            });
        });
        egui::SidePanel::left("req").default_width(380.0).show(ctx, |ui| {
            ui.heading("Headers (satu per baris: Kunci: Nilai)");
            ui.add(
                egui::TextEdit::multiline(&mut self.headers_text)
                    .desired_width(340.0)
                    .desired_rows(4)
                    .hint_text("Content-Type: application/json"),
            );
            ui.heading("Body");
            ui.add(
                egui::TextEdit::multiline(&mut self.body)
                    .desired_width(340.0)
                    .desired_rows(10)
                    .hint_text("{\"kunci\": \"nilai\"}"),
            );
            ui.separator();
            ui.heading("Riwayat");
            egui::ScrollArea::vertical().show(ui, |ui| {
                for h in self.history.iter().rev().take(30) {
                    ui.label(format!("{} → {}", h.label, h.status));
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading(format!("Respons {}", self.resp_status));
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(egui::RichText::new(&self.resp_body).monospace());
                if self.resp_body.is_empty() {
                    ui.label("Belum ada respons. Klik Kirim.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("api-client — klien REST GUI (method/URL/headers/body, respons JSON). --smoke [url] untuk tes GET.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let url = a
            .iter()
            .find(|w| !w.starts_with('-'))
            .cloned()
            .unwrap_or_else(|| "https://example.com".into());
        // jalur cepat tanpa header/body untuk GET sederhana
        match http_get(&url) {
            Ok(_) => {
                let (status, _) = do_request("GET", &url, &[], "");
                println!("smoke: GET {url} -> {status}");
            }
            Err(e) => println!("smoke: gagal: {e}"),
        }
        return;
    }
    let app = ApiApp {
        method_idx: 0,
        url: "https://example.com".into(),
        headers_text: String::new(),
        body: String::new(),
        resp_status: String::new(),
        resp_body: String::new(),
        history: Vec::new(),
        sending: false,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1040.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "API Client",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
