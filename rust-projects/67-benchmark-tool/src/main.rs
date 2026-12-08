//! Benchmark Tool — benchmark CPU (sieve, fib, sort, hash) & IO disk lokal.
//! Contoh: benchmark-tool
//!         benchmark-tool --scale 3   (semua beban x3)

use std::fs;
use std::hint::black_box;
use std::time::Instant;
use tools_shared::{args, flag_value, Rng};

fn bench_sieve(repeat: usize) -> (std::time::Duration, String) {
    let t = Instant::now();
    let mut total = 0usize;
    for _ in 0..repeat {
        let n = 2_000_000usize;
        let mut is_prime = vec![true; n + 1];
        is_prime[0] = false;
        is_prime[1] = false;
        let mut i = 2;
        while i * i <= n {
            if is_prime[i] {
                let mut j = i * i;
                while j <= n {
                    is_prime[j] = false;
                    j += i;
                }
            }
            i += 1;
        }
        total += is_prime.iter().filter(|&&p| p).count();
    }
    (t.elapsed(), format!("{}*{repeat} prima <=2.000.000", black_box(total)))
}

fn bench_fib(repeat: usize) -> (std::time::Duration, String) {
    let t = Instant::now();
    let mut sum: u128 = 0;
    for _ in 0..repeat * 10 {
        let (mut a, mut b): (u128, u128) = (0, 1);
        for _ in 1..35 {
            let c = a + b;
            a = b;
            b = c;
        }
        sum += b;
    }
    (
        t.elapsed(),
        format!("fib(35) x{} (sum={})", repeat * 10, black_box(sum)),
    )
}

fn bench_sort(rng: &mut Rng, repeat: usize) -> (std::time::Duration, String) {
    let mut data: Vec<u64> = (0..200_000).map(|_| rng.next_u64()).collect();
    let t = Instant::now();
    for _ in 0..repeat {
        data.sort_unstable();
        data.reverse();
    }
    (t.elapsed(), format!("sort {} u64 x{repeat}", data.len()))
}

fn bench_hash() -> (std::time::Duration, String) {
    let data: Vec<u8> = (0..8 * 1024 * 1024).map(|i| (i % 251) as u8).collect();
    let t = Instant::now();
    let mut acc: u64 = 0;
    for _ in 0..20 {
        let mut h: u64 = 0xcbf29ce484222325;
        for &b in &data {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        acc ^= h;
    }
    (t.elapsed(), format!("FNV-1a 8MB x20 (acc={})", black_box(acc)))
}

fn bench_io() -> (std::time::Duration, String) {
    let path = "bench-tmp.bin";
    let data = vec![b'x'; 16 * 1024 * 1024];
    let t = Instant::now();
    let write_ok = fs::write(path, &data).is_ok();
    let read_len = fs::read(path).map(|v| v.len()).unwrap_or(0);
    let _ = fs::remove_file(path);
    (
        t.elapsed(),
        format!("tulis+baca 16MB (ok={write_ok}, terbaca {read_len} byte)"),
    )
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("benchmark-tool — benchmark CPU & IO lokal");
        println!("  --scale N   pengali beban (default 1)");
        return;
    }
    let scale: usize = flag_value(&a, "--scale")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1)
        .clamp(1, 20);
    let mut rng = Rng::from_system();

    println!("Benchmark (scale {scale}) — angka \"hasil\" sekadar bukti kerja dilakukan:");
    let results: Vec<(&str, (std::time::Duration, String))> = vec![
        ("Sieve prima <=2jt", bench_sieve(scale)),
        ("Fibonacci iteratif", bench_fib(scale)),
        ("Sort 200rb u64", bench_sort(&mut rng, scale)),
        ("Hash FNV 8MB", bench_hash()),
        ("IO disk 16MB", bench_io()),
    ];
    for (name, (dur, detail)) in &results {
        println!(
            "  {:<20} {:>10.1} ms   {}",
            name,
            dur.as_secs_f64() * 1000.0,
            detail
        );
    }
}
