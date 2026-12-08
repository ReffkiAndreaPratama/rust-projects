//! Math Tool — faktorial, GCD/LCM, prima, faktorisasi, permutasi/kombinasi, Fibonacci.
//! Contoh: math-tool factorial 10
//!         math-tool gcd 48 36
//!         math-tool factor 360
//!         math-tool comb 10 3
//!         math-tool fib 20

use tools_shared::{args, has_flag};

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n % 2 == 0 {
        return n == 2;
    }
    let mut i = 3u64;
    while i * i <= n {
        if n % i == 0 {
            return false;
        }
        i += 2;
    }
    true
}

fn factorial(n: u64) -> Option<u128> {
    let mut r: u128 = 1;
    for i in 2..=n {
        r = r.checked_mul(i as u128)?;
    }
    Some(r)
}

fn fib(n: u64) -> Option<u128> {
    if n == 0 {
        return Some(0);
    }
    let (mut a, mut b): (u128, u128) = (0, 1);
    for _ in 1..n {
        let c = a.checked_add(b)?;
        a = b;
        b = c;
    }
    Some(b)
}

fn perm(n: u64, r: u64) -> Option<u128> {
    if r > n {
        return None;
    }
    let mut res: u128 = 1;
    for i in 0..r {
        res = res.checked_mul((n - i) as u128)?;
    }
    Some(res)
}

fn comb(n: u64, r: u64) -> Option<u128> {
    if r > n {
        return None;
    }
    let r = r.min(n - r);
    let mut res: u128 = 1;
    for i in 0..r {
        res = res.checked_mul((n - i) as u128)? / (i + 1) as u128;
    }
    Some(res)
}

fn arg_u64(a: &[String], idx: usize) -> Option<u64> {
    a.get(idx).and_then(|s| s.parse().ok())
}
fn arg_i128(a: &[String], idx: usize) -> Option<i128> {
    a.get(idx).and_then(|s| s.parse().ok())
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") || a.is_empty() {
        println!("math-tool — kalkulator matematika CLI");
        println!("  math-tool factorial <n>     n!");
        println!("  math-tool gcd <a> <b>       faktor persekutuan terbesar");
        println!("  math-tool lcm <a> <b>       kelipatan persekutuan terkecil");
        println!("  math-tool prime <n>         cek bilangan prima");
        println!("  math-tool factor <n>        faktorisasi prima");
        println!("  math-tool fib <n>           bilangan Fibonacci ke-n (0-indexed)");
        println!("  math-tool perm <n> <r>      permutasi P(n,r)");
        println!("  math-tool comb <n> <r>      kombinasi C(n,r)");
        return;
    }
    match a[0].as_str() {
        "factorial" => match arg_u64(&a, 1).and_then(factorial) {
            Some(v) => println!("{}! = {}", a[1], v),
            None => println!("Di luar jangkauan u128 (atau argumen tidak valid). Maks praktis ~34."),
        },
        "gcd" => match (arg_i128(&a, 1), arg_i128(&a, 2)) {
            (Some(x), Some(y)) => println!("gcd({x}, {y}) = {}", gcd(x, y)),
            _ => println!("Contoh: math-tool gcd 48 36"),
        },
        "lcm" => match (arg_i128(&a, 1), arg_i128(&a, 2)) {
            (Some(x), Some(y)) => {
                let g = gcd(x, y);
                if g == 0 {
                    println!("lcm tidak terdefinisi untuk 0 dan 0");
                } else {
                    println!("lcm({x}, {y}) = {}", (x / g * y).abs());
                }
            }
            _ => println!("Contoh: math-tool lcm 12 18"),
        },
        "prime" => match arg_u64(&a, 1) {
            Some(n) => println!("{n} adalah {}", if is_prime(n) { "bilangan prima" } else { "bukan prima" }),
            None => println!("Contoh: math-tool prime 97"),
        },
        "factor" => match arg_u64(&a, 1) {
            Some(0) | None => println!("Contoh: math-tool factor 360 (n > 0)"),
            Some(1) => println!("1 tidak punya faktorisasi prima"),
            Some(mut n) => {
                let mut parts: Vec<String> = Vec::new();
                let mut p = 2u64;
                while p * p <= n {
                    if n % p == 0 {
                        let mut count = 0;
                        while n % p == 0 {
                            n /= p;
                            count += 1;
                        }
                        parts.push(if count == 1 { format!("{p}") } else { format!("{p}^{count}") });
                    }
                    p += if p == 2 { 1 } else { 2 };
                }
                if n > 1 {
                    parts.push(format!("{n}"));
                }
                println!("{} = {}", a[1], parts.join(" × "));
            }
        },
        "fib" => match arg_u64(&a, 1).and_then(fib) {
            Some(v) => println!("fib({}) = {}", a[1], v),
            None => println!("Di luar jangkauan u128 (n praktis maks ~186)."),
        },
        "perm" => match (arg_u64(&a, 1), arg_u64(&a, 2)) {
            (Some(n), Some(r)) => match perm(n, r) {
                Some(v) => println!("P({n},{r}) = {v}"),
                None => println!("Di luar jangkauan u128 atau r > n."),
            },
            _ => println!("Contoh: math-tool perm 10 3"),
        },
        "comb" => match (arg_u64(&a, 1), arg_u64(&a, 2)) {
            (Some(n), Some(r)) => match comb(n, r) {
                Some(v) => println!("C({n},{r}) = {v}"),
                None => println!("Di luar jangkauan u128 atau r > n."),
            },
            _ => println!("Contoh: math-tool comb 10 3"),
        },
        other => println!("Perintah tak dikenal: {other} (coba --help)"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn math_basics() {
        assert_eq!(gcd(48, 36), 12);
        assert!(is_prime(97));
        assert!(!is_prime(91));
        assert_eq!(factorial(5), Some(120));
        assert_eq!(fib(10), Some(55));
        assert_eq!(comb(10, 3), Some(120));
        assert_eq!(perm(10, 3), Some(720));
    }
}
