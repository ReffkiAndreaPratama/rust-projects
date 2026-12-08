//! Periodic Table Explorer — 36 unsur pertama: nomor atom, simbol, massa, kategori.
//! Contoh: periodic-table            (daftar semua)
//!         periodic-table Fe         (detail besi)
//!         periodic-table search logam

use tools_shared::{args, has_flag};

struct Element {
    num: u32,
    symbol: &'static str,
    name: &'static str,
    mass: f64,
    category: &'static str,
}

const ELEMENTS: &[Element] = &[
    Element { num: 1, symbol: "H", name: "Hidrogen", mass: 1.008, category: "Nonlogam" },
    Element { num: 2, symbol: "He", name: "Helium", mass: 4.003, category: "Gas mulia" },
    Element { num: 3, symbol: "Li", name: "Litium", mass: 6.94, category: "Logam alkali" },
    Element { num: 4, symbol: "Be", name: "Berilium", mass: 9.012, category: "Logam alkali tanah" },
    Element { num: 5, symbol: "B", name: "Boron", mass: 10.81, category: "Metaloid" },
    Element { num: 6, symbol: "C", name: "Karbon", mass: 12.011, category: "Nonlogam" },
    Element { num: 7, symbol: "N", name: "Nitrogen", mass: 14.007, category: "Nonlogam" },
    Element { num: 8, symbol: "O", name: "Oksigen", mass: 15.999, category: "Nonlogam" },
    Element { num: 9, symbol: "F", name: "Fluorin", mass: 18.998, category: "Halogen" },
    Element { num: 10, symbol: "Ne", name: "Neon", mass: 20.180, category: "Gas mulia" },
    Element { num: 11, symbol: "Na", name: "Natrium", mass: 22.990, category: "Logam alkali" },
    Element { num: 12, symbol: "Mg", name: "Magnesium", mass: 24.305, category: "Logam alkali tanah" },
    Element { num: 13, symbol: "Al", name: "Aluminium", mass: 26.982, category: "Logam" },
    Element { num: 14, symbol: "Si", name: "Silikon", mass: 28.085, category: "Metaloid" },
    Element { num: 15, symbol: "P", name: "Fosfor", mass: 30.974, category: "Nonlogam" },
    Element { num: 16, symbol: "S", name: "Belerang", mass: 32.06, category: "Nonlogam" },
    Element { num: 17, symbol: "Cl", name: "Klor", mass: 35.45, category: "Halogen" },
    Element { num: 18, symbol: "Ar", name: "Argon", mass: 39.948, category: "Gas mulia" },
    Element { num: 19, symbol: "K", name: "Kalium", mass: 39.098, category: "Logam alkali" },
    Element { num: 20, symbol: "Ca", name: "Kalsium", mass: 40.078, category: "Logam alkali tanah" },
    Element { num: 21, symbol: "Sc", name: "Skandium", mass: 44.956, category: "Logam transisi" },
    Element { num: 22, symbol: "Ti", name: "Titan", mass: 47.867, category: "Logam transisi" },
    Element { num: 23, symbol: "V", name: "Vanadium", mass: 50.942, category: "Logam transisi" },
    Element { num: 24, symbol: "Cr", name: "Kromium", mass: 51.996, category: "Logam transisi" },
    Element { num: 25, symbol: "Mn", name: "Mangan", mass: 54.938, category: "Logam transisi" },
    Element { num: 26, symbol: "Fe", name: "Besi", mass: 55.845, category: "Logam transisi" },
    Element { num: 27, symbol: "Co", name: "Kobalt", mass: 58.933, category: "Logam transisi" },
    Element { num: 28, symbol: "Ni", name: "Nikel", mass: 58.693, category: "Logam transisi" },
    Element { num: 29, symbol: "Cu", name: "Tembaga", mass: 63.546, category: "Logam transisi" },
    Element { num: 30, symbol: "Zn", name: "Seng", mass: 65.38, category: "Logam transisi" },
    Element { num: 31, symbol: "Ga", name: "Galium", mass: 69.723, category: "Logam" },
    Element { num: 32, symbol: "Ge", name: "Germanium", mass: 72.630, category: "Metaloid" },
    Element { num: 33, symbol: "As", name: "Arsenik", mass: 74.922, category: "Metaloid" },
    Element { num: 34, symbol: "Se", name: "Selenium", mass: 78.971, category: "Nonlogam" },
    Element { num: 35, symbol: "Br", name: "Bromin", mass: 79.904, category: "Halogen" },
    Element { num: 36, symbol: "Kr", name: "Kripton", mass: 83.798, category: "Gas mulia" },
];

fn print_element(e: &Element) {
    println!(
        "  {:>2}  {:<3} {:<16} {:>9}  {}",
        e.num, e.symbol, e.name, e.mass, e.category
    );
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("periodic-table — 36 unsur pertama");
        println!("  periodic-table              daftar semua unsur");
        println!("  periodic-table <simbol>     detail unsur, mis. Fe");
        println!("  periodic-table search <kata> cari nama/kategori/nomor");
        return;
    }
    if a.first().map(|s| s.as_str()) == Some("search") {
        let q = a[1..].join(" ").to_ascii_lowercase();
        let hits: Vec<&Element> = ELEMENTS
            .iter()
            .filter(|e| {
                e.symbol.to_ascii_lowercase() == q
                    || e.name.to_ascii_lowercase().contains(&q)
                    || e.category.to_ascii_lowercase().contains(&q)
                    || e.num.to_string() == q
            })
            .collect();
        if hits.is_empty() {
            println!("Tidak ada unsur yang cocok dengan '{q}'.");
        }
        for e in hits {
            print_element(e);
        }
        return;
    }
    if let Some(q) = a.first().filter(|w| !w.starts_with('-')) {
        if let Some(e) = ELEMENTS
            .iter()
            .find(|e| e.symbol.eq_ignore_ascii_case(q) || e.num.to_string() == *q)
        {
            println!("Detail unsur:");
            print_element(e);
            return;
        }
        println!("Simbol/nomor '{q}' tidak ditemukan di 36 unsur pertama. Coba: periodic-table search {q}");
        return;
    }
    println!("36 unsur pertama:");
    println!("  No  Sim Nama             Massa  Kategori");
    for e in ELEMENTS {
        print_element(e);
    }
}
