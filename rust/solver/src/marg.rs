//! Complete-model scoring shared by Rounds 57 and 58: the 4-gram letter model laid out for quick lookups, each sign's
//! share of its letter, and the key search (annealing on any score, then a greedy polish).
use crate::{dec::Lm, letters::K, Rng};

/// P(new | x, b, c) with the oldest letter x last in memory: p[at(b, c, new)][x]; q is the same without x
pub struct Lm4 { pub p: Vec<[f32; K]>, pub q: Vec<f32> }
#[inline] pub fn at(b: usize, c: usize, new: usize) -> usize { (b * K + c) * K + new }
impl Lm4 {
    pub fn new(lm: &Lm) -> Lm4 {
        let n = K * K * K; let p: Vec<[f32; K]> = (0..n).map(|i| std::array::from_fn(|x| lm.l[x * n + i].exp2() as f32)).collect();
        let q = p.iter().map(|r| r.iter().zip(&lm.p1).map(|(a, b)| a * *b as f32).sum()).collect(); Lm4 { p, q }
    }
}
/// share of its letter's signs that each sign takes, each class of sign apart
pub fn emission(cnt: &[f64], class: &[u8], key: &[u8]) -> Vec<f64> {
    let mut s = vec![0.0; 3 * K]; for (i, &k) in key.iter().enumerate() { s[class[i] as usize * K + k as usize] += cnt[i]; }
    key.iter().enumerate().map(|(i, &k)| cnt[i] / s[class[i] as usize * K + k as usize].max(1.0)).collect()
}
/// first key: the signs of each class dealt to letters by frequency, several signs to a common letter
pub fn start(cnt: &[f64], class: &[u8], p1: &[f64], rng: &mut Rng) -> Vec<u8> {
    let mut key = vec![0u8; cnt.len()];
    for cl in 0..3 {
        let mut s: Vec<usize> = (0..key.len()).filter(|&i| class[i] == cl).collect(); s.sort_by(|&a, &b| cnt[b].total_cmp(&cnt[a]));
        let n: f64 = s.iter().map(|&i| cnt[i]).sum(); let mut room: Vec<f64> = p1.iter().map(|p| p * n * (0.7 + 0.6 * rng.unit())).collect();
        for i in s { let l = (0..K).max_by(|&a, &b| room[a].total_cmp(&room[b])).unwrap(); key[i] = l as u8; room[l] -= cnt[i]; }
    }
    key
}
/// annealing on `f`: change one sign's letter, or swap the letters of two signs of a class
pub fn anneal(class: &[u8], p1: &[f64], mut key: Vec<u8>, steps: usize, t0: f64, rng: &mut Rng, f: &dyn Fn(&[u8]) -> f64) -> (f64, Vec<u8>) {
    let nu = key.len(); let mut s = f(&key); let mut best = (s, key.clone());
    for step in 0..steps {
        let temp = t0 * (1.0f64 / t0).powf(step as f64 / steps as f64);
        let (i, old) = (rng.below(nu), key.clone());
        if rng.unit() < 0.5 { key[i] = rng.pick(p1) as u8; } else { let j = rng.below(nu); if class[j] != class[i] { continue; } key.swap(i, j); }
        if key == old { continue; }
        let n = f(&key);
        if n >= s || rng.unit() < ((n - s) / temp).exp() { s = n; if s > best.0 { best = (s, key.clone()); } } else { key = old; }
    }
    best
}
/// best letter for each free sign in turn, then the best swap of two free signs of a class, until a sweep gains < 1 bit
pub fn polish(class: &[u8], free: &[bool], mut best: (f64, Vec<u8>), f: &dyn Fn(&[u8]) -> f64) -> (f64, Vec<u8>) {
    let nu = best.1.len();
    loop {
        let before = best.0;
        for i in (0..nu).filter(|&i| free[i]) { for l in 0..K as u8 { let mut k = best.1.clone(); if k[i] == l { continue; } k[i] = l; let n = f(&k); if n > best.0 + 1e-6 { best = (n, k); } } }
        for i in (0..nu).filter(|&i| free[i]) { for j in (0..i).filter(|&j| free[j]) { if class[i] == class[j] && best.1[i] != best.1[j] { let mut k = best.1.clone(); k.swap(i, j); let n = f(&k); if n > best.0 + 1e-6 { best = (n, k); } } } }
        if best.0 < before + 1.0 { return best; }
    }
}
