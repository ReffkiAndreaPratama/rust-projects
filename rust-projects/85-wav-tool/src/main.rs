//! WAV Tool — generate nada/melodi WAV (PCM16) dan baca info file WAV.
//! Contoh: wav-tool gen --freq 440 --secs 1 --out nada.wav
//!         wav-tool melody --out lagu.wav
//!         wav-tool info nada.wav

use std::fs;
use tools_shared::{args, flag_value, has_flag};

const SAMPLE_RATE: u32 = 44_100;

fn wave_sample(wave: &str, freq: f64, t: f64) -> f64 {
    let phase = (freq * t).fract();
    match wave {
        "square" => {
            if phase < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        "sawtooth" | "saw" => 2.0 * phase - 1.0,
        _ => (2.0 * std::f64::consts::PI * freq * t).sin(),
    }
}

fn write_wav(path: &str, samples: &[i16]) -> std::io::Result<()> {
    let mut bytes: Vec<u8> = Vec::new();
    let data_len = (samples.len() * 2) as u32;
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    bytes.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // byte rate
    bytes.extend_from_slice(&2u16.to_le_bytes()); // block align
    bytes.extend_from_slice(&16u16.to_le_bytes()); // bits
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    fs::write(path, bytes)
}

fn make_tone(freq: f64, secs: f64, wave: &str, volume: f64) -> Vec<i16> {
    let n = (secs * SAMPLE_RATE as f64) as usize;
    (0..n)
        .map(|i| {
            let t = i as f64 / SAMPLE_RATE as f64;
            (wave_sample(wave, freq, t) * volume * 32767.0) as i16
        })
        .collect()
}

fn u32le(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}
fn u16le(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}

fn info(path: &str) {
    let data = match fs::read(path) {
        Ok(d) => d,
        Err(e) => {
            println!("Gagal membaca {path}: {e}");
            return;
        }
    };
    if data.len() < 44 || &data[0..4] != b"RIFF" || &data[8..12] != b"WAVE" {
        println!("{path} bukan file WAV RIFF yang valid.");
        return;
    }
    let mut channels = 0u16;
    let mut sample_rate = 0u32;
    let mut bits = 0u16;
    let mut byte_rate = 0u32;
    let mut data_bytes = 0u32;
    let mut off = 12usize;
    while off + 8 <= data.len() {
        let id = &data[off..off + 4];
        let size = u32le(&data, off + 4) as usize;
        if id == b"fmt " && off + 24 <= data.len() {
            channels = u16le(&data, off + 10);
            sample_rate = u32le(&data, off + 12);
            byte_rate = u32le(&data, off + 16);
            bits = u16le(&data, off + 22);
        } else if id == b"data" {
            data_bytes = size as u32;
        }
        off += 8 + size + (size % 2);
    }
    let secs = if byte_rate > 0 {
        data_bytes as f64 / byte_rate as f64
    } else {
        0.0
    };
    println!("{path}:");
    println!("  kanal        : {channels}");
    println!("  sample rate  : {sample_rate} Hz");
    println!("  bits/sample  : {bits}");
    println!("  durasi       : {secs:.2} detik");
    println!("  ukuran data  : {data_bytes} byte");
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("wav-tool — buat & periksa file WAV");
        println!("  wav-tool gen --freq <Hz> --secs <detik> --out <file.wav> [--wave sine|square|sawtooth] [--volume 0..1]");
        println!("  wav-tool melody --out <file.wav>");
        println!("  wav-tool info <file.wav>");
        return;
    }
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("gen");
    match cmd {
        "gen" => {
            let freq: f64 = flag_value(&a, "--freq").and_then(|v| v.parse().ok()).unwrap_or(440.0);
            let secs: f64 = flag_value(&a, "--secs").and_then(|v| v.parse().ok()).unwrap_or(1.0);
            let wave = flag_value(&a, "--wave").unwrap_or_else(|| "sine".into());
            let volume: f64 = flag_value(&a, "--volume")
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(0.5)
                .clamp(0.0, 1.0);
            let out = flag_value(&a, "--out").unwrap_or_else(|| "nada.wav".into());
            let samples = make_tone(freq, secs, &wave, volume);
            match write_wav(&out, &samples) {
                Ok(()) => println!("Ditulis {out}: {freq} Hz, {secs} detik, gelombang {wave} ({} sampel).", samples.len()),
                Err(e) => println!("Gagal menulis WAV: {e}"),
            }
        }
        "melody" => {
            let out = flag_value(&a, "--out").unwrap_or_else(|| "melodi.wav".into());
            // C E G C' G E C — nada sine dengan amplop menurun per nada
            let notes: [(f64, f64); 7] = [
                (261.63, 0.30),
                (329.63, 0.30),
                (392.00, 0.30),
                (523.25, 0.45),
                (392.00, 0.30),
                (329.63, 0.30),
                (261.63, 0.60),
            ];
            let mut samples: Vec<i16> = Vec::new();
            for (freq, dur) in notes {
                let n = (dur * SAMPLE_RATE as f64) as usize;
                for i in 0..n {
                    let t = i as f64 / SAMPLE_RATE as f64;
                    let envelope = 1.0 - 0.5 * (i as f64 / n.max(1) as f64);
                    samples.push((wave_sample("sine", freq, t) * envelope * 0.5 * 32767.0) as i16);
                }
            }
            match write_wav(&out, &samples) {
                Ok(()) => println!("Melodi ditulis ke {out} ({} sampel).", samples.len()),
                Err(e) => println!("Gagal menulis WAV: {e}"),
            }
        }
        "info" => {
            let Some(path) = a.get(1).filter(|w| !w.starts_with('-')) else {
                println!("Contoh: wav-tool info nada.wav");
                return;
            };
            info(path);
        }
        _ => println!("Perintah tak dikenal: '{cmd}' (pakai gen/melody/info)"),
    }
}
