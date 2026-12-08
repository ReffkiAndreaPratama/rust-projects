//! Port Scanner v2 — pindai port TCP terbuka pada semua alamat hasil
//! resolve host, tampilkan nama service umum dan banner server.
//! Contoh: port-scanner localhost --start 1 --end 1024
//!         port-scanner 192.168.1.1 --banner
//!
//! Pakai hanya pada sistem milikmu sendiri atau yang kamu punya izin
//! tertulis untuk diperiksa.

use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;
use tools_shared::{args, flag_value, has_flag};

fn resolved_ips(host: &str, port: u16) -> Vec<IpAddr> {
    let Ok(iter) = (host, port).to_socket_addrs() else {
        return vec![];
    };
    let mut v4: Vec<IpAddr> = Vec::new();
    let mut v6: Vec<IpAddr> = Vec::new();
    for addr in iter {
        let ip = addr.ip();
        let bucket = if ip.is_ipv4() { &mut v4 } else { &mut v6 };
        if !bucket.contains(&ip) {
            bucket.push(ip);
        }
    }
    v4.extend(v6);
    v4
}

fn service_name(port: u16) -> &'static str {
    match port {
        21 => "ftp",
        22 => "ssh",
        23 => "telnet",
        25 => "smtp",
        53 => "dns",
        80 => "http",
        110 => "pop3",
        143 => "imap",
        443 => "https",
        445 => "smb",
        993 => "imaps",
        995 => "pop3s",
        3306 => "mysql",
        3389 => "rdp",
        5432 => "postgresql",
        6379 => "redis",
        8000 => "http-alt",
        8080 => "http-proxy",
        8443 => "https-alt",
        27017 => "mongodb",
        _ => "?",
    }
}

fn grab_banner(ip: IpAddr, port: u16) -> Option<String> {
    let addr = SocketAddr::new(ip, port);
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(800)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(800)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(800)));
    if matches!(port, 80 | 8000 | 8080 | 8888 | 3000 | 5000) {
        let _ = stream.write_all(b"HEAD / HTTP/1.0\r\nHost: scanner\r\n\r\n");
    }
    let mut buf = [0u8; 256];
    let n = stream.read(&mut buf).ok()?;
    if n == 0 {
        return None;
    }
    let text: String = String::from_utf8_lossy(&buf[..n])
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let cleaned = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned.chars().take(90).collect())
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("port-scanner — pemindai port TCP (hanya untuk sistem milikmu/berizin)");
        println!("  port-scanner <host> [--start N] [--end N] [--threads N] [--timeout-ms N] [--banner]");
        println!("Contoh: port-scanner localhost --start 1 --end 1024 --banner");
        return;
    }
    let host = flag_value(&a, "--host")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "127.0.0.1".into());
    let start: u16 = flag_value(&a, "--start").and_then(|v| v.parse().ok()).unwrap_or(1);
    let end: u16 = flag_value(&a, "--end").and_then(|v| v.parse().ok()).unwrap_or(1024);
    let threads: usize = flag_value(&a, "--threads")
        .and_then(|v| v.parse().ok())
        .unwrap_or(100)
        .clamp(1, 500);
    let timeout_ms: u64 = flag_value(&a, "--timeout-ms")
        .and_then(|v| v.parse().ok())
        .unwrap_or(300);
    let banner = has_flag(&a, "--banner");
    let timeout = Duration::from_millis(timeout_ms);

    let ips = resolved_ips(&host, start);
    if ips.is_empty() {
        println!("Host tidak bisa di-resolve: {host}");
        return;
    }

    for ip in &ips {
        println!("\nMemindai {host} ({ip}) port {start}–{end} dengan {threads} thread...");
        let range: Vec<u16> = (start..=end).collect();
        let chunk_size = range.len().div_ceil(threads).max(1);
        let chunks: Vec<Vec<u16>> = range.chunks(chunk_size).map(|c| c.to_vec()).collect();
        let mut open: Vec<u16> = std::thread::scope(|scope| {
            let handles: Vec<_> = chunks
                .iter()
                .map(|chunk| {
                    scope.spawn(move || {
                        let mut found = Vec::new();
                        for port in chunk {
                            if TcpStream::connect_timeout(
                                &SocketAddr::new(*ip, *port),
                                timeout,
                            )
                            .is_ok()
                            {
                                found.push(*port);
                            }
                        }
                        found
                    })
                })
                .collect();
            let mut all = Vec::new();
            for h in handles {
                if let Ok(mut v) = h.join() {
                    all.append(&mut v);
                }
            }
            all
        });
        open.sort_unstable();
        if open.is_empty() {
            println!("  Tidak ada port terbuka pada rentang ini.");
        } else {
            println!("  Port terbuka:");
            for p in &open {
                println!("    {:<6} {}", p, service_name(*p));
                if banner {
                    if let Some(b) = grab_banner(*ip, *p) {
                        println!("           banner: {b}");
                    }
                }
            }
        }
    }
}
