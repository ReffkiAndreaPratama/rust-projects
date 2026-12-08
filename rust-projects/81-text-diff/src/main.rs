//! Text Diff — bandingkan dua file teks baris demi baris (algoritma LCS).
//! Contoh: text-diff lama.txt baru.txt
//!         text-diff lama.txt baru.txt --ignore-space

use std::fs;
use tools_shared::{args, has_flag};

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("text-diff <file1> <file2> [--ignore-space] — diff baris: ' ' sama, '-' terhapus, '+' ditambah");
        return;
    }
    let files: Vec<String> = a
        .iter()
        .filter(|w| !w.starts_with('-'))
        .cloned()
        .collect();
    let (Some(f1), Some(f2)) = (files.first(), files.get(1)) else {
        println!("Contoh: text-diff lama.txt baru.txt");
        return;
    };
    let (Ok(t1), Ok(t2)) = (fs::read_to_string(f1), fs::read_to_string(f2)) else {
        println!("Gagal membaca salah satu file.");
        return;
    };
    let ignore_space = has_flag(&a, "--ignore-space");
    let key = |s: &str| -> String {
        if ignore_space {
            s.split_whitespace().collect::<Vec<_>>().join(" ")
        } else {
            s.to_string()
        }
    };
    let l1: Vec<&str> = t1.lines().collect();
    let l2: Vec<&str> = t2.lines().collect();
    if l1.len() * l2.len() > 4_000_000 {
        println!("Terlalu besar untuk diff LCS di memori ({}x{} baris).", l1.len(), l2.len());
        return;
    }

    // dp[i][j] = LCS dari suffix l1[i..], l2[j..]
    let (m, n) = (l1.len(), l2.len());
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for i in (0..m).rev() {
        for j in (0..n).rev() {
            dp[i][j] = if key(l1[i]) == key(l2[j]) {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }

    let (mut same, mut added, mut removed) = (0usize, 0usize, 0usize);
    let (mut i, mut j) = (0usize, 0usize);
    while i < m && j < n {
        if key(l1[i]) == key(l2[j]) {
            println!("  {}", l1[i]);
            same += 1;
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            println!("- {}", l1[i]);
            removed += 1;
            i += 1;
        } else {
            println!("+ {}", l2[j]);
            added += 1;
            j += 1;
        }
    }
    while i < m {
        println!("- {}", l1[i]);
        removed += 1;
        i += 1;
    }
    while j < n {
        println!("+ {}", l2[j]);
        added += 1;
        j += 1;
    }
    println!("\nRingkasan: {same} tetap, {removed} dihapus, {added} ditambah.");
    if removed == 0 && added == 0 {
        println!("File identik.");
    }
}
