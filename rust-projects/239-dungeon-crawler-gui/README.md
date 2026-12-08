# 239 dungeon crawler gui

Project ini digenerate dengan readme-generator. Lengkapi deskripsi ini dengan tujuan & fitur utama projectmu.

## Teknologi

- Rust (Cargo)

### Package Rust

- Nama: `dungeon-crawler-gui`
- Versi: `0.1.0`

Dependensi utama:
- `tools-shared`
- `eframe`
- `egui`
- `image`

## Struktur

```text
239-dungeon-crawler-gui/
├── Cargo.toml
├── assets/
│   ├── LICENSE-kenney.txt
│   ├── Tiles/
│   │   ├── tile_0000.png
│   │   ├── tile_0001.png
│   │   ├── tile_0002.png
│   │   ├── tile_0003.png
│   │   ├── tile_0004.png
│   │   ├── tile_0005.png
│   │   ├── tile_0006.png
│   │   ├── tile_0007.png
│   │   ├── tile_0008.png
│   │   ├── tile_0009.png
│   │   ├── tile_0010.png
│   │   ├── tile_0011.png
│   │   ├── tile_0012.png
│   │   ├── tile_0013.png
│   │   ├── tile_0014.png
│   │   ├── tile_0015.png
│   │   ├── tile_0016.png
│   │   ├── tile_0017.png
│   │   ├── tile_0018.png
│   │   ├── tile_0019.png
│   │   ├── tile_0020.png
│   │   ├── tile_0021.png
│   │   ├── tile_0022.png
│   │   ├── tile_0023.png
│   │   ├── tile_0024.png
│   │   ├── tile_0025.png
│   │   ├── tile_0026.png
│   │   ├── tile_0027.png
│   │   ├── tile_0028.png
│   │   ├── tile_0029.png
│   │   ├── tile_0030.png
│   │   ├── tile_0031.png
│   │   ├── tile_0032.png
│   │   ├── tile_0033.png
│   │   ├── tile_0034.png
│   │   ├── tile_0035.png
│   │   ├── tile_0036.png
│   │   ├── tile_0037.png
│   │   ├── tile_0038.png
│   │   ├── tile_0039.png
│   │   ├── tile_0040.png
│   │   ├── tile_0041.png
│   │   ├── tile_0042.png
│   │   ├── tile_0043.png
│   │   ├── tile_0044.png
│   │   ├── tile_0045.png
│   │   ├── tile_0046.png
│   │   ├── tile_0047.png
│   │   ├── tile_0048.png
│   │   ├── tile_0049.png
│   │   ├── tile_0050.png
│   │   ├── tile_0051.png
│   │   ├── tile_0052.png
│   │   ├── tile_0053.png
│   │   ├── tile_0054.png
│   │   ├── tile_0055.png
│   │   ├── tile_0056.png
│   │   ├── tile_0057.png
│   │   ├── tile_0058.png
│   │   ├── tile_0059.png
│   │   ├── tile_0060.png
│   │   ├── tile_0061.png
│   │   ├── tile_0062.png
│   │   ├── tile_0063.png
│   │   ├── tile_0064.png
│   │   ├── tile_0065.png
│   │   ├── tile_0066.png
│   │   ├── tile_0067.png
│   │   ├── tile_0068.png
│   │   ├── tile_0069.png
│   │   ├── tile_0070.png
│   │   ├── tile_0071.png
│   │   ├── tile_0072.png
│   │   ├── tile_0073.png
│   │   ├── tile_0074.png
│   │   ├── tile_0075.png
│   │   ├── tile_0076.png
│   │   ├── tile_0077.png
│   │   ├── tile_0078.png
│   │   ├── tile_0079.png
│   │   ├── tile_0080.png
│   │   ├── tile_0081.png
│   │   ├── tile_0082.png
│   │   ├── tile_0083.png
│   │   ├── tile_0084.png
│   │   ├── tile_0085.png
│   │   ├── tile_0086.png
│   │   ├── tile_0087.png
│   │   ├── tile_0088.png
│   │   ├── tile_0089.png
│   │   ├── tile_0090.png
│   │   ├── tile_0091.png
│   │   ├── tile_0092.png
│   │   ├── tile_0093.png
│   │   ├── tile_0094.png
│   │   ├── tile_0095.png
│   │   ├── tile_0096.png
│   │   ├── tile_0097.png
│   │   ├── tile_0098.png
│   │   ├── tile_0099.png
│   │   ├── tile_0100.png
│   │   ├── tile_0101.png
│   │   ├── tile_0102.png
│   │   ├── tile_0103.png
│   │   ├── tile_0104.png
│   │   ├── tile_0105.png
│   │   ├── tile_0106.png
│   │   ├── tile_0107.png
│   │   ├── tile_0108.png
│   │   ├── tile_0109.png
│   │   ├── tile_0110.png
│   │   ├── tile_0111.png
│   │   ├── tile_0112.png
│   │   ├── tile_0113.png
│   │   ├── tile_0114.png
│   │   ├── tile_0115.png
│   │   ├── tile_0116.png
│   │   ├── tile_0117.png
│   │   ├── tile_0118.png
│   │   ├── tile_0119.png
│   │   ├── tile_0120.png
│   │   ├── tile_0121.png
│   │   ├── tile_0122.png
│   │   ├── tile_0123.png
│   │   ├── tile_0124.png
│   │   ├── tile_0125.png
│   │   ├── tile_0126.png
│   │   ├── tile_0127.png
│   │   ├── tile_0128.png
│   │   ├── tile_0129.png
│   │   ├── tile_0130.png
│   │   └── tile_0131.png
│   ├── tilemap-packed.png
│   └── tilemap.png
└── src/
    └── main.rs
```

## Komposisi file

- `.png` — 134 file
- `.toml` — 1 file
- `.txt` — 1 file
- `.rs` — 1 file

## Cara menjalankan

```bash
cargo run -p dungeon-crawler-gui
```

## Lisensi

MIT
