//! Password Vault — brankas multi-entri terenkripsi (Argon2id + ChaCha20-Poly1305).
//! Seluruh isi vault (JSON: service/username/password/notes) dienkripsi
//! sebagai satu blob AEAD: MAGIC | SALT(16) | NONCE(12) | ciphertext.
//! Contoh: password-vault init --pass "master123" --file vault.dat
//!         password-vault add github --username tama --password rahasia123 --pass "master123"
//!         password-vault list --pass "master123"
//!         password-vault get github --pass "master123"
//!         password-vault remove github --pass "master123"

use argon2::Argon2;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use std::fs;
use std::io;
use std::path::Path;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value, has_flag};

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
            let get = |k: &str| {
                item.get(k)
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string()
            };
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
        .decrypt(
            Nonce::from_slice(&data[24..36]),
            Payload { msg: &data[36..], aad: MAGIC },
        )
        .map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "dekripsi gagal (password master salah / file rusak)")
        })?;
    let text = String::from_utf8_lossy(&pt).into_owned();
    let v = parse(&text)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("isi vault tidak valid: {e}")))?;
    Ok(json_to_entries(&v))
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("password-vault — brankas password terenkripsi (Argon2id + ChaCha20-Poly1305)");
        println!("  password-vault init [--file vault.dat] --pass <master>");
        println!("  password-vault add <service> --username U --password P [--notes T] --pass <master> [--file F]");
        println!("  password-vault list --pass <master> [--file F]");
        println!("  password-vault get <service> --pass <master> [--file F]");
        println!("  password-vault remove <service> --pass <master> [--file F]");
        return;
    }
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("");
    let Some(password) = flag_value(&a, "--pass") else {
        println!("Sebutkan password master: --pass <kata>. Lihat --help.");
        return;
    };
    if password.len() < 8 {
        eprintln!("peringatan: password master < 8 karakter itu lemah.");
    }
    let file = flag_value(&a, "--file").unwrap_or_else(|| "vault.dat".into());

    if cmd == "init" {
        if Path::new(&file).exists() {
            println!("File {file} sudah ada — pakai perintah lain, atau hapus dulu untuk ulang.");
            return;
        }
        match save_vault(&file, &password, &[]) {
            Ok(()) => println!("Vault kosong dibuat di {file}."),
            Err(e) => println!("Gagal membuat vault: {e}"),
        }
        return;
    }

    let mut entries = match load_vault(&file, &password) {
        Ok(e) => e,
        Err(err) => {
            println!("Gagal membuka vault: {err}");
            std::process::exit(1);
        }
    };

    match cmd {
        "list" => {
            if entries.is_empty() {
                println!("Vault kosong.");
                return;
            }
            for e in &entries {
                println!("  {:<20} {}", e.service, e.username);
            }
        }
        "add" => {
            let Some(service) = a.get(1).filter(|w| !w.starts_with('-')).cloned() else {
                println!("Contoh: password-vault add github --username tama --password rahasia123 --pass <master>");
                return;
            };
            let username = flag_value(&a, "--username").unwrap_or_default();
            let Some(pw) = flag_value(&a, "--password") else {
                println!("Sebutkan --password <kata sandi layanan>.");
                return;
            };
            let notes = flag_value(&a, "--notes").unwrap_or_default();
            if let Some(existing) = entries.iter_mut().find(|e| e.service == service) {
                existing.username = username;
                existing.password = pw;
                existing.notes = notes;
                println!("Entri {service} diperbarui.");
            } else {
                entries.push(Entry {
                    service: service.clone(),
                    username,
                    password: pw,
                    notes,
                });
                println!("Entri {service} ditambahkan.");
            }
            if let Err(e) = save_vault(&file, &password, &entries) {
                println!("Gagal menyimpan vault: {e}");
            }
        }
        "get" => {
            let Some(service) = a.get(1).filter(|w| !w.starts_with('-')) else {
                println!("Contoh: password-vault get github --pass <master>");
                return;
            };
            match entries.iter().find(|e| &e.service == service) {
                Some(e) => {
                    println!("service : {}", e.service);
                    println!("username: {}", e.username);
                    println!("password: {}", e.password);
                    if !e.notes.is_empty() {
                        println!("notes   : {}", e.notes);
                    }
                }
                None => println!("Entri '{service}' tidak ditemukan."),
            }
        }
        "remove" => {
            let Some(service) = a.get(1).filter(|w| !w.starts_with('-')).cloned() else {
                println!("Contoh: password-vault remove github --pass <master>");
                return;
            };
            let before = entries.len();
            entries.retain(|e| e.service != service);
            if entries.len() == before {
                println!("Entri '{service}' tidak ditemukan.");
                return;
            }
            match save_vault(&file, &password, &entries) {
                Ok(()) => println!("Entri {service} dihapus."),
                Err(e) => println!("Gagal menyimpan vault: {e}"),
            }
        }
        _ => println!("Perintah tak dikenal: '{cmd}' (pakai init/add/list/get/remove)"),
    }
}
