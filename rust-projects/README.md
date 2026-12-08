# Rust Projects — 254 Project Sekaligus

Workspace berisi **254 project Rust yang bisa langsung di-build**, ditambah
satu library bersama `shared/` (helper tanggal, HTTP, CSV, JSON,
file-walking, RNG — semuanya std-only).

Lokasi: `C:\Users\tama\Documents\rust-projects\`

## Build & jalan

Butuh Rust. Di mesin ini Rust sudah terinstall (GNU toolchain). Kalau
`cargo` belum dikenal di terminal baru, jalankan dulu:

```powershell
$env:PATH += ";$env:USERPROFILE\.cargo\bin"
```

Build & test semuanya sekali jalan:

```powershell
cargo test --workspace     # 9 unit test (shared + game-2048 + photo-duplicate + wordle)
cargo build --release      # menghasilkan 254 .exe di target\release\
```

Jalankan satu project, contohnya:

```powershell
cargo run -p todo-cli -- add "Belajar Rust"
.\target\release\todo-cli.exe list
```

Setiap project punya petunjuk lengkap di header `src/main.rs` dan
README-nya masing-masing (digenerate oleh project `41-readme-generator`).

## Daftar project

### Produktivitas
| # | Project | Contoh jalan |
|---|---------|--------------|
| 01 | **todo-cli** — tugas berprioritas, disimpan di `todos.txt` | `todo-cli add "Belajar Rust" --prio 1` |
| 02 | **habit-tracker** — kebiasaan + streak harian | `habit-tracker check "Baca buku"` |
| 03 | **pomodoro-cli** — timer fokus 25/5 | `pomodoro-cli --minutes 25 --break 5` |
| 04 | **expense-tracker** — catat uang + laporan per kategori | `expense-tracker add 15000 Makanan "Nasi"` |
| 05 | **password-generator** — password kuat + estimasi entropi | `password-generator --length 20 --count 3` |
| 06 | **notes-cli** — catatan teks + pencarian | `notes-cli add "Ide" "isi catatan"` |
| 07 | **mood-tracker** — jurnal suasana hati 1–5 | `mood-tracker log 4 "Hari baik"` |
| 08 | **wheel-of-names** — undian nama animasi terminal | `wheel-of-names Alice Bob Citra` |

### File & sistem
| # | Project | Contoh jalan |
|---|---------|--------------|
| 09 | **download-organizer** — rapikan folder per kategori + mode `--watch` | `download-organizer Downloads --apply` |
| 10 | **backup-tool** — snapshot bertimestamp + manifest checksum + restore | `backup-tool backup ./project ./backups` |
| 11 | **rename-massal** — ganti potongan nama / nomor urut (preview dulu) | `rename-massal . --find IMG_ --replace foto-` |
| 12 | **file-encryptor** — enkripsi file berbasis password | `file-encryptor encrypt rahasia.txt --pass demo123` |
| 13 | **qr-generator** — teks jadi QR terminal/SVG (crate `qrcode`) | `qr-generator "https://contoh.com"` |
| 14 | **disk-analyzer** — folder/file terbesar + bar chart | `disk-analyzer ~/Downloads` |
| 15 | **photo-duplicate** — cari foto mirip via average hash (format PPM/PGM) | `photo-duplicate ./foto` |

### Data & kantor
| # | Project | Contoh jalan |
|---|---------|--------------|
| 16 | **csv-explorer** — preview/filter/sort/statistik CSV | `csv-explorer --file data.csv --stats` |
| 17 | **json-tool** — validasi/pretty/get-path/ringkasan JSON | `json-tool get data.json user.name` |
| 18 | **format-converter** — CSV ↔ JSON ↔ YAML | `format-converter data.csv data.json` |
| 19 | **db-browser** — telusuri tabel CSV dalam folder | `db-browser select produk.csv --where kota=Jakarta` |
| 20 | **terminal-chart** — grafik batang/garis ASCII | `terminal-chart 10 25 7 40` |
| 21 | **log-analyzer** — hitung level log + pesan tersering | `log-analyzer app.log --level ERROR` |

### Network
| # | Project | Contoh jalan |
|---|---------|--------------|
| 22 | **url-checker** — status HTTP banyak URL | `url-checker http://example.com` |
| 23 | **lan-server** — sajikan folder di jaringan lokal | `lan-server ./berbagi --port 8000` |
| 24 | **port-scanner** — pindai port TCP (sistem milikmu sendiri!) | `port-scanner localhost --end 1024` |
| 25 | **rss-reader** — judul berita dari feed RSS/Atom | `rss-reader http://127.0.0.1:8000/feed.xml` |
| 26 | **parallel-downloader** — download chunk Range paralel | `parallel-downloader http://.../file.zip --threads 8` |
| 27 | **ip-info** — resolve hostname + latency TCP | `ip-info localhost` |

### Game
| # | Project | Contoh jalan |
|---|---------|--------------|
| 28 | **wordle-game** — tebak kata 5 huruf | `wordle-game` |
| 29 | **snake-game** — Snake Win32 console + `crossterm`-free | `snake-game` / `snake-game --auto 30` |
| 30 | **game-2048** — 2048 lengkap | `game-2048` / `game-2048 --auto 20` |
| 31 | **minesweeper** — 9x9, klik pertama selalu aman | `minesweeper` |
| 32 | **dungeon-roguelike** — map prosedural + monster | `dungeon-roguelike --seed 3` |
| 33 | **quiz-trivia** — 10 soal, opsi diacak | `quiz-trivia` |
| 34 | **text-adventure** — cerita bercabang + kunci perunggu | `text-adventure --auto` |
| 35 | **idle-game** — Warung Kopi clicker/incremental | `idle-game --auto 30` |

### GUI/TUI & unik
| # | Project | Contoh jalan |
|---|---------|--------------|
| 36 | **pomodoro-tui** — Pomodoro panel terminal ANSI | `pomodoro-tui --minutes 25` |
| 37 | **image-compressor** — resize + kompres ulang JPEG/PNG (crate `image`) | `image-compressor foto.jpg kecil.jpg --quality 75` |
| 38 | **system-monitor** — RAM + proses terberat (Windows) | `system-monitor --top 10` |
| 39 | **sticky-notes** — catatan tempel berlabel warna & pin | `sticky-notes add "Beli kopi" --color kuning --pin` |
| 40 | **exif-organizer** — foto ke folder Tahun/Bulan dari EXIF | `exif-organizer ./foto-asli` |
| 41 | **readme-generator** — README otomatis dari struktur folder | `readme-generator . --title "Project Ku"` |
| 42 | **typing-test** — ukur WPM & akurasi ketikan | `typing-test` |
| 43 | **unit-converter** — panjang/berat/waktu/data/suhu/uang | `unit-converter 10 km m` |
| 44 | **world-clock** — waktu kota-kota dunia (offset standar) | `world-clock Jakarta Tokyo` |

Plus project bonus yang sudah ada sebelumnya: **`beres-rs`** di folder
tetangga (`Documents\beres-rs`) — file organizer versi lengkap.

## Batch 2 — 24 project tambahan (45–68)

| # | Project | Contoh jalan |
|---|---------|--------------|
| 45 | **git-stats** — statistik repo git lokal | `git-stats .` |
| 46 | **weather-cli** — cuaca & ramalan Open-Meteo (HTTPS, tanpa key) | `weather-cli Jakarta --days 7` |
| 47 | **hash-tool** — SHA-256/512 file, folder, teks, verify | `hash-tool file.zip` |
| 48 | **text-tool** — hitung kata, ganti case, slug, base64 | `text-tool slug "Judul Artikel"` |
| 49 | **faker-gen** — data dummy deterministik untuk testing | `faker-gen --seed 42 --csv` |
| 50 | **stopwatch** — stopwatch lap + timer mundur | `stopwatch --timer 120` |
| 51 | **date-tool** — selisih/tambah hari, weekday, umur | `date-tool age 2000-05-17` |
| 52 | **loan-simulator** — simulasi cicilan + tabel per tahun | `loan-simulator 500000000 --years 20` |
| 53 | **periodic-table** — 36 unsur pertama | `periodic-table Fe` |
| 54 | **morse-tool** — encode/decode Morse (+ beep di Windows) | `morse-tool encode "SOS"` |
| 55 | **cipher-tool** — Caesar & Vigenère | `cipher-tool vigenere kunci "halo"` |
| 56 | **hangman-game** — tebak kata + solver auto | `hangman-game --auto` |
| 57 | **blackjack-game** — lawan dealer, bankroll & taruhan | `blackjack-game --auto` |
| 58 | **memory-match** — cocokkan pasangan kartu 4x4 | `memory-match --seed 3` |
| 59 | **tower-hanoi** — main + solver langkah optimal | `tower-hanoi --solve` |
| 60 | **math-tool** — faktorial, prima, faktorisasi, perm/comb, fib | `math-tool factor 360` |
| 61 | **sudoku-solver** — solve & generate Sudoku | `sudoku-solver generate --seed 3` |
| 62 | **brainfuck-interpreter** — jalankan program Brainfuck | `brainfuck-interpreter "+++. "` |
| 63 | **rpn-calculator** — kalkulator RPN & infix | `rpn-calculator --infix "2*(3+4)^2"` |
| 64 | **ascii-art** — gambar jadi seni teks | `ascii-art foto.jpg --width 100` |
| 65 | **tcp-chat** — server & client chat TCP multi-client | `tcp-chat server --port 7777` |
| 66 | **todo-rest-api** — REST API CRUD JSON persisten | `todo-rest-api --port 8080` |
| 67 | **benchmark-tool** — benchmark CPU & IO lokal | `benchmark-tool --scale 2` |
| 68 | **ping-tool** — latency & loss TCP per host | `ping-tool example.com --count 6` |

## Batch 3 — 24 project tambahan (69–92)

| # | Project | Contoh jalan |
|---|---------|--------------|
| 69 | **body-metrics** — BMI, BMR, TDEE, berat ideal | `body-metrics tdee 65 170 25 m` |
| 70 | **clip-tool** — clipboard Windows via PowerShell | `clip-tool copy "halo"` lalu `clip-tool paste` |
| 71 | **password-vault** — brankas multi-entri terenkripsi AEAD | `password-vault init --pass master12345` |
| 72 | **suit-game** — gunting batu kertas lawan komputer | `suit-game --auto 10` |
| 73 | **reaction-timer** — uji kecepatan reaksi | `reaction-timer --rounds 3` |
| 74 | **lights-out** — puzzle lampu 5x5 + solver GF(2) | `lights-out --auto --seed 4` |
| 75 | **simon-game** — ingat urutan warna | `simon-game --auto` |
| 76 | **math-drill** — latihan aritmetika cepat | `math-drill --op mul --count 10` |
| 77 | **geography-quiz** — tebak ibu kota dunia | `geography-quiz --count 8` |
| 78 | **investment-calculator** — bunga majemuk + setoran bulanan | `investment-calculator 10000000 --years 10` |
| 79 | **electricity-calculator** — estimasi biaya listrik alat | `electricity-calculator 1000 --hours 8` |
| 80 | **fuel-calculator** — estimasi bensin & biaya perjalanan | `fuel-calculator 350 --consumption 12` |
| 81 | **text-diff** — diff dua file teks (LCS) | `text-diff lama.txt baru.txt` |
| 82 | **tail-tool** — baris terakhir file + follow + grep | `tail-tool app.log --follow --grep ERROR` |
| 83 | **markdown-render** — render Markdown ke terminal ANSI | `markdown-render README.md` |
| 84 | **color-palette** — warna dominan gambar | `color-palette foto.jpg --colors 10` |
| 85 | **wav-tool** — generate nada/melodi WAV + info file | `wav-tool melody --out lagu.wav` |
| 86 | **json-schema-validator** — validasi JSON terhadap skema | `json-schema-validator skema.json data.json` |
| 87 | **regex-tester** — uji regex + capture groups | `regex-tester --groups '(\w+)@(\w+)' "a@b.id"` |
| 88 | **cron-next** — waktu jalan berikutnya dari ekspresi cron | `cron-next "0 9 * * 1-5" --count 3` |
| 89 | **uuid-gen** — generate & validasi UUID v4 | `uuid-gen --count 5` |
| 90 | **lorem-gen** — generator teks lorem ipsum | `lorem-gen --paragraphs 2 --seed 7` |
| 91 | **base-converter** — konversi basis & bitwise | `base-converter 255 10 2` |
| 92 | **calendar-gen** — kalender bulan/tahun (hari ini ditandai *) | `calendar-gen 2026 12` |

## Batch 4 — UI modern (93–110)

GUI ditulis ulang dari nol dengan `egui`/`eframe` (inspirasi pola UI project
populer di kolom kanan; bukan copy-paste source). Semua GUI punya mode
`--smoke` untuk tes tanpa jendela.

| # | Project | Inspirasi | Contoh jalan |
|---|---------|-----------|--------------|
| 93 | **file-explorer** — penjelajah file GUI | Files/Nautilus | `file-explorer [folder]` |
| 94 | **system-dashboard** — grafik CPU/RAM + proses | btop/bottom | `system-dashboard` |
| 95 | **image-gallery** — thumbnail & pratinjau besar | Eye of GNOME | `image-gallery [folder]` |
| 96 | **markdown-editor** — tulis kiri, pratinjau kanan | Typora/Obsidian | `markdown-editor catatan.md` |
| 97 | **json-explorer** — pohon JSON expand/collapse + cari | JSON Crack | `json-explorer data.json` |
| 98 | **csv-viewer** — tabel, filter, sortir kolom | Modern CSV | `csv-viewer data.csv` |
| 99 | **git-gui** — status/log/diff/commit | GitHub Desktop | `git-gui [repo]` |
| 100 | **calculator-gui** — keypad + riwayat | Windows Calculator | `calculator-gui` |
| 101 | **kanban-board** — papan Todo/Doing/Done persisten | Trello | `kanban-board` |
| 102 | **budget-dashboard** — ringkasan per kategori +_bar_ | Actual Budget | `budget-dashboard expenses.txt` |
| 103 | **color-studio** — RGB/HSV slider + salin hex | ColorSnapper | `color-studio FF8800` |
| 104 | **text-editor** — editor + find/replace + statistik | VS Code (lite) | `text-editor file.txt` |
| 105 | **file-manager-tui** — file manager terminal ratatui | yazi/lf | `file-manager-tui` |
| 106 | **minesweeper-gui** — klik kiri/kanan, 3 difficulty | Minesweeper klasik | `minesweeper-gui` |
| 107 | **tetris-gui** — 7 tetromino, rotasi, skor/level | Tetris modern | `tetris-gui` |
| 108 | **photo-editor** — kecerahan/kontras/filter/simpan | Photopea/Paint | `photo-editor gambar.jpg` |
| 109 | **qr-studio** — pratinjau QR + simpan PNG/SVG | QR maker | `qr-studio` |
| 110 | **vault-gui** — brankas GUI (format sama dgn #71) | Bitwarden desktop | `vault-gui --file vault.dat` |

## Batch 5 — UI modern lanjutan (111–128)

Semua GUI punya mode `--smoke` (tes logika tanpa jendela). Fitur nyata,
bukan sekadar tampilan: data tersimpan di file lokal masing-masing.

| # | Project | Contoh jalan |
|---|---------|--------------|
| 111 | **snake-gui** — snake kanvas egui + highscore | `snake-gui` |
| 112 | **weather-dashboard** — grafik suhu maks/min 7 hari | `weather-dashboard Jakarta` |
| 113 | **audio-player** — putar WAV/MP3/FLAC/OGG (rodio) | `audio-player [folder]` |
| 114 | **screen-color-picker** — warna piksel di kursor (Win32) | `screen-color-picker` |
| 115 | **habit-tracker-gui** — kalender centang kebiasaan | `habit-tracker-gui` |
| 116 | **portfolio-tracker** — nilai & untung/rugi aset | `portfolio-tracker` |
| 117 | **download-manager** — antrean unduh + progress (thread) | `download-manager` |
| 118 | **rss-reader-gui** — daftar & detail berita feed | `rss-reader-gui [url]` |
| 119 | **world-clock-dashboard** — kartu kota +analog_ | `world-clock-dashboard` |
| 120 | **typing-race-gui** — ketik per karakter berwarna, WPM live | `typing-race-gui` |
| 121 | **sudoku-gui** — grid editabel, deteksi konflik, generator | `sudoku-gui` |
| 122 | **calendar-planner** — acara per tanggal (JSON) | `calendar-planner` |
| 123 | **contact-manager** — buku kontak CRUD + cari | `contact-manager` |
| 124 | **inventory-manager** — stok +/- & peringatan menipis | `inventory-manager` |
| 125 | **recipe-manager** — koleksi resep CRUD + cari | `recipe-manager` |
| 126 | **memory-match-gui** — kartu emoji 4x4 | `memory-match-gui --seed 3` |
| 127 | **metronome-gui** — BPM, aksen bar, tap tempo (rodio) | `metronome-gui --bpm 132` |
| 128 | **drawing-canvas** — goresan mouse, warna/kuas, simpan PNG | `drawing-canvas` |

## Batch 6 — UI modern lanjutan (129–146)

| # | Project | Contoh jalan |
|---|---------|--------------|
| 129 | **chess-gui** — catur lengkap (castling/en passant/skakmat, undo) | `chess-gui` |
| 130 | **crypto-dashboard** — harga CoinGecko + grafik sparkline 7 hari | `crypto-dashboard` |
| 131 | **screenshot-annotator** — tangkap layar Win32 + coretan + simpan PNG | `screenshot-annotator` |
| 132 | **epub-reader** — bab EPUB urut spine OPF, ukuran font | `epub-reader buku.epub` |
| 133 | **system-monitor-tui** — dashboard terminal ala btop | `system-monitor-tui` |
| 134 | **hex-editor** — hex dump, edit byte, cari pola hex | `hex-editor file.bin` |
| 135 | **diff-viewer** — diff dua file dengan warna | `diff-viewer lama.txt baru.txt` |
| 136 | **api-client** — REST client (method/headers/body/body JSON) | `api-client` |
| 137 | **sqlite-browser-gui** — tabel + editor query SQLite | `sqlite-browser-gui data.db` |
| 138 | **log-viewer** — filter level, cari, follow | `log-viewer app.log` |
| 139 | **regex-studio** — highlight live + capture groups | `regex-studio` |
| 140 | **2048-gui** — papan geser egui + highscore | `2048-gui` |
| 141 | **flappy-gui** — burung + pipa, fisika delta-time | `flappy-gui` |
| 142 | **breakout-gui** — paddle/ball/bata, nyawa & skor | `breakout-gui` |
| 143 | **mind-map** — node seret + konektor, simpan JSON | `mind-map` |
| 144 | **gantt-planner** — timeline tugas + progres | `gantt-planner` |
| 145 | **invoice-generator** — item/pajak/total, ekspor TXT/JSON | `invoice-generator` |
| 146 | **subtitle-editor** — sunting .srt (teks & waktu) | `subtitle-editor film.srt` |

## Batch 7 — UI modern + tool sistem (147–164)

Pola UI/fitur terinspirasi proyek-proyek sejenis (Baobab, WizTree,
Task Manager, dsb.), ditulis ulang dari nol dengan crate publik —
bukan salin-tempel kode mentah.

| # | Project | Contoh jalan |
|---|---------|--------------|
| 147 | **chess-vs-ai** — catur lawan mesin minimax alpha-beta (kedalaman 1–3) | `chess-vs-ai --depth 3` |
| 148 | **gif-player** — putar GIF frame-per-frame + kontrol transport | `gif-player animasi.gif` |
| 149 | **stock-screener** — harga saham Yahoo Finance, tanpa API key | `stock-screener` |
| 150 | **disk-usage-gui** — ukuran per entri folder + bar chart | `disk-usage-gui` |
| 151 | **terminal-gui** — shell interaktif GUI (cmd/sh via pipe*) | `terminal-gui` |
| 152 | **screen-recorder** — rekam layar Win32 jadi GIF | `screen-recorder` |
| 153 | **image-collage** — gabung banyak gambar jadi kolase PNG/JPG | `image-collage folder-gambar` |
| 154 | **pdf-text-reader** — ekstrak teks PDF per halaman (lopdf) | `pdf-text-reader dokumen.pdf` |
| 155 | **drum-machine** — step sequencer drum 16 langkah (rodio) | `drum-machine` |
| 156 | **synth-keyboard** — piano 2 oktaf sine/square/sawtooth | `synth-keyboard` |
| 157 | **http-load-tester** — uji beban HTTP paralel (endpoint milikmu sendiri) | `http-load-tester` |
| 158 | **dns-tool** — query DNS A/AAAA/MX/TXT/dll via Google DoH | `dns-tool example.com` |
| 159 | **ssl-checker** — handshake TLS asli + fingerprint SHA-256 sertifikat | `ssl-checker example.com` |
| 160 | **subnet-calculator** — network/broadcast/host range dari IP + CIDR | `subnet-calculator` |
| 161 | **process-manager** — daftar proses sistem, akhiri proses (konfirmasi) | `process-manager` |
| 162 | **clipboard-history** — riwayat clipboard teks, klik untuk salin lagi | `clipboard-history` |
| 163 | **font-explorer** — jelajahi & pratinjau font sistem langsung | `font-explorer` |
| 164 | **icon-extractor** — ekstrak ikon .exe/.dll Win32 jadi PNG | `icon-extractor program.exe` |

Catatan Batch 7: stock-screener memakai Yahoo Finance chart API karena
endpoint Stooq sekarang membalas 404. terminal-gui memakai shell via
pipe (cmd.exe/sh), bukan PTY conpty — di mesin ini proses conpty gagal
`STATUS_DLL_INIT_FAILED` (0xC0000142); program layar-penuh interaktif
di dalam terminal tidak didukung, perintah baris-per-baris normal jalan.

## Batch 8 — chart, media, utilitas sistem, dan game (165–182)

| # | Project | Contoh jalan |
|---|---------|--------------|
| 165 | **stock-chart-gui** — grafik garis interaktif Yahoo + tooltip & volume | `stock-chart-gui` |
| 166 | **video-tool-gui** — info ffprobe + konversi ffmpeg (MP4/WebM/MP3/GIF) | `video-tool-gui video.mp4` |
| 167 | **env-viewer-gui** — semua env var, cari & salin (rahasia disamarkan) | `env-viewer-gui` |
| 168 | **jwt-decoder-gui** — decode header/payload JWT + status exp/iat/nbf | `jwt-decoder-gui` |
| 169 | **palette-extractor-gui** — warna dominan gambar, klik salin HEX | `palette-extractor-gui gambar.jpg` |
| 170 | **exif-viewer-gui** — semua field EXIF + thumbnail (kamadak-exif) | `exif-viewer-gui foto.jpg` |
| 171 | **audio-visualizer-gui** — waveform + spektrum WAV (DFT) dan putar audio | `audio-visualizer-gui lagu.wav` |
| 172 | **battery-dashboard-gui** — persen/status/estimasi baterai Windows | `battery-dashboard-gui` |
| 173 | **services-gui** — daftar layanan Windows (sc.exe), start/stop | `services-gui` |
| 174 | **startup-manager-gui** — auto-start HKCU, nonaktifkan dengan cadangan | `startup-manager-gui` |
| 175 | **hosts-editor-gui** — sunting file hosts, simpan + backup otomatis | `hosts-editor-gui` |
| 176 | **network-info-gui** — IP lokal/publik, gateway/DNS, trafik antarmuka | `network-info-gui` |
| 177 | **habit-heatmap-gui** — peta konsistensi 26 minggu ala GitHub | `habit-heatmap-gui` |
| 178 | **resume-builder-gui** — formulir CV + pratinjau, ekspor HTML/JSON | `resume-builder-gui` |
| 179 | **retirement-planner-gui** — proyeksi pensiun + Monte Carlo (P10–P90) | `retirement-planner-gui` |
| 180 | **wordle-gui** — tebak kata 5 huruf, papan 6 ronde + keyboard virtual | `wordle-gui` |
| 181 | **pacman-gui** — labirin titik/pellet, hantu kejar + mode POWER | `pacman-gui` |
| 182 | **chord-library-gui** — 16 diagram akor gitar + strum bunyinya | `chord-library-gui` |

Catatan Batch 8: API baterai sysinfo sudah tidak ada di 0.30, jadi
battery-dashboard membaca `Win32_Battery` lewat PowerShell. JWT decoder
hanya men-decode (tidak memverifikasi signature). Start/stop layanan dan
penyimpanan hosts pada file sistem umumnya butuh Administrator.

## Batch 9 — dev tools, sistem Windows, dan game (183–200)

| # | Project | Contoh jalan |
|---|---------|--------------|
| 183 | **json-diff-gui** — diff JSON per path (sama/berubah/baru/hilang) | `json-diff-gui --a lama.json --b baru.json` |
| 184 | **csv-chart-gui** — grafik dari kolom numerik CSV (garis/titik/batang) | `csv-chart-gui data.csv` |
| 185 | **sql-playground-gui** — SQLite in-memory + data contoh, SQL bebas | `sql-playground-gui` |
| 186 | **graphql-client-gui** — POST query GraphQL + variabel, respons JSON | `graphql-client-gui` |
| 187 | **cpu-info-gui** — inventaris OS/CPU/RAM/disk via sysinfo | `cpu-info-gui` |
| 188 | **windows-update-gui** — daftar hotfix terpasang (Get-HotFix) | `windows-update-gui` |
| 189 | **installed-apps-gui** — program terpasang dari registry Uninstall | `installed-apps-gui` |
| 190 | **event-log-viewer-gui** — log Application/System/Security (wevtutil) | `event-log-viewer-gui` |
| 191 | **scheduled-tasks-gui** — tugas terjadwal (schtasks), aktif/nonaktifkan | `scheduled-tasks-gui` |
| 192 | **gif-maker-gui** — GIF animasi dari folder gambar (FPS + ukuran) | `gif-maker-gui folder-gambar` |
| 193 | **photo-filters-gui** — filter foto + kecerahan/kontras, ekspor PNG/JPG | `photo-filters-gui gambar.jpg` |
| 194 | **ascii-art-gui** — gambar jadi teks ASCII, salin/simpan .txt | `ascii-art-gui gambar.jpg` |
| 195 | **subscription-tracker-gui** — langganan + normalisasi bulanan/tahunan + jatuh tempo | `subscription-tracker-gui` |
| 196 | **savings-goal-gui** — target tabungan, progres, ETA & kebutuhan setoran | `savings-goal-gui` |
| 197 | **tax-calculator-gui** — estimasi PPh Indonesia (Pasal 17 + PTKP) | `tax-calculator-gui` |
| 198 | **connect-four-gui** — lawan AI minimax alpha-beta | `connect-four-gui --depth 4` |
| 199 | **space-invaders-gui** — tembak gelombang alien yang turun | `space-invaders-gui` |
| 200 | **tower-defense-gui** — tahan gelombang, 3 jenis menara | `tower-defense-gui` |

Catatan Batch 9: endpoint contoh GraphQL memakai Rick & Morty API publik
karena domain contoh sebelumnya sudah tidak bisa di-resolve. Aksi
sistem (start/stop layanan, aktif/nonaktifkan tugas, baca log Security)
umumnya butuh menjalankan aplikasi sebagai Administrator — errornya
ditampilkan apa adanya.

## Batch 10 — realtime, sistem Windows, media, dan tracker (201–218)

| # | Project | Contoh jalan |
|---|---------|--------------|
| 201 | **sse-client-gui** — dengarkan Server-Sent Events secara live | `sse-client-gui` |
| 202 | **tcp-forwarder-gui** — teruskan port lokal ke target TCP + statistik | `tcp-forwarder-gui` |
| 203 | **whois-gui** — lookup RDAP domain/IP (status, tanggal, nameserver) | `whois-gui example.com` |
| 204 | **web-crawler-gui** — crawl same-origin terbatas per halaman | `web-crawler-gui https://example.com` |
| 205 | **env-editor-gui** — sunting env var pengguna persisten (HKCU) + backup | `env-editor-gui` |
| 206 | **firewall-rules-gui** — daftar & toggle aturan firewall (netsh) | `firewall-rules-gui` |
| 207 | **printers-gui** — daftar printer + status + printer default | `printers-gui` |
| 208 | **video-to-gif-gui** — potong segmen video jadi GIF via ffmpeg | `video-to-gif-gui video.mp4` |
| 209 | **audio-cutter-gui** — potong segmen audio (MP3/WAV/M4A) via ffmpeg | `audio-cutter-gui lagu.mp3` |
| 210 | **subtitle-converter-gui** — konversi SRT <-> WebVTT + geser waktu | `subtitle-converter-gui film.srt` |
| 211 | **json-to-csv-gui** — array objek JSON menjadi CSV | `json-to-csv-gui` |
| 212 | **image-compare-gui** — bandingkan dua gambar + statistik selisih piksel | `image-compare-gui --a a.jpg --b b.jpg` |
| 213 | **pixel-art-editor-gui** — kanvas pixel 24×16, ekspor PNG transparan | `pixel-art-editor-gui` |
| 214 | **dividend-tracker-gui** — posisi dividen, income & yield on cost | `dividend-tracker-gui` |
| 215 | **bill-splitter-gui** — bagi pengeluaran bersama + hitung settle | `bill-splitter-gui` |
| 216 | **workout-tracker-gui** — log latihan + volume/PR per gerakan | `workout-tracker-gui` |
| 217 | **asteroids-gui** — kapal vektor vs asteroid yang pecah dua | `asteroids-gui` |
| 218 | **battleship-gui** — pasang armada (manual/acak), tembak AI buru-target | `battleship-gui` |

Catatan Batch 10: toggle firewall, edit env persisten, dan membaca log
berikutnya umumnya butuh Administrator; env editor selalu membuat
backup `env-user-backup.txt` sebelum mengubah registry. Crawler hanya
mengikuti tautan satu domain dan dibatasi jumlah halaman.

## Batch 11 — protokol manual, panel Windows, dan tracker (219–236)

| # | Project | Contoh jalan |
|---|---------|--------------|
| 219 | **websocket-client-gui** — WebSocket ws:// RFC6455 manual di atas TCP | `websocket-client-gui ws://localhost:9001` |
| 220 | **mqtt-client-gui** — MQTT 3.1.1 manual: CONNECT/SUB/PUBLISH/PING | `mqtt-client-gui` |
| 221 | **git-branch-gui** — daftar/checkout/buat/hapus branch Git | `git-branch-gui path/repo` |
| 222 | **cron-builder-gui** — susun cron 5 field + 5 jadwal berikutnya | `cron-builder-gui` |
| 223 | **password-audit-gui** — audit kekuatan kata sandi offline + entropi | `password-audit-gui` |
| 224 | **hash-verifier-gui** — SHA-256/512/1 file atau teks + verifikasi | `hash-verifier-gui file.bin` |
| 225 | **qr-batch-gui** — banyak QR PNG dari daftar teks sekaligus | `qr-batch-gui` |
| 226 | **windows-features-gui** — fitur Windows via DISM (label EN/ID) | `windows-features-gui` |
| 227 | **usb-devices-gui** — perangkat USB/HID/Bluetooth via Get-PnpDevice | `usb-devices-gui` |
| 228 | **wifi-networks-gui** — pindai SSID/sinyal/auth/kanal via netsh | `wifi-networks-gui` |
| 229 | **power-plan-gui** — lihat & aktifkan skema daya (powercfg) | `power-plan-gui` |
| 230 | **slideshow-maker-gui** — slideshow MP4 dari folder gambar via ffmpeg | `slideshow-maker-gui folder` |
| 231 | **text-to-speech-gui** — ucapkan teks / simpan WAV via Windows SAPI | `text-to-speech-gui` |
| 232 | **net-worth-tracker-gui** — aset/kewajiban per tanggal + tren grafik | `net-worth-tracker-gui` |
| 233 | **journal-gui** — jurnal harian mood/tag, cari & sunting entri | `journal-gui` |
| 234 | **bookmarks-manager-gui** — impor bookmark HTML browser + kelola | `bookmarks-manager-gui bookmarks.html` |
| 235 | **racing-gui** — balap top-down endless hindari lalu lintas | `racing-gui` |
| 236 | **music-composer-gui** — piano-roll 16 langkah, loop + ekspor WAV | `music-composer-gui` |

Catatan Batch 11: WebSocket client hanya ws:// plaintext (wss belum);
DISM di mesin ini menolak query tanpa Administrator (Error 740) —
jalankan windows-features-gui elevated untuk membaca/mengubah fitur,
parsernya sudah mendukung label Inggris dan Indonesia.

## Batch 12 — game aset publik CC0 (Kenney) + utilitas (237–254)

Semua game batch ini memakai aset publik berlisensi CC0 dari Kenney
(download dari kenney.nl) yang dibundel di folder `assets/` tiap proyek
beserta `LICENSE-kenney.txt`-nya, lalu di-embed ke binary dengan
`include_bytes!`. Terima kasih Kenney!

| # | Project | Contoh jalan |
|---|---------|--------------|
| 237 | **space-shooter-gui** — armada alien + meteor, sprite & laser CC0 | `space-shooter-gui` |
| 238 | **top-down-shooter-gui** — arena bidik mouse, sprite berputar CC0 | `top-down-shooter-gui` |
| 239 | **dungeon-crawler-gui** — roguelike tile Tiny Dungeon, peti & ramuan | `dungeon-crawler-gui` |
| 240 | **racing-pack-gui** — balap mobil sprite Racing Pack + cone | `racing-pack-gui` |
| 241 | **tower-defense-sprites-gui** — menara isometrik & musuh sprite CC0 | `tower-defense-sprites-gui` |
| 242 | **farm-game-gui** — tabur/siram/panen tile Tiny Farm | `farm-game-gui` |
| 243 | **api-status-monitor-gui** — pantau uptime endpoint HTTP berkala | `api-status-monitor-gui` |
| 244 | **folder-sync-gui** — rencana sync folder (dry-run, mirror opsional) | `folder-sync-gui` |
| 245 | **video-compressor-gui** — kompres video preset CRF via ffmpeg | `video-compressor-gui video.mp4` |
| 246 | **music-library-gui** — pindai metadata musik (ffprobe) + putar | `music-library-gui folder` |
| 247 | **disk-cleanup-gui** — kandidat Temp/Downloads besar, hapus terkonfirmasi | `disk-cleanup-gui` |
| 248 | **duplicate-finder-gui** — duplikat per ukuran+FNV, hemat ruang | `duplicate-finder-gui folder` |
| 249 | **translator-gui** — terjemahan MyMemory API 16 bahasa | `translator-gui` |
| 250 | **currency-converter-gui** — kurs Frankfurter (ECB) 23 mata uang | `currency-converter-gui` |
| 251 | **earthquake-monitor-gui** — gempa BMKG terkini + tautan peta | `earthquake-monitor-gui` |
| 252 | **podcast-player-gui** — feed RSS episode + putar enclosure audio | `podcast-player-gui` |
| 253 | **screen-magnifier-gui** — tangkap layar GDI + zoom mengikuti kursor | `screen-magnifier-gui` |
| 254 | **snippet-vault-gui** — brankas potongan kode, cari & salin | `snippet-vault-gui` |

Catatan Batch 12: queue unduhan DISM tetap butuh Administrator; game
Batch 12 memakai aset CC0 Kenney yang diunduh dari kenney.nl (paket
Space Shooter Redux, Top Down Shooter, Tiny Dungeon, Tiny Farm,
Racing Pack, Tower Defense, sci-fi/impact sounds) — lisensi menyertai
tiap folder aset game.

## Upgrade v2 (yang sudah ditingkatkan dari versi std-only awal)

- **HTTPS asli** untuk tool network (`shared` memakai `ureq` + rustls):
  url-checker, rss-reader, parallel-downloader, ip-info `--public`,
  dan unit-converter `--live` sekarang benar-benar HTTPS.
- **19 db-browser**: SQLite asli via `rusqlite` (bundled) —
  create-table/insert/schema/select/export ke JSON.
- **12 file-encryptor**: AEAD sungguhan — Argon2id + ChaCha20-Poly1305
  per chunk (salt & nonce acak per file, tag anti-tamper).
- **GUI egui** (`--gui`): 36 pomodoro, 37 image-compressor
  (drag-&-drop), 39 sticky-notes. Mode CLI/TUI tetap ada sebagai default.
- **09 download-organizer --watch**: filesystem events asli (crate
  `notify`), bukan polling. **Beres** juga dapat `watch` polling,
  `undo` organize, dan output `--json` untuk stats/dupe.
- **15 photo-duplicate**: JPG/PNG/GIF/BMP/WebP/PPM via crate `image`.
- **44 world-clock**: zona IANA `chrono-tz` — DST diperhitungkan benar.
- **38 system-monitor**: lintas platform via `sysinfo` (CPU + RAM + proses).
- **11 rename-massal**: regex (`--regex`, grup `$1`) + filter `--ext` + `undo`.
- **18 format-converter**: dua arah TOML juga didukung.
- Sisanya mendapat fitur lanjutan masing-masing: todo (due/tag/overdue),
  habit (target mingguan + stats), pomodoro (istirahat panjang + label),
  expense (budget + export), password (passphrase/PIN/check), notes (tags),
  mood (chart), wheel (banyak pemenang + riwayat), backup (incremental
  hardlink + verify), disk (ekstensi + JSON), csv (group-by/unique/export),
  json (keys/merge/minify), chart (SVG), log (since + JSON), lan-server
  (Range + HEAD), port-scanner (service + banner), wordle (hard mode +
  statistik), snake (pause + highscore + speed naik), 2048 (undo +
  autosave), minesweeper (easy/medium/hard), dungeon (potion + level),
  quiz (kategori + timer + rekor), text-adventure (story JSON eksternal),
  idle (offline earnings + dekor), exif (harian + dry-run), readme
  (info Cargo.toml + inject), typing (multi-round + riwayat).

Sisa batasan yang disengaja: mode interaktif snake khusus Windows
console (`--auto` di platform lain), dan beberapa catatan keamanan di
komentar kode 12/24 tetap berlaku (pakai hanya pada sistem milikmu).

## Struktur

```
rust-projects/
├── Cargo.toml            # workspace + dependensi bersama
├── shared/               # library tools-shared (lib.rs + json.rs)
├── 01-todo-cli/ ... 254-snippet-vault-gui/
└── target\release\       # 254 binary hasil build
```
