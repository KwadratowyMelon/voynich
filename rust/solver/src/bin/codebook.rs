//! Port of codebook.py `solve`: heat-bath annealing over a word table (cipher word -> plaintext word),
//! scored by a word-bigram LM minus a word-frequency penalty.
//! Usage: codebook <in.bin> <out.bin>
//! in.bin (little-endian): i64 n, kc, m, sweeps, restarts, seed; f64 lam;
//!                         i64 C[n]; f64 LM[(m+1)^2] (row-major, LM[prev][next]); f64 p[m+1]
//! out.bin: i64 key[kc+1], then f64 best objective
use solver::{cb::solve, Rng};
use std::{env, fs};

fn main() {
    let a: Vec<String> = env::args().collect();
    let buf = fs::read(&a[1]).expect("read input");
    let rd = |o: usize| <[u8; 8]>::try_from(&buf[o..o + 8]).unwrap();
    let h: Vec<i64> = (0..6).map(|i| i64::from_le_bytes(rd(8 * i))).collect();
    let (n, kc, m, sweeps, restarts) = (h[0] as usize, h[1] as usize, h[2] as usize, h[3] as usize, h[4] as usize);
    let mut rng = Rng(h[5] as u64);
    let lam = f64::from_le_bytes(rd(48));
    let mut off = 56;
    let c: Vec<usize> = (0..n).map(|i| i64::from_le_bytes(rd(off + 8 * i)) as usize).collect(); off += 8 * n;
    let mm = m + 1;
    let lm: Vec<f64> = (0..mm * mm).map(|i| f64::from_le_bytes(rd(off + 8 * i))).collect(); off += 8 * mm * mm;
    let p: Vec<f64> = (0..mm).map(|i| f64::from_le_bytes(rd(off + 8 * i))).collect();
    let best = solve(&c, &lm, &p, kc, m, sweeps, restarts, lam, None, &mut rng);
    let mut out: Vec<u8> = best.0.iter().flat_map(|&k| (k as i64).to_le_bytes()).collect();
    out.extend(best.1.to_le_bytes());
    fs::write(&a[2], out).expect("write output");
}
