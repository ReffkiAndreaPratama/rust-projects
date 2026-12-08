# Beres

CLI tool berbasis **Rust** untuk membereskan folder: melihat statistik isi folder, menampilkan pohon folder, mencari file duplikat berdasarkan isi, merapikan file berdasarkan kategori, dan membersihkan folder kosong.

Project ini sengaja dibuat **hanya dengan standard library Rust** (tanpa crate eksternal), supaya mudah di-build, cepat, dan enak dijadikan bahan belajar: cocok sebagai project Rust pertamamu yang langsung berguna.

## Fitur

| Perintah | Fungsi |
|---|---|
| `beres stats [folder]` | Ringkasan: jumlah file & folder, total ukuran, ukuran per kategori, ekstensi terbesar, dan 10 file terbesar |
| `beres tree [folder] [--depth N]` | Pohon folder dengan ukuran tiap file |
| `beres dupe [folder]` | Cari file yang **isinya sama persis** (dikelompokkan per ukuran, lalu per hash isi) beserta potensi ruang yang bisa dihemat |
| `beres organize [folder]` | Pindah file di level atas ke `Images/ Docs/ Audio/ Video/ Archives/ Code/ Others/` |
| `beres clean [folder]` | Hapus folder kosong, termasuk folder yang hanya berisi folder kosong |
| `beres watch [folder] [--interval N]` | Pantau folder (polling) dan rapikan file baru otomatis |
| `beres undo [folder]` | Batalkan organize terakhir (dari `.beres-history.txt`) |

`stats` dan `dupe` juga mendukung output JSON dengan flag `--json` (siap diparsing script lain).

### Aman secara default

`organize` dan `clean` bersifat **dry-run secara default**: tanpa flag `--apply`, perintah hanya menampilkan pratinjau dan tidak mengubah apa pun.

```powershell
beres organize C:\Users\kamu\Downloads            # pratinjau saja
beres organize C:\Users\kamu\Downloads --apply    # benar-benar dipindah
```

## Cara build & jalan

Project ini butuh Rust. Kalau belum punya, install sekali saja:

```powershell
winget install Rustlang.Rustup
# atau download rustup-init.exe dari https://rustup.rs lalu jalankan
```

Lalu dari folder project ini (`beres-rs`):

```powershell
cargo build --release      # binary jadi di target\release\beres.exe
cargo run -- stats .\contoh
cargo test                 # jalankan unit test
```

Atau langsung:

```powershell
.\target\release\beres.exe --help
```

> Tips: tambahkan folder `target\release` ke `PATH`, atau salin `beres.exe` ke folder yang sudah ada di `PATH` supaya bisa dipanggil dengan `beres` dari mana saja.

## Contoh pemakaian

```powershell
beres stats .\contoh
beres tree .\contoh --depth 2
beres dupe .\contoh
beres organize .\contoh            # pratinjau
beres organize .\contoh --apply    # benar-benar dipindah
beres clean .\contoh --apply       # hapus folder kosong
```

Coba juga di folder aslimu (aman, karena default-nya pratinjau):

```powershell
beres stats $HOME\Downloads
beres dupe $HOME\Downloads
```

## Struktur project

```
beres-rs/
├── Cargo.toml
├── README.md
├── contoh/            # folder contoh aman untuk dicoba
└── src/
    ├── main.rs        # entry point & parsing argumen CLI
    ├── commands.rs    # implementasi stats, tree, dupe, organize, clean
    ├── walk.rs        # penelusuran folder rekursif
    └── util.rs        # format ukuran, kategori file, hash isi, anti-tabrakan nama
```

## Yang dipelajari di project ini

- Struktur project Rust & `Cargo` (`cargo new`, `cargo build`, `cargo run`, `cargo test`)
- Module (`mod`), `Path`/`PathBuf`, dan `std::fs`
- Rekursi untuk menelusuri pohon folder
- `HashMap` untuk mengelompokkan file (per kategori, per ukuran, per hash)
- Hash isi file dengan `std::collections::hash_map::DefaultHasher`, dibaca per chunk supaya hemat memori
- Penanganan error dengan `Result` dan `Box<dyn Error>`
- Unit test (`#[test]`) tanpa framework tambahan

## Ide pengembangan selanjutnya

- `beres watch [folder]` — pantau folder dan auto-organize file baru yang masuk
- Warna output untuk terminal (tanpa crate, pakai ANSI escape code manual)
- Mode interaktif: tanya konfirmasi sebelum memindah/menghapus
- Perintah `beres rename` untuk rename massal (`foto (1).jpg` → `foto_001.jpg`)
- Laporan duplikat diekspor ke CSV/JSON
- Riwayat undo untuk `organize` (folder `.beres-history\`)

## Lisensi

MIT
