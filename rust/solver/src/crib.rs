//! Crib search shared by Rounds 54 and 56: given cipher words and the names they might spell, find the key (every sign
//! stands for one letter, several signs may share a letter) that spells the most names at once.
use crate::Rng;
use std::sync::atomic::{AtomicUsize, Ordering};

pub type Pair = (Vec<u16>, Vec<u8>); // cipher signs, letters they must stand for
pub const FREE: u8 = 255;
/// (letters right) - 2 x (letters wrong) of the best crib on one page, never below 0
pub fn page_score(ps: &[Pair], key: &[u8]) -> i32 {
    ps.iter().map(|(u, l)| { let m = u.iter().zip(l).filter(|(u, l)| key[**u as usize] == **l).count() as i32; m - 2 * (l.len() as i32 - m) }).max().unwrap_or(0).max(0)
}
/// best key found for one dealing of names to pages: annealing whose moves change one sign or force one whole crib
pub fn search(ps: &[&Vec<Pair>], nu: usize, restarts: usize, steps: usize, rng: &mut Rng) -> (i32, Vec<u8>) {
    let all: Vec<(usize, usize)> = ps.iter().enumerate().flat_map(|(i, p)| (0..p.len()).map(move |j| (i, j))).collect();
    if all.is_empty() { return (0, vec![FREE; nu]); }
    let (mut best, mut bk) = (0, vec![FREE; nu]);
    for _ in 0..restarts {
        let mut key = vec![FREE; nu]; let mut s = 0;
        for step in 0..steps {
            let t = 4.0 * (0.1f64 / 4.0).powf(step as f64 / steps as f64);
            let (i, j) = all[rng.below(all.len())]; let (u, l) = &ps[i][j];
            let mut nk = key.clone();
            if rng.unit() < 0.5 { for (a, b) in u.iter().zip(l) { nk[*a as usize] = *b; } } else { let k = rng.below(u.len()); nk[u[k] as usize] = l[k]; }
            if nk == key { continue; }
            let n: i32 = ps.iter().map(|p| page_score(p, &nk)).sum();
            if n >= s || rng.unit() < ((n - s) as f64 / t).exp() { key = nk; s = n; if s > best { best = s; bk = key.clone(); } }
        }
    }
    (best, bk)
}
/// run jobs 0..n on three threads, results in order
pub fn par<T: Send, F: Fn(usize) -> T + Sync>(n: usize, f: F) -> Vec<T> {
    let next = AtomicUsize::new(0); let out = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| for _ in 0..3 { s.spawn(|| loop { let i = next.fetch_add(1, Ordering::Relaxed); if i >= n { break; } let r = f(i); out.lock().unwrap().push((i, r)); }); });
    let mut v = out.into_inner().unwrap(); v.sort_by_key(|x| x.0); v.into_iter().map(|x| x.1).collect()
}
