//! TCP Chat — server & client chat ruang lokal sederhana (multi-client).
//! Contoh: tcp-chat server --port 7777
//!         tcp-chat client 127.0.0.1:7777       (ketik pesan + Enter, /quit keluar)
//!
//! Tanpa enkripsi — hanya untuk jaringan lokal yang kamu percaya.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use tools_shared::{args, flag_value, has_flag};

type Clients = Arc<Mutex<Vec<(String, TcpStream)>>>;

fn broadcast(clients: &Clients, sender: &str, msg: &str) {
    let mut dead: Vec<String> = Vec::new();
    {
        let mut list = clients.lock().unwrap();
        for (addr, writer) in list.iter_mut() {
            if addr != sender {
                if writeln!(writer, "{msg}").is_err() {
                    dead.push(addr.clone());
                }
            }
        }
    }
    if !dead.is_empty() {
        clients.lock().unwrap().retain(|(a, _)| !dead.contains(a));
    }
}

fn run_server(port: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    println!("Server chat dengar di 127.0.0.1:{port} (Ctrl+C berhenti)");
    let clients: Clients = Arc::new(Mutex::new(Vec::new()));
    let counter = Arc::new(AtomicU32::new(0));
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let addr = stream
            .peer_addr()
            .map(|a| a.to_string())
            .unwrap_or_else(|_| "?".into());
        let id = counter.fetch_add(1, Ordering::Relaxed) + 1;
        let name = format!("client{id}");
        let Ok(writer) = stream.try_clone() else { continue };
        clients.lock().unwrap().push((addr.clone(), writer));
        let clients2 = Arc::clone(&clients);
        let addr2 = addr.clone();
        let name2 = name.clone();
        std::thread::spawn(move || {
            broadcast(&clients2, &addr2, &format!("[server] {name2} bergabung"));
            let reader = BufReader::new(stream);
            for line in reader.lines() {
                let Ok(line) = line else { break };
                let line = line.trim_end().to_string();
                if line.is_empty() {
                    continue;
                }
                broadcast(&clients2, &addr2, &format!("{name2}: {line}"));
            }
            clients2.lock().unwrap().retain(|(a, _)| a != &addr2);
            broadcast(&clients2, &addr2, &format!("[server] {name2} keluar"));
        });
    }
    Ok(())
}

fn run_client(target: &str) -> std::io::Result<()> {
    let stream = TcpStream::connect(target)?;
    let mut writer = stream.try_clone()?;
    let read_stream = stream.try_clone()?;
    std::thread::spawn(move || {
        let reader = BufReader::new(read_stream);
        for line in reader.lines() {
            match line {
                Ok(l) => println!("{l}"),
                Err(_) => break,
            }
        }
    });
    println!("Terhubung ke {target}. Ketik pesan + Enter (/quit keluar).");
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim() == "/quit" {
            break;
        }
        if writeln!(writer, "{line}").is_err() {
            break;
        }
        let _ = writer.flush();
    }
    let _ = stream.shutdown(std::net::Shutdown::Both);
    Ok(())
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("tcp-chat — chat TCP multi-client untuk LAN lokal");
        println!("  tcp-chat server [--port 7777]");
        println!("  tcp-chat client <host:port>   contoh: tcp-chat client 127.0.0.1:7777");
        return;
    }
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "server" => {
            let port: u16 = flag_value(&a, "--port")
                .and_then(|v| v.parse().ok())
                .unwrap_or(7777);
            if let Err(e) = run_server(port) {
                eprintln!("server gagal: {e}");
            }
        }
        "client" => {
            let target = a
                .get(1)
                .filter(|w| !w.starts_with('-'))
                .cloned()
                .unwrap_or_else(|| "127.0.0.1:7777".into());
            if let Err(e) = run_client(&target) {
                eprintln!("client gagal: {e}");
            }
        }
        _ => println!("Perintah tak dikenal: '{cmd}' (pakai server/client, lihat --help)"),
    }
}
