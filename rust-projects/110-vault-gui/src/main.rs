//! Password Vault GUI — brankas password dengan layar kunci, kompatibel
//! format file dengan project 71-password-vault (VAULTEN1).
//! Contoh: vault-gui [--file vault.dat] [--smoke]

use argon2::Argon2;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use std::fs;
use std::io;
use std::path::Path;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value};

const MAGIC: &[u8; 8] = b"VAULTEN1";

#[derive(Clone)]
struct Entry {
    service: String,
    username: String,
    password: String,
    notes: String,
}

fn derive_key(password: &str, salt: &[u8]) -> io::Result<[u8; 32]> {
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e.to_string()))?;
    Ok(key)
}

fn entries_to_json(entries: &[Entry]) -> JsonValue {
    JsonValue::Arr(
        entries
            .iter()
            .map(|e| {
                JsonValue::Obj(vec![
                    ("service".into(), JsonValue::Str(e.service.clone())),
                    ("username".into(), JsonValue::Str(e.username.clone())),
                    ("password".into(), JsonValue::Str(e.password.clone())),
                    ("notes".into(), JsonValue::Str(e.notes.clone())),
                ])
            })
            .collect(),
    )
}

fn json_to_entries(v: &JsonValue) -> Vec<Entry> {
    let mut out = Vec::new();
    if let JsonValue::Arr(items) = v {
        for item in items {
            let get = |k: &str| item.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
            out.push(Entry {
                service: get("service"),
                username: get("username"),
                password: get("password"),
                notes: get("notes"),
            });
        }
    }
    out
}

fn save_vault(path: &str, password: &str, entries: &[Entry]) -> io::Result<()> {
    let mut salt = [0u8; 16];
    let mut nonce = [0u8; 12];
    getrandom::getrandom(&mut salt).map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
    getrandom::getrandom(&mut nonce).map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
    let key = derive_key(password, &salt)?;
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));
    let plaintext = entries_to_json(entries).to_compact();
    let ct = cipher
        .encrypt(Nonce::from_slice(&nonce), Payload { msg: plaintext.as_bytes(), aad: MAGIC })
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
    let mut blob: Vec<u8> = Vec::new();
    blob.extend_from_slice(MAGIC);
    blob.extend_from_slice(&salt);
    blob.extend_from_slice(&nonce);
    blob.extend_from_slice(&ct);
    fs::write(path, blob)
}

fn load_vault(path: &str, password: &str) -> io::Result<Vec<Entry>> {
    let data = fs::read(path)?;
    if data.len() < 36 || &data[..8] != MAGIC {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "bukan file vault yang valid"));
    }
    let key = derive_key(password, &data[8..24])?;
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));
    let pt = cipher
        .decrypt(Nonce::from_slice(&data[24..36]), Payload { msg: &data[36..], aad: MAGIC })
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "dekripsi gagal (password master salah / file rusak)"))?;
    let text = String::from_utf8_lossy(&pt).into_owned();
    let v = parse(&text).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("isi vault tidak valid: {e}")))?;
    Ok(json_to_entries(&v))
}

struct VaultApp {
    file: String,
    master_input: String,
    unlocked: bool,
    entries: Vec<Entry>,
    search: String,
    show_passwords: bool,
    new_service: String,
    new_username: String,
    new_password: String,
    new_notes: String,
    status: String,
}

impl VaultApp {
    fn unlock(&mut self) {
        if !Path::new(&self.file).exists() {
            // vault baru: simpan kosong dengan password master ini
            match save_vault(&self.file, &self.master_input, &[]) {
                Ok(()) => {
                    self.entries.clear();
                    self.unlocked = true;
                    self.status = format!("Vault baru dibuat di {}", self.file);
                }
                Err(e) => self.status = format!("Gagal membuat vault: {e}"),
            }
            return;
        }
        match load_vault(&self.file, &self.master_input) {
            Ok(entries) => {
                self.entries = entries;
                self.unlocked = true;
                self.status = "Vault terbuka.".into();
            }
            Err(e) => self.status = format!("Gagal membuka: {e}"),
        }
    }
    fn persist(&mut self) {
        if let Err(e) = save_vault(&self.file, &self.master_input, &self.entries) {
            self.status = format!("Gagal menyimpan: {e}");
        }
    }
}

impl eframe::App for VaultApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🔐 Password Vault");
            if !self.unlocked {
                ui.label(format!("File: {}", self.file));
                ui.horizontal(|ui| {
                    ui.label("Password master:");
                    ui.add(egui::TextEdit::singleline(&mut self.master_input).password(true).desired_width(240.0));
                    if ui.button("Buka").clicked() {
                        self.unlock();
                    }
                });
                ui.label("File yang belum ada akan dibuat sebagai vault baru dengan password ini.");
                ui.label(&self.status);
                return;
            }

            ui.horizontal(|ui| {
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(180.0));
                ui.checkbox(&mut self.show_passwords, "Tampilkan sandi");
                if ui.button("🔒 Kunci").clicked() {
                    self.entries.clear();
                    self.master_input.clear();
                    self.unlocked = false;
                    self.status = "Vault terkunci.".into();
                }
            });
            ui.label(&self.status);
            ui.separator();

            let needle = self.search.to_ascii_lowercase();
            let mut delete_idx: Option<usize> = None;
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for (idx, e) in self.entries.iter().enumerate() {
                    if !needle.is_empty()
                        && !e.service.to_ascii_lowercase().contains(&needle)
                        && !e.username.to_ascii_lowercase().contains(&needle)
                    {
                        continue;
                    }
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&e.service).strong());
                            ui.label(&e.username);
                        });
                        ui.horizontal(|ui| {
                            if self.show_passwords {
                                ui.label(&e.password);
                            } else {
                                ui.label("•".repeat(e.password.chars().count().min(24)));
                            }
                            if ui.small_button("Salin sandi").clicked() {
                                ctx.copy_text(e.password.clone());
                                self.status = format!("Sandi {} disalin.", e.service);
                            }
                            if ui.small_button("🗑").clicked() {
                                delete_idx = Some(idx);
                            }
                        });
                        if !e.notes.is_empty() {
                            ui.label(egui::RichText::new(&e.notes).color(egui::Color32::GRAY));
                        }
                    });
                }
                if self.entries.is_empty() {
                    ui.label("Vault kosong — tambah entri di bawah ini.");
                }
            });
            if let Some(idx) = delete_idx {
                if idx < self.entries.len() {
                    let removed = self.entries.remove(idx);
                    self.status = format!("Entri {} dihapus.", removed.service);
                    self.persist();
                }
            }

            ui.separator();
            ui.heading("Tambah entri");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.new_service).desired_width(130.0).hint_text("layanan"));
                ui.add(egui::TextEdit::singleline(&mut self.new_username).desired_width(150.0).hint_text("username"));
                ui.add(egui::TextEdit::singleline(&mut self.new_password).password(true).desired_width(150.0).hint_text("sandi"));
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.new_notes).desired_width(320.0).hint_text("catatan (opsional)"));
                if ui.button("＋ Simpan entri").clicked() {
                    let service = self.new_service.trim().to_string();
                    if service.is_empty() {
                        self.status = "Nama layanan wajib diisi.".into();
                    } else {
                        let entry = Entry {
                            service,
                            username: self.new_username.trim().to_string(),
                            password: self.new_password.clone(),
                            notes: self.new_notes.trim().to_string(),
                        };
                        match self.entries.iter().position(|e| e.service == entry.service) {
                            Some(pos) => self.entries[pos] = entry,
                            None => self.entries.push(entry),
                        }
                        self.new_service.clear();
                        self.new_username.clear();
                        self.new_password.clear();
                        self.new_notes.clear();
                        self.persist();
                        self.status = "Entri disimpan (terenkripsi ulang).".into();
                    }
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "vault.dat".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("vault-gui — brankas password GUI (kompatibel format project 71). --file F, --pass P --smoke untuk tes dekripsi.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match flag_value(&a, "--pass") {
            Some(pw) => match load_vault(&file, &pw) {
                Ok(entries) => println!("smoke: {} entri terbaca dari {file}", entries.len()),
                Err(e) => println!("smoke: {e}"),
            },
            None => println!("smoke: vault terkunci (tidak ada --pass)"),
        }
        return;
    }
    let app = VaultApp {
        file,
        master_input: String::new(),
        unlocked: false,
        entries: Vec::new(),
        search: String::new(),
        show_passwords: false,
        new_service: String::new(),
        new_username: String::new(),
        new_password: String::new(),
        new_notes: String::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([860.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Password Vault",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
