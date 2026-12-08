//! Sudoku GUI — grid 9x9 dapat diedit, konflik disorot, ada tombol
//! Periksa (banding solusi) dan generator puzzle baru.
//! Contoh: sudoku-gui [--smoke]

use tools_shared::{args, Rng};

type Grid = [u8; 81];

fn can_place(g: &Grid, idx: usize, val: u8) -> bool {
    let (x, y) = (idx % 9, idx / 9);
    for i in 0..9 {
        if g[y * 9 + i] == val || g[i * 9 + x] == val {
            return false;
        }
    }
    let (bx, by) = (x / 3 * 3, y / 3 * 3);
    for dy in 0..3 {
        for dx in 0..3 {
            if g[(by + dy) * 9 + (bx + dx)] == val {
                return false;
            }
        }
    }
    true
}

fn solve(g: &mut Grid) -> bool {
    let Some(idx) = g.iter().position(|&v| v == 0) else {
        return true;
    };
    for val in 1..=9u8 {
        if can_place(g, idx, val) {
            g[idx] = val;
            if solve(g) {
                return true;
            }
            g[idx] = 0;
        }
    }
    false
}

fn fill_random(g: &mut Grid, rng: &mut Rng) -> bool {
    let Some(idx) = g.iter().position(|&v| v == 0) else {
        return true;
    };
    let mut nums: Vec<u8> = (1..=9).collect();
    rng.shuffle(&mut nums);
    for val in nums {
        if can_place(g, idx, val) {
            g[idx] = val;
            if fill_random(g, rng) {
                return true;
            }
            g[idx] = 0;
        }
    }
    false
}

fn conflicts(g: &Grid) -> Vec<bool> {
    let mut bad = vec![false; 81];
    for i in 0..81 {
        if g[i] == 0 {
            continue;
        }
        let mut copy = *g;
        let v = copy[i];
        copy[i] = 0;
        if !can_place(&copy, i, v) {
            bad[i] = true;
        }
    }
    bad
}

struct SudokuApp {
    puzzle: Grid,
    cells: [String; 81],
    solution: Grid,
    status: String,
    rng: Rng,
}

impl SudokuApp {
    fn new_game(&mut self, remove: usize) {
        let mut solved = [0u8; 81];
        fill_random(&mut solved, &mut self.rng);
        self.solution = solved;
        self.puzzle = solved;
        let mut idx: Vec<usize> = (0..81).collect();
        self.rng.shuffle(&mut idx);
        for &i in idx.iter().take(remove) {
            self.puzzle[i] = 0;
        }
        self.cells = std::array::from_fn(|i| {
            if self.puzzle[i] == 0 {
                String::new()
            } else {
                self.puzzle[i].to_string()
            }
        });
        self.status = format!("Puzzle baru ({remove} kosong). Klik Periksa untuk memeriksa jawabanmu.");
    }
    fn current_grid(&self) -> Grid {
        let mut g = [0u8; 81];
        for i in 0..81 {
            g[i] = self.cells[i].trim().parse::<u8>().unwrap_or(0);
            if g[i] > 9 {
                g[i] = 0;
            }
        }
        g
    }
    fn check(&mut self) {
        let g = self.current_grid();
        let bad = conflicts(&g);
        let n_bad = bad.iter().filter(|&&b| b).count();
        let correct = (0..81).filter(|&i| g[i] != 0 && g[i] == self.solution[i]).count();
        let filled = g.iter().filter(|&&v| v != 0).count();
        self.status = if filled == 81 && n_bad == 0 && correct == 81 {
            "🎉 SEMPURNA — semua benar!".to_string()
        } else {
            format!("Terisi {filled}/81 · benar {correct} · konflik {n_bad}")
        };
    }
}

impl eframe::App for SudokuApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Sudoku");
                if ui.button("🔄 Puzzle baru (mudah)").clicked() {
                    self.new_game(35);
                }
                if ui.button("Puzzle baru (sedang)").clicked() {
                    self.new_game(45);
                }
                if ui.button("✓ Periksa").clicked() {
                    self.check();
                }
                if ui.button("Tampilkan solusi").clicked() {
                    for i in 0..81 {
                        self.cells[i] = self.solution[i].to_string();
                    }
                    self.status = "Solusi ditampilkan.".into();
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let grid = self.current_grid();
            let bad = conflicts(&grid);
            for y in 0..9 {
                ui.horizontal(|ui| {
                    for x in 0..9 {
                        let i = y * 9 + x;
                        if self.puzzle[i] != 0 {
                            let mut lbl = egui::RichText::new(self.puzzle[i].to_string()).strong().monospace();
                            if bad[i] {
                                lbl = lbl.color(egui::Color32::RED);
                            }
                            ui.label(lbl);
                        } else {
                            let mut edit = egui::TextEdit::singleline(&mut self.cells[i])
                                .desired_width(24.0)
                                .font(egui::FontId::monospace(15.0));
                            let _ = bad[i]; // konflik diringkas di status bar (warna latar TextEdit tak ada di egui 0.29)
                            ui.add(edit);
                        }
                        if !self.cells[i].is_empty() {
                            // batasi satu digit saat berubah
                            let cleaned: String = self.cells[i].chars().filter(|c| c.is_ascii_digit()).take(1).collect();
                            if cleaned != self.cells[i] {
                                self.cells[i] = cleaned;
                            }
                        }
                        if x % 3 == 2 {
                            ui.label("│");
                        }
                    }
                });
                if y % 3 == 2 && y != 8 {
                    ui.separator();
                }
            }
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("sudoku-gui — Sudoku GUI dapat diedit dengan pemeriksa konflik. --smoke untuk tes generator+solver.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        let mut rng = Rng::new(3);
        let mut solved = [0u8; 81];
        fill_random(&mut solved, &mut rng);
        let mut puzzle = solved;
        for i in (0..81).step_by(3) {
            puzzle[i] = 0;
        }
        let mut copy = puzzle;
        let ok = solve(&mut copy);
        println!("smoke: generate+solve ok={ok}, solusi baris1={}", copy[..9].iter().map(|v| v.to_string()).collect::<String>());
        return;
    }
    let mut app = SudokuApp {
        puzzle: [0; 81],
        cells: std::array::from_fn(|_| String::new()),
        solution: [0; 81],
        status: String::new(),
        rng: Rng::from_system(),
    };
    app.new_game(40);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([640.0, 620.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Sudoku",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
