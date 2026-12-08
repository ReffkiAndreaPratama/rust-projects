//! System Monitor v2 — snapshot CPU, RAM, dan proses terberat.
//! Lintas platform via crate `sysinfo` (Windows/Linux/macOS).
//! Contoh: system-monitor
//!         system-monitor --top 20 --loop 5 --interval 2

use std::thread::sleep;
use std::time::Duration;
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, ProcessRefreshKind, RefreshKind, System};
use tools_shared::{args, bar, flag_value, format_size};

fn snapshot(sys: &mut System, top: usize) {
    sys.refresh_memory();
    sys.refresh_cpu();
    sys.refresh_processes();

    let total = sys.total_memory();
    let used = sys.used_memory();
    let load = if total > 0 {
        used as f64 / total as f64 * 100.0
    } else {
        0.0
    };
    println!("=== System Monitor ===");
    println!(
        "CPU total : {:.1}%",
        sys.global_cpu_info().cpu_usage()
    );
    println!(
        "RAM       : {} / {} terpakai ({:.0}%)  {}",
        format_size(used),
        format_size(total),
        load,
        bar(load, 100.0, 30)
    );

    let mut procs: Vec<(String, u32, u64, f32)> = sys
        .processes()
        .iter()
        .map(|(pid, p)| (p.name().to_string(), pid.as_u32(), p.memory(), p.cpu_usage()))
        .collect();
    procs.sort_by_key(|(_, _, mem, _)| std::cmp::Reverse(*mem));
    println!("\n{} proses teratas (menurut memori):", top.min(procs.len()));
    for (name, pid, mem, cpu) in procs.iter().take(top) {
        println!(
            "  {:<32} pid {:<8} {:>10}  cpu {:.1}%",
            name,
            pid,
            format_size(*mem),
            cpu
        );
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("system-monitor [--top N] [--loop N] [--interval detik] — CPU/RAM/proses (sysinfo)");
        println!("Contoh: system-monitor --top 10 --loop 3 --interval 2");
        return;
    }
    let top: usize = flag_value(&a, "--top")
        .and_then(|v| v.parse().ok())
        .unwrap_or(15);
    let loops: usize = flag_value(&a, "--loop")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let interval: u64 = flag_value(&a, "--interval")
        .and_then(|v| v.parse().ok())
        .unwrap_or(2);

    let mut sys = System::new_with_specifics(
        RefreshKind::new()
            .with_memory(MemoryRefreshKind::everything())
            .with_cpu(CpuRefreshKind::everything())
            .with_processes(ProcessRefreshKind::everything()),
    );

    for i in 0..loops {
        if i > 0 {
            print!("\x1b[2J\x1b[H");
            sleep(Duration::from_secs(interval));
        }
        snapshot(&mut sys, top);
    }
}
