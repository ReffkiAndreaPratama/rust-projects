//! Contact Manager GUI — buku kontak dengan pencarian & CRUD (JSON).
//! Contoh: contact-manager [--file contacts.json] [--smoke]

use std::fs;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value};

#[derive(Clone)]
struct Contact {
    name: String,
    email: String,
    phone: String,
    notes: String,
}

fn load_contacts(file: &str) -> Vec<Contact> {
    match fs::read_to_string(file) {
        Ok(text) => match parse(&text) {
            Ok(JsonValue::Arr(items)) => items
                .iter()
                .map(|it| Contact {
                    name: it.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    email: it.get("email").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    phone: it.get("phone").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    notes: it.get("notes").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                })
                .collect(),
            _ => Vec::new(),
        },
        Err(_) => Vec::new(),
    }
}

fn save_contacts(file: &str, contacts: &[Contact]) {
    let arr = JsonValue::Arr(
        contacts
            .iter()
            .map(|c| {
                JsonValue::Obj(vec![
                    ("name".into(), JsonValue::Str(c.name.clone())),
                    ("email".into(), JsonValue::Str(c.email.clone())),
                    ("phone".into(), JsonValue::Str(c.phone.clone())),
                    ("notes".into(), JsonValue::Str(c.notes.clone())),
                ])
            })
            .collect(),
    );
    let _ = fs::write(file, arr.to_pretty(0));
}

struct ContactsApp {
    file: String,
    contacts: Vec<Contact>,
    selected: Option<usize>,
    search: String,
    f_name: String,
    f_email: String,
    f_phone: String,
    f_notes: String,
    status: String,
}

impl ContactsApp {
    fn sync_fields(&mut self) {
        match self.selected.and_then(|i| self.contacts.get(i)) {
            Some(c) => {
                self.f_name = c.name.clone();
                self.f_email = c.email.clone();
                self.f_phone = c.phone.clone();
                self.f_notes = c.notes.clone();
            }
            None => {
                self.f_name.clear();
                self.f_email.clear();
                self.f_phone.clear();
                self.f_notes.clear();
            }
        }
    }
    fn save_current(&mut self) {
        if self.f_name.trim().is_empty() {
            self.status = "Nama wajib diisi.".into();
            return;
        }
        let contact = Contact {
            name: self.f_name.trim().to_string(),
            email: self.f_email.trim().to_string(),
            phone: self.f_phone.trim().to_string(),
            notes: self.f_notes.trim().to_string(),
        };
        match self.selected {
            Some(i) if i < self.contacts.len() => {
                self.contacts[i] = contact;
                self.status = "Kontak diperbarui.".into();
            }
            _ => {
                self.contacts.push(contact);
                self.selected = Some(self.contacts.len() - 1);
                self.status = "Kontak ditambahkan.".into();
            }
        }
        self.contacts.sort_by_key(|c| c.name.to_ascii_lowercase());
        // pilih ulang berdasarkan nama yang disimpan
        if let Some(pos) = self.contacts.iter().position(|c| c.name.eq_ignore_ascii_case(&self.f_name.trim())) {
            self.selected = Some(pos);
        }
        save_contacts(&self.file, &self.contacts);
    }
    fn delete_selected(&mut self) {
        if let Some(i) = self.selected {
            if i < self.contacts.len() {
                let removed = self.contacts.remove(i);
                self.status = format!("Dihapus: {}", removed.name);
                self.selected = if self.contacts.is_empty() { None } else { Some(i.min(self.contacts.len() - 1)) };
                self.sync_fields();
                save_contacts(&self.file, &self.contacts);
            }
        }
    }
}

impl eframe::App for ContactsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("list").default_width(300.0).show(ctx, |ui| {
            ui.heading("Kontak");
            ui.horizontal(|ui| {
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(150.0));
            });
            let needle = self.search.to_ascii_lowercase();
            let mut clicked: Option<usize> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, c) in self.contacts.iter().enumerate() {
                    if !needle.is_empty()
                        && !c.name.to_ascii_lowercase().contains(&needle)
                        && !c.email.to_ascii_lowercase().contains(&needle)
                        && !c.phone.contains(&needle)
                    {
                        continue;
                    }
                    if ui.selectable_label(self.selected == Some(i), &c.name).clicked() {
                        clicked = Some(i);
                    }
                }
                if self.contacts.is_empty() {
                    ui.label("Belum ada kontak.");
                }
            });
            if let Some(i) = clicked {
                self.selected = Some(i);
                self.sync_fields();
            }
            if ui.button("＋ Kontak baru").clicked() {
                self.selected = None;
                self.sync_fields();
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Detail");
            ui.label("Nama:");
            ui.add(egui::TextEdit::singleline(&mut self.f_name).desired_width(340.0));
            ui.label("Email:");
            ui.add(egui::TextEdit::singleline(&mut self.f_email).desired_width(340.0));
            ui.label("Telepon:");
            ui.add(egui::TextEdit::singleline(&mut self.f_phone).desired_width(340.0));
            ui.label("Catatan:");
            ui.add(egui::TextEdit::multiline(&mut self.f_notes).desired_width(340.0).desired_rows(4));
            ui.horizontal(|ui| {
                if ui.button("💾 Simpan").clicked() {
                    self.save_current();
                }
                if ui.button("🗑 Hapus").clicked() {
                    self.delete_selected();
                }
            });
            ui.label(&self.status);
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "contacts.json".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("contact-manager — buku kontak GUI (JSON). --smoke untuk tes.");
        return;
    }
    let contacts = load_contacts(&file);
    if a.iter().any(|x| x == "--smoke") {
        println!("smoke: {} kontak di {file}", contacts.len());
        return;
    }
    let mut app = ContactsApp {
        file,
        contacts,
        selected: None,
        search: String::new(),
        f_name: String::new(),
        f_email: String::new(),
        f_phone: String::new(),
        f_notes: String::new(),
        status: String::new(),
    };
    if !app.contacts.is_empty() {
        app.selected = Some(0);
        app.sync_fields();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([900.0, 600.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Contact Manager",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
