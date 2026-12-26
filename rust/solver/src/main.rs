//! Port of decipher.py `solve`: homophonic substitution by simulated annealing,
//! KL letter-frequency penalty, polish, letter swaps, iterated local search.
//! Usage: solver <in.bin> <out.bin>
//! in.bin (little-endian): i64 n, T, iters, restarts, seed, ils; f64 lambda, tstart;
//!                         i64 U[n]; f64 L[26^4]; f64 p1[26]
//! out.bin: i64 key[T], then f64 best score
use std::{env, fs};
use solver::{letters::{solve, S, K}, Rng};
fn main() {
    let a: Vec<String> = env::args().collect();
    let buf = fs::read(&a[1]).expect("read input");
    let mut off = 0;
    let mut i64n = || { let v = i64::from_le_bytes(buf[off..off + 8].try_into().unwrap()); off += 8; v };
    let (n, _t, iters, restarts, seed, ils) = (i64n() as usize, i64n(), i64n() as usize, i64n() as usize, i64n() as u64, i64n() as usize);
    let f = |o: usize| f64::from_le_bytes(buf[o..o + 8].try_into().unwrap());
    let (lambda, tstart) = (f(off), f(off + 8)); off += 16;
    let u: Vec<usize> = (0..n).map(|i| i64::from_le_bytes(buf[off + 8 * i..off + 8 * i + 8].try_into().unwrap()) as usize).collect();
    off += 8 * n;
    let l: Vec<f64> = (0..K.pow(4)).map(|i| f(off + 8 * i)).collect(); off += 8 * K.pow(4);
    let p1: Vec<f64> = (0..K).map(|i| f(off + 8 * i)).collect();
    let s = S { l: &l, p1: &p1, n, lambda };
    let mut rng = Rng(seed);
    let (key, score) = solve(&u, &s, iters, restarts, ils, tstart, &mut rng);
    let mut out: Vec<u8> = key.iter().flat_map(|&k| (k as i64).to_le_bytes()).collect();
    out.extend(score.to_le_bytes());
    fs::write(&a[2], out).expect("write output");
}
