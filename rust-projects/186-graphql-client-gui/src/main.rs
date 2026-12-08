//! GraphQL Client GUI — kirim query GraphQL (POST JSON via ureq),
//! dengan variabel JSON opsional dan header Authorization Bearer opsional.
//! Contoh: graphql-client-gui [--smoke]
//! Smoke memakai endpoint contoh publik rickandmortyapi.com/graphql bila terjangkau.

use std::time::Duration;
use tools_shared::json::parse;
use tools_shared::{args, flag_value, has_flag, json_escape};

const DEFAULT_ENDPOINT: &str = "https://rickandmortyapi.com/graphql";
const DEFAULT_QUERY: &str = "query ($id: ID!) {\n  character(id: $id) {\n    name\n    status\n    species\n  }\n}";
const DEFAULT_VARS: &str = "{\"id\": \"1\"}";

fn build_body(query: &str, variables: &str) -> Result<String, String> {
    let vars_text = variables.trim();
    let mut body = format!("{{\"query\": \"{}\", \"variables\": ", json_escape(query));
    if vars_text.is_empty() || vars_text == "{}" {
        body.push_str("{}");
    } else {
        // validasi JSON variabel lebih dulu
        parse(vars_text).map_err(|e| format!("variabel bukan JSON valid: {e}"))?;
        body.push_str(vars_text);
    }
    body.push('}');
    Ok(body)
}

fn pretty_json_or_raw(text: &str) -> String {
    match parse(text) {
        Ok(v) => v.to_pretty(0),
        Err(_) => text.to_string(),
    }
}

fn post_graphql(endpoint: &str, query: &str, variables: &str, token: &str) -> Result<String, String> {
    let body = build_body(query, variables)?;
    let mut req = ureq::post(endpoint.trim())
        .set("Content-Type", "application/json")
        .set("Accept", "application/json")
        .timeout(Duration::from_secs(20));
    let token = token.trim();
    if !token.is_empty() {
        req = req.set("Authorization", &format!("Bearer {token}"));
    }
    let resp = req
        .send_string(&body)
        .map_err(|e| match e {
            ureq::Error::Status(code, r) => {
                let txt = r.into_string().unwrap_or_default();
                format!("HTTP {code}: {}", txt.chars().take(600).collect::<String>())
            }
            other => format!("request gagal: {other}"),
        })?;
    let status = resp.status();
    let text = resp
        .into_string()
        .map_err(|e| format!("baca respons gagal: {e}"))?;
    if status >= 400 {
        return Err(format!("HTTP {status}: {}", text.chars().take(600).collect::<String>()));
    }
    Ok(text)
}

struct GraphqlApp {
    endpoint: String,
    query: String,
    variables: String,
    token: String,
    response: String,
    status: String,
}

impl GraphqlApp {
    fn send(&mut self) {
        match post_graphql(&self.endpoint, &self.query, &self.variables, &self.token) {
            Ok(text) => {
                self.response = pretty_json_or_raw(&text);
                self.status = "Respons diterima (difformat bila JSON valid).".into();
            }
            Err(e) => {
                self.response = String::new();
                self.status = format!("Gagal: {e}");
            }
        }
    }
}

impl eframe::App for GraphqlApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("form").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("GraphQL Client");
                ui.label("Endpoint:");
                ui.add(egui::TextEdit::singleline(&mut self.endpoint).desired_width(430.0));
                if ui.button("🚀 Kirim query").clicked() {
                    self.send();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Token (opsional):");
                ui.add(egui::TextEdit::singleline(&mut self.token).desired_width(360.0).password(true).hint_text("Bearer token"));
            });
            ui.label(&self.status);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Query").strong());
                    ui.add(egui::TextEdit::multiline(&mut self.query).desired_width(ui.available_width() * 0.62).desired_rows(7).font(egui::FontId::monospace(13.0)));
                });
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Variabel (JSON)").strong());
                    ui.add(egui::TextEdit::multiline(&mut self.variables).desired_width(ui.available_width() * 0.30).desired_rows(7).font(egui::FontId::monospace(13.0)));
                });
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Respons");
                if self.response.is_empty() {
                    ui.label("Klik Kirim query untuk melihat respons JSON di sini.");
                } else {
                    ui.label(egui::RichText::new(&self.response).monospace());
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let endpoint = flag_value(&a, "--endpoint").unwrap_or_else(|| DEFAULT_ENDPOINT.into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("graphql-client-gui [--endpoint URL] — kirim query GraphQL via POST JSON. --smoke tes ke endpoint contoh.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match post_graphql(&endpoint, DEFAULT_QUERY, DEFAULT_VARS, "") {
            Ok(text) => {
                println!("smoke: respons {} byte dari {endpoint}", text.len());
                match parse(&text) {
                    Ok(v) => {
                        if let Some(c) = v.get("data").and_then(|d| d.get("character")) {
                            let name = c.get("name").and_then(|x| x.as_str()).unwrap_or("?");
                            let status = c.get("status").and_then(|x| x.as_str()).unwrap_or("?");
                            println!("  character.name={name} status={status}");
                        } else {
                            println!("  respons (awal): {}", text.chars().take(200).collect::<String>());
                        }
                    }
                    Err(e) => println!("  respons bukan JSON: {e}"),
                }
            }
            Err(e) => println!("smoke: gagal request: {e}"),
        }
        return;
    }
    let app = GraphqlApp {
        endpoint,
        query: DEFAULT_QUERY.into(),
        variables: DEFAULT_VARS.into(),
        token: String::new(),
        response: String::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1140.0, 760.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("GraphQL Client", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_builds_valid_json() {
        let body = build_body("query { x }", "{\"a\": 1}").unwrap();
        let v = parse(&body).unwrap();
        assert!(v.get("query").and_then(|x| x.as_str()).unwrap().contains("query"));
        assert!(build_body("query { x }", "bukan-json").is_err());
    }
}
