//! Snake di terminal — tanpa crate eksternal.
//! Raw mode & pembacaan keyboard memakai Win32 Console API langsung
//! (GetConsoleMode/SetConsoleMode via FFI), gambar digambar dengan
//! ANSI escape codes. Kendali: WASD / arrow keys, q untuk keluar.
//! Mode demo tanpa interaksi: snake-game --auto 30

use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::time::Duration;
use std::path::Path;
use tools_shared::{args, read_lines, write_lines, Rng};

fn load_highscore() -> u32 {
    read_lines(Path::new("snake-highscore.txt"))
        .first()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

fn save_highscore(score: u32) {
    if score > load_highscore() {
        let _ = write_lines(Path::new("snake-highscore.txt"), &[score.to_string()]);
    }
}

const W: i32 = 30;
const H: i32 = 15;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}
impl Dir {
    fn delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }
    fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

struct Game {
    snake: VecDeque<(i32, i32)>,
    dir: Dir,
    food: (i32, i32),
    score: u32,
    rng: Rng,
}

impl Game {
    fn new(seed: u64) -> Self {
        let mut g = Game {
            snake: VecDeque::from([(8, 7), (7, 7), (6, 7)]),
            dir: Dir::Right,
            food: (20, 7),
            score: 0,
            rng: Rng::new(seed),
        };
        g.spawn_food();
        g
    }
    fn spawn_food(&mut self) {
        loop {
            let x = self.rng.below(W as usize) as i32;
            let y = self.rng.below(H as usize) as i32;
            if !self.snake.contains(&(x, y)) {
                self.food = (x, y);
                return;
            }
        }
    }
    /// true bila masih hidup setelah langkah ini
    fn step(&mut self) -> bool {
        let (dx, dy) = self.dir.delta();
        let (hx, hy) = *self.snake.front().expect("ular kosong");
        let head = (hx + dx, hy + dy);
        if head.0 < 0 || head.0 >= W || head.1 < 0 || head.1 >= H || self.snake.contains(&head) {
            return false;
        }
        self.snake.push_front(head);
        if head == self.food {
            self.score += 10;
            self.spawn_food();
        } else {
            self.snake.pop_back();
        }
        true
    }
    fn frame(&self) -> String {
        let mut s = format!("Snake — skor: {}  (WASD/panah, q keluar)\r\n", self.score);
        s.push_str(&"+".repeat((W * 2 + 2) as usize));
        s.push_str("\r\n");
        for y in 0..H {
            s.push('|');
            for x in 0..W {
                let cell = if (x, y) == self.food {
                    "🍎"
                } else if self.snake.front() == Some(&(x, y)) {
                    "██"
                } else if self.snake.contains(&(x, y)) {
                    "▓▓"
                } else {
                    "  "
                };
                s.push_str(cell);
            }
            s.push_str("|\r\n");
        }
        s.push_str(&"+".repeat((W * 2 + 2) as usize));
        s
    }
}

fn run_auto(ticks: usize) {
    let mut g = Game::new(42);
    let turns = [Dir::Right, Dir::Down, Dir::Left, Dir::Up];
    for i in 0..ticks {
        if i > 0 && i % 10 == 0 {
            g.dir = turns[(i / 10) % turns.len()];
        }
        if !g.step() {
            println!("Game over pada tick {i} (skor {})", g.score);
            break;
        }
    }
    println!("{}", g.frame().replace("\r\n", "\n"));
    println!("Mode auto selesai: skor {}, panjang ular {}.", g.score, g.snake.len());
}

// ---------------------------------------------------------------- Win32 console

#[cfg(windows)]
mod win_console {
    use std::ffi::c_void;

    const ENABLE_PROCESSED_INPUT: u32 = 0x0001;
    const ENABLE_LINE_INPUT: u32 = 0x0002;
    const ENABLE_ECHO_INPUT: u32 = 0x0004;
    const ENABLE_VIRTUAL_TERMINAL_INPUT: u32 = 0x0200;
    const STD_INPUT_HANDLE: i32 = -10;

    extern "system" {
        fn GetStdHandle(which: i32) -> *mut c_void;
        fn GetConsoleMode(handle: *mut c_void, mode: *mut u32) -> i32;
        fn SetConsoleMode(handle: *mut c_void, mode: u32) -> i32;
    }

    pub struct RawGuard {
        handle: *mut c_void,
        original: u32,
    }

    impl RawGuard {
        pub fn new() -> Option<Self> {
            unsafe {
                let handle = GetStdHandle(STD_INPUT_HANDLE);
                if handle.is_null() || handle as usize == usize::MAX {
                    return None;
                }
                let mut mode: u32 = 0;
                if GetConsoleMode(handle, &mut mode) == 0 {
                    return None;
                }
                let raw = (mode
                    & !(ENABLE_PROCESSED_INPUT | ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT))
                    | ENABLE_VIRTUAL_TERMINAL_INPUT;
                if SetConsoleMode(handle, raw) == 0 {
                    return None;
                }
                Some(RawGuard { handle, original: mode })
            }
        }
    }

    impl Drop for RawGuard {
        fn drop(&mut self) {
            unsafe {
                let _ = SetConsoleMode(self.handle, self.original);
            }
        }
    }
}

fn spawn_reader() -> Receiver<Vec<u8>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let stdin = io::stdin();
        let mut lock = stdin.lock();
        let mut buf = [0u8; 64];
        loop {
            match lock.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if tx.send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
            }
        }
    });
    rx
}

/// Terjemahkan stream byte keyboard (termasuk escape sequence panah) jadi aksi.
/// Mengembalikan false bila harus keluar.
fn handle_bytes(bytes: &[u8], game: &mut Game, paused: &mut bool) -> bool {
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            0x1b => {
                // ESC [ A/B/C/D untuk arrow keys pada mode VT input
                if i + 2 < bytes.len() && bytes[i + 1] == b'[' {
                    let want = match bytes[i + 2] {
                        b'A' => Some(Dir::Up),
                        b'B' => Some(Dir::Down),
                        b'C' => Some(Dir::Right),
                        b'D' => Some(Dir::Left),
                        _ => None,
                    };
                    if let Some(d) = want {
                        if d != game.dir.opposite() {
                            game.dir = d;
                        }
                    }
                    i += 3;
                    continue;
                }
                return false; // Esc sendiri = keluar
            }
            b'q' | b'Q' => return false,
            b' ' => *paused = !*paused,
            b'w' | b'W' if game.dir != Dir::Down => game.dir = Dir::Up,
            b's' | b'S' if game.dir != Dir::Up => game.dir = Dir::Down,
            b'a' | b'A' if game.dir != Dir::Right => game.dir = Dir::Left,
            b'd' | b'D' if game.dir != Dir::Left => game.dir = Dir::Right,
            _ => {}
        }
        i += 1;
    }
    true
}

#[cfg(windows)]
fn run_interactive() -> Option<u32> {
    let _guard = win_console::RawGuard::new()?;
    let rx = spawn_reader();
    let mut game = Game::new(Rng::from_system().next_u64());
    let mut stdout = io::stdout();
    let mut paused = false;
    let _ = write!(stdout, "\x1b[?25l\x1b[2J\x1b[H"); // sembunyikan kursor & bersihkan
    loop {
        let _ = write!(stdout, "\x1b[H{}", game.frame());
        if paused {
            let _ = write!(stdout, "\r\nDIPASS — tekan Space untuk lanjut, q untuk keluar");
        }
        let _ = stdout.flush();
        // kecepatan naik seiring skor (130ms -> minimum 60ms)
        let tick_ms = (130u64.saturating_sub((game.score / 50) as u64 * 8)).max(60);
        match rx.recv_timeout(Duration::from_millis(tick_ms)) {
            Ok(bytes) => {
                if !handle_bytes(&bytes, &mut game, &mut paused) {
                    break;
                }
                // kosongkan antrean lain yang sudah masuk
                while let Ok(more) = rx.try_recv() {
                    if !handle_bytes(&more, &mut game, &mut paused) {
                        break;
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        if !paused && !game.step() {
            break;
        }
    }
    save_highscore(game.score);
    let _ = write!(stdout, "\x1b[?25h\u{7}");
    let _ = stdout.flush();
    Some(game.score)
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("snake-game — kendali WASD / arrow, Space pause, q keluar.\n  --auto <tick>  demo otomatis tanpa keyboard\n  Skor tertinggi tersimpan di snake-highscore.txt");
        return;
    }
    if let Some(t) = a.windows(2).find(|w| w[0] == "--auto") {
        run_auto(t[1].parse().unwrap_or(30));
        return;
    }
    #[cfg(windows)]
    {
        match run_interactive() {
            Some(score) => {
                println!("Skor akhir: {score} — terima kasih sudah bermain!");
                println!("Skor tertinggi: {}", load_highscore());
            }
            None => {
                println!("Mode interaktif butuh console Windows. Coba: snake-game --auto 30");
                run_auto(30);
            }
        }
    }
    #[cfg(not(windows))]
    {
        println!("Snake interaktif di project ini memakai Win32 console. Di platform lain pakai --auto.");
        run_auto(30);
    }
}
