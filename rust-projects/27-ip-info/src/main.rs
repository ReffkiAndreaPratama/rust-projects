//! IP Info — resolve hostname, alamat IP lokal, dan ukur latency TCP.
//! Contoh: ip-info localhost
//!         ip-info example.com --public   (juga tanya IP publik ke layanan eksternal)

use std::net::{IpAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};
use tools_shared::{args, has_flag, http_get};

fn local_ip() -> String {
    match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => {
            if s.connect("8.8.8.8:80").is_ok() {
                s.local_addr().map(|a| a.ip().to_string()).unwrap_or_else(|_| "-".into())
            } else {
                "127.0.0.1".into()
            }
        }
        Err(_) => "127.0.0.1".into(),
    }
}

fn measure(addr: &std::net::SocketAddr) -> Option<u128> {
    let t = Instant::now();
    TcpStream::connect_timeout(addr, Duration::from_secs(5))
        .ok()
        .map(|_| t.elapsed().as_millis())
}

fn classify(ip: IpAddr) -> &'static str {
    match ip {
        IpAddr::V4(v4) => {
            if v4.is_loopback() {
                "loopback"
            } else if v4.is_private() {
                "private (LAN)"
            } else if v4.is_link_local() {
                "link-local"
            } else {
                "public"
            }
        }
        IpAddr::V6(v6) => {
            if v6.is_loopback() {
                "loopback"
            } else if (v6.segments()[0] & 0xfe00) == 0xfc00 {
                "private (ULA)"
            } else if v6.is_unicast_link_local() {
                "link-local"
            } else {
                "public"
            }
        }
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("ip-info [hostname] [--public]");
        println!("Tanpa argumen: periksa localhost. --public juga mengambil IP publikmu.");
        return;
    }
    let host = a
        .iter()
        .find(|w| !w.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| "localhost".into());

    let hostname = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "-".into());
    println!("Hostname komputer ini : {hostname}");
    println!("IP lokal (LAN)       : {}", local_ip());
    println!("\nTarget: {host}");

    match (host.as_str(), 80).to_socket_addrs() {
        Ok(addrs) => {
            let addrs: Vec<_> = addrs.collect();
            if addrs.is_empty() {
                println!("  Tidak ada alamat.");
                return;
            }
            for addr in &addrs {
                match measure(addr) {
                    Some(ms) => println!("  {:<40} [{:<14}] latency TCP port 80: {ms} ms", addr.ip().to_string(), classify(addr.ip())),
                    None => {
                        // coba port 443 untuk host https-only
                        let alt = std::net::SocketAddr::new(addr.ip(), 443);
                        match measure(&alt) {
                            Some(ms) => println!("  {:<40} [{:<14}] latency TCP port 443: {ms} ms", addr.ip().to_string(), classify(addr.ip())),
                            None => println!("  {:<40} [{:<14}] tidak terjangkau (port 80/443 tertutup/timeout)", addr.ip().to_string(), classify(addr.ip())),
                        }
                    }
                }
            }
        }
        Err(e) => println!("  Gagal resolve: {e}"),
    }

    if has_flag(&a, "--public") {
        println!("\nIP publik (via layanan eksternal HTTP):");
        match http_get("https://checkip.amazonaws.com/") {
            Ok(body) => println!("  {}", body.trim()),
            Err(e) => println!("  gagal: {e}"),
        }
    }
}
