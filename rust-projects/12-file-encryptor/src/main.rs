//! File Encryptor v2 — enkripsi AEAD sungguhan:
//! Argon2id (KDF password + salt acak 16 byte) dan ChaCha20-Poly1305
//! per chunk 64 KiB dengan nonce unik + tag autentikasi. File yang
//! diubah sebyte pun (atau password salah) akan gagal didekripsi.
//!
//! Format file: MAGIC(8) | SALT(16) | NONCE(12) | records...
//! Record: TIPE(1: 0=data,1=final) | LEN u32 LE | ciphertext+tag16
//!
//! Contoh: file-encryptor encrypt rahasia.txt --pass katasandi
//!         file-encryptor decrypt rahasia.txt.locked --pass katasandi

use argon2::Argon2;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use tools_shared::{args, flag_value, has_flag};

const MAGIC: &[u8; 8] = b"BERESEN1";
const CHUNK: usize = 64 * 1024;

fn derive_key(password: &str, salt: &[u8]) -> io::Result<[u8; 32]> {
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e.to_string()))?;
    Ok(key)
}

fn chunk_nonce(base: &[u8; 12], index: u64) -> [u8; 12] {
    let mut n = *base;
    let idx = (index as u32).to_le_bytes();
    for i in 0..4 {
        n[8 + i] ^= idx[i];
    }
    n
}

fn aad(is_final: bool, index: u64) -> Vec<u8> {
    let mut v = vec![if is_final { b'F' } else { b'D' }];
    v.extend_from_slice(&index.to_le_bytes());
    v
}

fn read_chunk(reader: &mut fs::File) -> io::Result<Vec<u8>> {
    let mut buf = vec![0u8; CHUNK];
    let mut filled = 0usize;
    while filled < CHUNK {
        let n = reader.read(&mut buf[filled..])?;
        if n == 0 {
            break;
        }
        filled += n;
    }
    buf.truncate(filled);
    Ok(buf)
}

fn encrypt_file(input: &Path, output: &Path, password: &str) -> io::Result<u64> {
    let mut salt = [0u8; 16];
    let mut nonce_base = [0u8; 12];
    getrandom::getrandom(&mut salt)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
    getrandom::getrandom(&mut nonce_base)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
    let key = derive_key(password, &salt)?;
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));

    let mut src = fs::File::open(input)?;
    let mut dst = fs::File::create(output)?;
    dst.write_all(MAGIC)?;
    dst.write_all(&salt)?;
    dst.write_all(&nonce_base)?;

    let mut total: u64 = 0;
    let mut index: u64 = 0;
    loop {
        let chunk = read_chunk(&mut src)?;
        let is_final = chunk.len() < CHUNK;
        let nonce = chunk_nonce(&nonce_base, index);
        let ct = cipher
            .encrypt(
                Nonce::from_slice(&nonce),
                Payload { msg: &chunk, aad: &aad(is_final, index) },
            )
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
        dst.write_all(&[if is_final { 1u8 } else { 0u8 }])?;
        dst.write_all(&(ct.len() as u32).to_le_bytes())?;
        dst.write_all(&ct)?;
        total += chunk.len() as u64;
        index += 1;
        if is_final {
            break;
        }
    }
    Ok(total)
}

fn decrypt_file(input: &Path, output: &Path, password: &str) -> io::Result<u64> {
    let mut src = fs::File::open(input)?;
    let mut header = [0u8; 36]; // MAGIC(8) + SALT(16) + NONCE(12)
    src.read_exact(&mut header)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "file terlalu pendek / bukan format BERESEN1"))?;
    if &header[..8] != MAGIC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "bukan file terenkripsi format ini (magic tidak cocok)",
        ));
    }
    let key = derive_key(password, &header[8..24])?;
    let mut nonce_base = [0u8; 12];
    nonce_base.copy_from_slice(&header[24..36]);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));

    // tulis ke file temp dulu: dekripsi gagal tidak boleh merusak file lama
    let tmp_output: PathBuf = {
        let mut s = output.as_os_str().to_os_string();
        s.push(".tmp-dec");
        PathBuf::from(s)
    };
    let result = (|| -> io::Result<u64> {
        let mut dst = fs::File::create(&tmp_output)?;
        let mut total: u64 = 0;
        let mut index: u64 = 0;
        loop {
            let mut type_byte = [0u8; 1];
            match src.read_exact(&mut type_byte) {
                Ok(()) => {}
                Err(_) => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "file terpotong sebelum chunk final (truncated)",
                    ))
                }
            }
            let is_final = type_byte[0] == 1;
            if type_byte[0] > 1 {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "tipe record tidak valid"));
            }
            let mut len_bytes = [0u8; 4];
            src.read_exact(&mut len_bytes)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "file terpotong pada header chunk"))?;
            let len = u32::from_le_bytes(len_bytes) as usize;
            if len > CHUNK + 16 {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "ukuran chunk tidak masuk akal"));
            }
            let mut ct = vec![0u8; len];
            src.read_exact(&mut ct)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "file terpotong pada isi chunk"))?;
            let nonce = chunk_nonce(&nonce_base, index);
            let pt = cipher
                .decrypt(
                    Nonce::from_slice(&nonce),
                    Payload { msg: &ct, aad: &aad(is_final, index) },
                )
                .map_err(|_| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        "dekripsi gagal (password salah atau file rusak/tampered)",
                    )
                })?;
            dst.write_all(&pt)?;
            total += pt.len() as u64;
            index += 1;
            if is_final {
                break;
            }
        }
        // tidak boleh ada sisa byte setelah chunk final
        let mut extra = [0u8; 1];
        if src.read(&mut extra)? > 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "ada data ekstra setelah chunk final"));
        }
        Ok(total)
    })();
    match result {
        Ok(n) => {
            fs::rename(&tmp_output, output)?;
            Ok(n)
        }
        Err(e) => {
            let _ = fs::remove_file(&tmp_output);
            Err(e)
        }
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("file-encryptor — enkripsi AEAD (Argon2id + ChaCha20-Poly1305)");
        println!("  file-encryptor encrypt <file> --pass <kata>   -> <file>.locked");
        println!("  file-encryptor decrypt <file> --pass <kata>   -> tanpa .locked / + .decrypted");
        return;
    }
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("");
    let Some(password) = flag_value(&a, "--pass") else {
        println!("Sebutkan password: --pass <kata>. Lihat --help.");
        return;
    };
    if password.len() < 8 {
        eprintln!("peringatan: password kurang dari 8 karakter itu lemah.");
    }
    let Some(file) = a.get(1).filter(|f| !f.starts_with('-')) else {
        println!("Sebutkan file-nya. Lihat --help.");
        return;
    };
    let input = PathBuf::from(file);
    if !input.is_file() {
        println!("File tidak ditemukan: {}", input.display());
        return;
    }
    if input == Path::new("") {
        return;
    }
    let output: PathBuf = match cmd {
        "encrypt" => {
            let mut s = input.as_os_str().to_os_string();
            s.push(".locked");
            PathBuf::from(s)
        }
        "decrypt" => {
            let name = input.file_name().unwrap_or_default().to_string_lossy();
            if let Some(stripped) = name.strip_suffix(".locked") {
                input.with_file_name(stripped)
            } else {
                let mut s = input.as_os_str().to_os_string();
                s.push(".decrypted");
                PathBuf::from(s)
            }
        }
        _ => {
            println!("Perintah tak dikenal: '{cmd}' — pakai encrypt/decrypt. Lihat --help.");
            return;
        }
    };
    let result = if cmd == "encrypt" {
        encrypt_file(&input, &output, &password)
    } else {
        decrypt_file(&input, &output, &password)
    };
    match result {
        Ok(n) => println!("{n} byte diproses -> {}", output.display()),
        Err(e) => println!("Gagal: {e}"),
    }
}
