//! Ping Tool — ukur latency TCP & loss ke host (port 80, fallback 443).
//! Contoh: ping-tool example.com --count 6
//!         ping-tool 8.8.8.8 --count 10 --timeout-ms 1500

use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::thread::sleep;
use std::time::{Duration, Instant};
use tools_shared::{args, flag_value, has_flag};

fn resolve(host: &str, port: u16) -> Option<IpAddr> {
    let addrs: Vec<IpAddr> = (host, port)
        .to_socket_addrs()
        .ok()?
        .map(|a| a.ip())
        .collect();
    addrs
        .iter()
        .find(|ip| ip.is_ipv4())
        .copied()
        .or_else(|| addrs.first().copied())
}

fn try_once(ip: IpAddr, timeout: Duration) -> Option<u128> {
    for port in [80u16, 443u16] {
        let t = Instant::now();
        if TcpStream::connect_timeout(&SocketAddr::new(ip, port), timeout).is_ok() {
            return Some(t.elapsed().as_millis());
        }
    }
    None
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("ping-tool [host] [--count N] [--timeout-ms N] [--interval-ms N]");
        println!("Mengukur latency koneksi TCP (port 80, fallback 443), loss, min/rata-rata/maks.");
        return;
    }
    let host = flag_value(&a, "--host")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "localhost".into());
    let count: usize = flag_value(&a, "--count")
        .and_then(|v| v.parse().ok())
        .unwrap_or(4)
        .clamp(1, 1000);
    let timeout_ms: u64 = flag_value(&a, "--timeout-ms")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1000);
    let interval_ms: u64 = flag_value(&a, "--interval-ms")
        .and_then(|v| v.parse().ok())
        .unwrap_or(200);

    let Some(ip) = resolve(&host, 80) else {
        println!("Host tidak bisa di-resolve: {host}");
        return;
    };
    println!("Ping {host} ({ip}) via TCP — {count} percobaan:");
    let timeout = Duration::from_millis(timeout_ms.max(1));
    let mut times: Vec<u128> = Vec::new();
    let mut fails = 0usize;
    for i in 1..=count {
        match try_once(ip, timeout) {
            Some(ms) => {
                times.push(ms);
                println!("  balasan {i}: {ms} ms");
            }
            None => {
                fails += 1;
                println!("  balasan {i}: timeout/gagal");
            }
        }
        if i < count && interval_ms > 0 {
            sleep(Duration::from_millis(interval_ms));
        }
    }
    let loss = fails as f64 / count as f64 * 100.0;
    println!("\nRingkasan {host} ({ip}):");
    println!("  terkirim {count}, diterima {}, hilang {fails} ({loss:.1}%)", times.len());
    if !times.is_empty() {
        let min = *times.iter().min().unwrap();
        let max = *times.iter().max().unwrap();
        let avg = times.iter().sum::<u128>() as f64 / times.len() as f64;
        println!("  latency ms: min {min} | rata-rata {avg:.1} | maks {max}");
    }
}
