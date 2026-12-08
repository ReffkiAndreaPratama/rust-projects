//! Brainfuck Interpreter — jalankan program Brainfuck dari argumen/file.
//! Contoh: brainfuck-interpreter "++++++++[>++++[>++>+++>+++>+<<<<-]>+>+>->>+[<]<-]>>.>---.+++++++..++.>."
//!         brainfuck-interpreter --file program.bf --input "halo"
//! Karakter non-Brainfuck diabaikan (komentar bebas).

use std::fs;
use std::io::{self, Read};
use tools_shared::{args, flag_value, has_flag};

fn build_jumps(program: &[char]) -> Result<Vec<Option<usize>>, String> {
    let mut jumps: Vec<Option<usize>> = vec![None; program.len()];
    let mut stack: Vec<usize> = Vec::new();
    for (i, &c) in program.iter().enumerate() {
        match c {
            '[' => stack.push(i),
            ']' => {
                let open = stack
                    .pop()
                    .ok_or_else(|| format!("']' tanpa '[' di posisi {i}"))?;
                jumps[open] = Some(i);
                jumps[i] = Some(open);
            }
            _ => {}
        }
    }
    if let Some(open) = stack.first() {
        return Err(format!("'[' tanpa ']' di posisi {open}"));
    }
    Ok(jumps)
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("brainfuck-interpreter — jalankan program Brainfuck");
        println!("  brainfuck-interpreter \"<program>\" [--input <teks>] [--steps N] [--dump]");
        println!("  brainfuck-interpreter --file program.bf [opsi lain sama]");
        return;
    }
    let program: String = match flag_value(&a, "--file") {
        Some(f) => match fs::read_to_string(&f) {
            Ok(t) => t,
            Err(e) => {
                println!("Gagal membaca {f}: {e}");
                return;
            }
        },
        None => a
            .iter()
            .filter(|w| !w.starts_with('-'))
            .cloned()
            .collect::<Vec<_>>()
            .join(" "),
    };
    if program.trim().is_empty() {
        println!("Program kosong. Contoh: brainfuck-interpreter \"++++++++[>++++[>++>+++>+++>+<<<<-]>+>+>->>+[<]<-]>>.>---.+++++++..++.>(\"");
        return;
    }
    let input_data: Vec<u8> = match flag_value(&a, "--input") {
        Some(s) => s.into_bytes(),
        None => {
            if program.contains(',') {
                let mut buf = Vec::new();
                let _ = io::stdin().read_to_end(&mut buf);
                buf
            } else {
                Vec::new()
            }
        }
    };
    let max_steps: u64 = flag_value(&a, "--steps")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1_000_000);

    let chars: Vec<char> = program.chars().collect();
    let jumps = match build_jumps(&chars) {
        Ok(j) => j,
        Err(e) => {
            println!("Program tidak valid: {e}");
            return;
        }
    };

    let mut tape = vec![0i32; 30_000];
    let mut ptr: usize = 0;
    let mut pc: usize = 0;
    let mut steps: u64 = 0;
    let mut inp = 0usize;
    let mut out: Vec<u8> = Vec::new();

    while pc < chars.len() {
        steps += 1;
        if steps > max_steps {
            println!("\n[melewati batas {max_steps} langkah — program mungkin loop tak berujung]");
            break;
        }
        match chars[pc] {
            '>' => {
                ptr += 1;
                if ptr >= tape.len() {
                    println!("\n[pointer keluar tape di langkah {steps}]");
                    break;
                }
            }
            '<' => {
                if ptr == 0 {
                    println!("\n[pointer keluar tape (ke kiri) di langkah {steps}]");
                    break;
                }
                ptr -= 1;
            }
            '+' => tape[ptr] = tape[ptr].wrapping_add(1),
            '-' => tape[ptr] = tape[ptr].wrapping_sub(1),
            '.' => out.push(tape[ptr] as u8),
            ',' => {
                tape[ptr] = if inp < input_data.len() {
                    input_data[inp] as i32
                } else {
                    0
                };
                inp += 1;
            }
            '[' => {
                if tape[ptr] == 0 {
                    pc = jumps[pc].unwrap_or(pc);
                }
            }
            ']' => {
                if tape[ptr] != 0 {
                    pc = jumps[pc].unwrap_or(pc);
                }
            }
            _ => {}
        }
        pc += 1;
    }

    print!("{}", String::from_utf8_lossy(&out));
    if has_flag(&a, "--dump") {
        let nonzero: Vec<String> = tape
            .iter()
            .enumerate()
            .filter(|(_, v)| **v != 0)
            .map(|(i, v)| format!("{i}:{v}"))
            .collect();
        println!(
            "\n[dump] langkah={steps} pointer={ptr} sel-non-nol: {}",
            if nonzero.is_empty() { "(kosong)".to_string() } else { nonzero.join(", ") }
        );
    }
}
