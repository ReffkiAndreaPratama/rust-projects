//! Resume Builder GUI — formulir CV dengan pratinjau langsung,
//! ekspor HTML yang rapi dan JSON. Contoh: resume-builder-gui [--smoke]

use tools_shared::{args, has_flag, json_escape};

#[derive(Clone)]
struct Resume {
    name: String,
    title: String,
    email: String,
    phone: String,
    location: String,
    summary: String,
    skills: String,      // pisah baris atau koma
    experience: String,  // teks bebas multi-baris
    education: String,   // teks bebas multi-baris
}

fn sample() -> Resume {
    Resume {
        name: "Nama Kamu".into(),
        title: "Rust Developer".into(),
        email: "kamu@email.com".into(),
        phone: "+62 812-0000-0000".into(),
        location: "Jakarta, Indonesia".into(),
        summary: "Developer dengan fokus pada tooling dan aplikasi desktop yang cepat.".into(),
        skills: "Rust, egui, SQLite, Git, CLI tools".into(),
        experience: "2023—sekarang: Senior Developer di ContohTech\n2021—2023: Junior Developer di MajuBersama".into(),
        education: "S1 Teknik Informatika — Universitas Contoh (2017—2021)".into(),
    }
}

fn html_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

fn paras(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| format!("<p>{}</p>", html_escape(l.trim())))
        .collect::<Vec<_>>()
        .join("\n")
}

fn build_html(r: &Resume) -> String {
    let skills: Vec<String> = r
        .skills
        .split(|c: char| c == ',' || c == '\n' || c == ';')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(|s| format!("<li>{}</li>", html_escape(&s)))
        .collect();
    format!(
        "<!DOCTYPE html>\n<html lang=\"id\">\n<head><meta charset=\"utf-8\">\n<title>CV — {}</title>\n\
<style>body{{font-family:system-ui,sans-serif;max-width:760px;margin:40px auto;color:#222;line-height:1.5;padding:0 20px}}\
h1{{margin-bottom:2px}}h2{{border-bottom:2px solid #333;padding-bottom:4px;margin-top:28px}}\
.meta{{color:#555}}ul{{columns:2}}</style></head>\n<body>\n\
<h1>{}</h1>\n<div class=\"meta\">{}</div>\n\
<div class=\"meta\">{}</div>\n\
<h2>Ringkasan</h2>\n{}\n\
<h2>Keahlian</h2>\n<ul>\n{}\n</ul>\n\
<h2>Pengalaman</h2>\n{}\n\
<h2>Pendidikan</h2>\n{}\n\
</body>\n</html>\n",
        html_escape(&r.name),
        html_escape(&r.name),
        html_escape(&r.title),
        html_escape(&format!(
            "{} · {} · {} · {}",
            r.email, r.phone, r.location, r.title
        )),
        paras(&r.summary),
        skills.join("\n"),
        paras(&r.experience),
        paras(&r.education),
    )
}

fn build_json(r: &Resume) -> String {
    let skills: Vec<String> = r
        .skills
        .split(|c: char| c == ',' || c == '\n' || c == ';')
        .map(|s| format!("\"{}\"", json_escape(s.trim())))
        .filter(|s| s.len() > 2)
        .collect();
    format!(
        "{{\n  \"name\": \"{}\",\n  \"title\": \"{}\",\n  \"email\": \"{}\",\n  \"phone\": \"{}\",\n  \"location\": \"{}\",\n  \"summary\": \"{}\",\n  \"skills\": [{}],\n  \"experience\": \"{}\",\n  \"education\": \"{}\"\n}}\n",
        json_escape(&r.name),
        json_escape(&r.title),
        json_escape(&r.email),
        json_escape(&r.phone),
        json_escape(&r.location),
        json_escape(&r.summary),
        skills.join(", "),
        json_escape(&r.experience),
        json_escape(&r.education),
    )
}

struct ResumeApp {
    data: Resume,
    output: String,
    status: String,
}

impl ResumeApp {
    fn export_html(&mut self) {
        let out = if self.output.trim().is_empty() {
            "resume.html".to_string()
        } else {
            self.output.trim().to_string()
        };
        match std::fs::write(&out, build_html(&self.data)) {
            Ok(()) => self.status = format!("HTML tersimpan ke {out}"),
            Err(e) => self.status = format!("Gagal menyimpan HTML: {e}"),
        }
    }
    fn export_json(&mut self) {
        let out = if self.output.trim().is_empty() {
            "resume.json".to_string()
        } else {
            let base = self.output.trim().trim_end_matches(".html");
            format!("{base}.json")
        };
        match std::fs::write(&out, build_json(&self.data)) {
            Ok(()) => self.status = format!("JSON tersimpan ke {out}"),
            Err(e) => self.status = format!("Gagal menyimpan JSON: {e}"),
        }
    }
}

impl eframe::App for ResumeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Resume Builder");
                if ui.button("Contoh").clicked() {
                    self.data = sample();
                }
                ui.add(egui::TextEdit::singleline(&mut self.output).desired_width(200.0).hint_text("resume.html"));
                if ui.button("💾 Ekspor HTML").clicked() {
                    self.export_html();
                }
                if ui.button("💾 Ekspor JSON").clicked() {
                    self.export_json();
                }
            });
            ui.label(&self.status);
        });
        egui::SidePanel::left("form").default_width(430.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let field = |ui: &mut egui::Ui, label: &str, value: &mut String| {
                    ui.label(egui::RichText::new(label).strong());
                    ui.add(egui::TextEdit::singleline(value).desired_width(ui.available_width()));
                };
                field(ui, "Nama", &mut self.data.name);
                field(ui, "Jabatan / judul", &mut self.data.title);
                field(ui, "Email", &mut self.data.email);
                field(ui, "Telepon", &mut self.data.phone);
                field(ui, "Lokasi", &mut self.data.location);
                ui.label(egui::RichText::new("Ringkasan").strong());
                ui.add(egui::TextEdit::multiline(&mut self.data.summary).desired_width(ui.available_width()).desired_rows(3));
                ui.label(egui::RichText::new("Keahlian (pisah koma)").strong());
                ui.add(egui::TextEdit::multiline(&mut self.data.skills).desired_width(ui.available_width()).desired_rows(2));
                ui.label(egui::RichText::new("Pengalaman (satu baris per posisi)").strong());
                ui.add(egui::TextEdit::multiline(&mut self.data.experience).desired_width(ui.available_width()).desired_rows(5));
                ui.label(egui::RichText::new("Pendidikan").strong());
                ui.add(egui::TextEdit::multiline(&mut self.data.education).desired_width(ui.available_width()).desired_rows(3));
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(egui::RichText::new(&self.data.name).size(26.0).strong());
                ui.label(egui::RichText::new(&self.data.title).size(16.0).color(egui::Color32::LIGHT_BLUE));
                ui.label(format!(
                    "{} · {} · {}",
                    self.data.email, self.data.phone, self.data.location
                ));
                ui.separator();
                ui.heading("Ringkasan");
                ui.label(&self.data.summary);
                ui.heading("Keahlian");
                ui.horizontal_wrapped(|ui| {
                    for skill in self.data.skills.split(|c: char| c == ',' || c == '\n' || c == ';') {
                        let s = skill.trim();
                        if !s.is_empty() {
                            ui.label(egui::RichText::new(format!("• {s}")).strong());
                        }
                    }
                });
                ui.heading("Pengalaman");
                ui.label(&self.data.experience);
                ui.heading("Pendidikan");
                ui.label(&self.data.education);
            });
        });
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("resume-builder-gui — buat CV dari formulir, pratinjau langsung, ekspor HTML/JSON. --smoke untuk tes ekspor.");
        return;
    }
    if has_flag(&a, "--smoke") {
        let r = sample();
        let html = build_html(&r);
        let json = build_json(&r);
        let tmp = std::env::temp_dir().join("batch8-resume-smoke.html");
        match std::fs::write(&tmp, &html) {
            Ok(()) => {
                println!(
                    "smoke: HTML {} byte + JSON {} byte untuk '{}'",
                    html.len(),
                    json.len(),
                    r.name
                );
                println!("  html memuat nama: {}, json memuat judul: {}", html.contains("Nama Kamu"), json.contains("Rust Developer"));
                let _ = std::fs::remove_file(&tmp);
            }
            Err(e) => println!("smoke: gagal tulis HTML uji: {e}"),
        }
        return;
    }
    let app = ResumeApp {
        data: sample(),
        output: "resume.html".into(),
        status: "Isi formulir di kiri; pratinjau mengikuti ketikanmu.".into(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1140.0, 740.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("Resume Builder", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_contain_fields() {
        let r = sample();
        assert!(build_html(&r).contains("Nama Kamu"));
        assert!(build_json(&r).contains("\"Rust Developer\""));
        assert_eq!(html_escape("<a&b>"), "&lt;a&amp;b&gt;");
    }
}
