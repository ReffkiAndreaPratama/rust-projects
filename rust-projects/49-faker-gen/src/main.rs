//! Faker Gen — data contoh deterministik (nama, email, HP, kota, perusahaan)
//! untuk kebutuhan testing. Pakai --seed agar hasil bisa direproduksi.
//! Contoh: faker-gen --seed 42 --count 5
//!         faker-gen --seed 1 --csv > data-contoh.csv

use tools_shared::{args, flag_value, has_flag, Rng};

const FIRST: [&str; 20] = [
    "Andi", "Budi", "Citra", "Dewi", "Eka", "Fajar", "Gita", "Hadi", "Intan", "Joko", "Kiki",
    "Laras", "Made", "Nina", "Oscar", "Putri", "Rudi", "Sari", "Tono", "Umi",
];
const LAST: [&str; 20] = [
    "Saputra", "Wijaya", "Kusuma", "Rahayu", "Pratama", "Nugroho", "Sari", "Hidayat", "Firmansyah",
    "Anggraini", "Prakoso", "Utami", "Setiawan", "Nugraha", "Halim", "Gunawan", "Salim", "Hartono",
    "Wibowo", "Santoso",
];
const CITIES: [&str; 12] = [
    "Jakarta", "Bandung", "Surabaya", "Medan", "Semarang", "Makassar", "Palembang", "Yogyakarta",
    "Denpasar", "Batam", "Pontianak", "Malang",
];
const COMPANY_ROOT: [&str; 12] = [
    "Nusantara", "Cakra", "Bintang", "Samudra", "Wira", "Tirta", "Mega", "Putra", "Sinar", "Guna",
    "Cipta", "Aneka",
];
const COMPANY_SUFFIX: [&str; 6] = ["Teknologi", "Solusi", "Digital", "Kreasi", "Internasional", "Sejahtera"];
const JOBS: [&str; 10] = [
    "Insinyur Perangkat Lunak", "Desainer Grafis", "Akuntan", "Guru", "Dokter", "Marketing",
    "Data Analyst", "Manajer Produk", "Teknisi", "Penulis",
];
const DOMAINS: [&str; 6] = ["example.com", "contoh.id", "mail.test", "domainku.id", "surat.id", "pos.dev"];

fn pick<'a>(rng: &mut Rng, list: &[&'a str]) -> &'a str {
    list[rng.below(list.len())]
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("faker-gen — data dummy deterministik untuk testing");
        println!("  --seed N     benih RNG (hasil sama untuk seed sama)");
        println!("  --count N    jumlah baris (default 5)");
        println!("  --csv        output data CSV");
        return;
    }
    let mut rng = match flag_value(&a, "--seed").and_then(|v| v.parse::<u64>().ok()) {
        Some(s) => Rng::new(s),
        None => Rng::from_system(),
    };
    let count: usize = flag_value(&a, "--count")
        .and_then(|v| v.parse().ok())
        .unwrap_or(5)
        .clamp(1, 10_000);
    let csv = has_flag(&a, "--csv");
    if csv {
        println!("nama,email,username,telepon,kota,perusahaan,pekerjaan");
    }
    for _ in 0..count {
        let name = format!("{} {}", pick(&mut rng, &FIRST), pick(&mut rng, &LAST));
        let username = format!(
            "{}.{}{}",
            name.split_whitespace().next().unwrap_or("").to_ascii_lowercase(),
            name.split_whitespace().last().unwrap_or("").to_ascii_lowercase(),
            10 + rng.below(90)
        );
        let email = format!("{}@{}", username, pick(&mut rng, &DOMAINS));
        let phone = format!(
            "08{:02}-{:04}-{:04}",
            rng.below(100),
            rng.below(10000),
            rng.below(10000)
        );
        let city = pick(&mut rng, &CITIES);
        let company = format!("{} {}", pick(&mut rng, &COMPANY_ROOT), pick(&mut rng, &COMPANY_SUFFIX));
        let job = pick(&mut rng, &JOBS);
        if csv {
            println!("{name},{email},{username},{phone},{city},{company},{job}");
        } else {
            println!(
                "{name} | {email} | {phone} | {city} | {company} | {job}"
            );
        }
    }
}
