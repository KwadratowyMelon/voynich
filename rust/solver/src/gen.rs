//! Port of analysis/generator.py: copy-and-mutate (self-citation) generator with edits learned from Voynich B.
use crate::*;
use std::collections::HashMap;

type Op = (u8, u8, u8); // kind (s/i/d), context-or-old, new-or-deleted

fn edit_op(a: &[u8], b: &[u8]) -> Op {
    if a.len() == b.len() {
        let i = (0..a.len()).find(|&i| a[i] != b[i]).unwrap();
        return (b's', a[i], b[i]);
    }
    if b.len() == a.len() + 1 {
        let i = (0..a.len()).find(|&i| a[i] != b[i]).unwrap_or(a.len());
        return (b'i', if i > 0 { b[i - 1] } else { b'^' }, b[i]);
    }
    let i = (0..b.len()).find(|&i| a[i] != b[i]).unwrap_or(b.len());
    (b'd', if i > 0 { a[i - 1] } else { b'^' }, a[i])
}

fn pairs(w: &[u8]) -> impl Iterator<Item = (u8, u8)> + '_ {
    std::iter::once(b'^').chain(w.iter().cloned()).zip(w.iter().cloned().chain(std::iter::once(b'$')))
}

pub struct Gen { ops: Vec<Op>, opw: Vec<f64>, big: HashMap<(u8, u8), usize>, uni: HashMap<u8, usize>, pub lens: Vec<usize> }

impl Gen {
    /// learn edit operations and the glyph-bigram word model from Voynich B lines
    pub fn new(blines: &[Vec<String>]) -> Gen {
        let b: Vec<&[u8]> = blines.iter().flatten().map(|w| w.as_bytes()).collect();
        let mut ops: Vec<Op> = Vec::new(); let mut opw: Vec<f64> = Vec::new();
        let mut idx: HashMap<Op, usize> = HashMap::new();
        for (i, w) in b.iter().enumerate() {
            for p in &b[i.saturating_sub(10)..i] {
                if p != w && p.len().min(w.len()) >= 3 && lev(std::str::from_utf8(p).unwrap(), std::str::from_utf8(w).unwrap()) == 1 {
                    let op = edit_op(p, w);
                    let k = *idx.entry(op).or_insert_with(|| { ops.push(op); opw.push(0.0); ops.len() - 1 });
                    opw[k] += 1.0;
                }
            }
        }
        let big = counter(b.iter().flat_map(|w| pairs(w)));
        let mut uni = HashMap::new();
        for (&(a, _), &c) in &big { *uni.entry(a).or_insert(0) += c; }
        Gen { ops, opw, big, uni, lens: blines.iter().map(|l| l.len()).collect() }
    }
    fn valid(&self, w: &[u8]) -> bool {
        (1..=10).contains(&w.len()) && pairs(w).all(|p| *self.big.get(&p).unwrap_or(&0) >= 5)
    }
    fn logp(&self, w: &[u8]) -> f64 {
        pairs(w).map(|p| ((*self.big.get(&p).unwrap_or(&0) as f64 + 0.01) / (*self.uni.get(&p.0).unwrap_or(&0) as f64 + 1.0)).ln()).sum()
    }
    fn mutate_once(&self, w: &[u8], rng: &mut Rng) -> Vec<u8> {
        for _ in 0..20 {
            let (kind, x, y) = self.ops[rng.pick(&self.opw)];
            if kind == b's' && w.contains(&x) {
                let js: Vec<usize> = (0..w.len()).filter(|&k| w[k] == x).collect();
                let j = *rng.choice(&js); let mut v = w.to_vec(); v[j] = y; return v;
            }
            if kind == b'i' {
                let js: Vec<usize> = if x == b'^' { vec![0] } else { (0..w.len()).filter(|&k| w[k] == x).map(|k| k + 1).collect() };
                if !js.is_empty() { let j = *rng.choice(&js); let mut v = w.to_vec(); v.insert(j, y); return v; }
            }
            if kind == b'd' && w.len() > 2 {
                let js: Vec<usize> = (0..w.len()).filter(|&k| w[k] == y && ((x == b'^' && k == 0) || (k > 0 && w[k - 1] == x))).collect();
                if !js.is_empty() { let j = *rng.choice(&js); let mut v = w.to_vec(); v.remove(j); return v; }
            }
        }
        w.to_vec()
    }
    /// one learned edit, accepted Metropolis-style toward Voynich-B word shapes
    pub fn mutate_learned(&self, w: &str, rng: &mut Rng) -> String {
        let w = w.as_bytes();
        for _ in 0..30 {
            let v = self.mutate_once(w, rng);
            if v != w && self.valid(&v) && (rng.unit() + 1e-300).ln() < self.logp(&v) - self.logp(w) { return String::from_utf8(v).unwrap(); }
        }
        String::from_utf8(w.to_vec()).unwrap()
    }
    /// back: previous lines to copy from; p_mut: chance each copied word is mutated (repeatable);
    /// p_run: chance to continue with the source's next word; p_fresh: chance to take a seed word
    pub fn generate(&self, n: usize, back: usize, p_mut: f64, p_run: f64, p_fresh: f64, seed_lines: &[Vec<String>], rng: &mut Rng) -> Vec<Vec<String>> {
        let mut lines = seed_lines.to_vec();
        let seed: Vec<String> = seed_lines.concat();
        let (mut total, mut out) = (0, Vec::new());
        while total < n {
            let l = *rng.choice(&self.lens);
            let src: Vec<String> = lines[lines.len().saturating_sub(back)..].concat();
            let mut new = Vec::new(); let mut k: Option<usize> = None;
            while new.len() < l {
                k = match k { Some(k) if rng.unit() < p_run && k + 1 < src.len() => Some(k + 1), _ => Some(rng.below(src.len())) };
                let mut w = if rng.unit() < p_fresh { rng.choice(&seed).clone() } else { src[k.unwrap()].clone() };
                while rng.unit() < p_mut { w = self.mutate_learned(&w, rng); }
                new.push(w);
            }
            total += l; lines.push(new.clone()); out.push(new);
        }
        out
    }
}

fn corr(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len() as f64;
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let cov: f64 = a.iter().zip(b).map(|(x, y)| (x - ma) * (y - mb)).sum();
    let (va, vb): (f64, f64) = (a.iter().map(|x| (x - ma).powi(2)).sum(), b.iter().map(|y| (y - mb).powi(2)).sum());
    cov / (va * vb).sqrt() // NaN when a vector is constant, like np.corrcoef
}

/// for frequent words shared by two corpora, correlation of their right-neighbour distributions vs random pairs
pub fn context_consistency(a: &[String], b: &[String], top: usize, rng: &mut Rng) -> (f64, f64, usize) {
    let (ca, cb) = (counter(a.iter()), counter(b.iter()));
    let both = most_common(&[a, b].concat());
    let get = |c: &HashMap<&String, usize>, w: &String| *c.get(w).unwrap_or(&0);
    let shared: Vec<String> = both.iter().take(400).filter(|(w, _)| get(&ca, w) >= 15 && get(&cb, w) >= 15).take(top).map(|x| x.0.clone()).collect();
    let vocab: Vec<&String> = both.iter().take(60).map(|x| &x.0).collect();
    let nb = |ws: &[String]| { let mut d: HashMap<(String, String), f64> = HashMap::new(); for p in ws.windows(2) { *d.entry((p[0].clone(), p[1].clone())).or_insert(0.0) += 1.0; } d };
    let (na, nb_) = (nb(a), nb(b));
    let vec = |d: &HashMap<(String, String), f64>, w: &String| {
        let v: Vec<f64> = vocab.iter().map(|x| *d.get(&(w.clone(), (*x).clone())).unwrap_or(&0.0)).collect();
        let s: f64 = v.iter().sum(); let s = if s == 0.0 { 1.0 } else { s };
        v.into_iter().map(|x| x / s).collect::<Vec<f64>>()
    };
    let nanmean = |v: Vec<f64>| { let k: Vec<f64> = v.into_iter().filter(|x| !x.is_nan()).collect(); if k.is_empty() { f64::NAN } else { k.iter().sum::<f64>() / k.len() as f64 } };
    let same = nanmean(shared.iter().map(|w| corr(&vec(&na, w), &vec(&nb_, w))).collect());
    let diff = nanmean(shared.iter().map(|w| { let r = rng.choice(&shared).clone(); corr(&vec(&na, w), &vec(&nb_, &r)) }).collect());
    (same, diff, shared.len())
}

pub fn word_order_gap(ws: &[String], rng: &mut Rng) -> f64 {
    let h = ws.len() / 2;
    let (s, d, _) = context_consistency(&ws[..h], &ws[h..], 150, rng);
    s - d
}

/// the statistics the generator is fitted on
pub fn stats(ws: &[String], rng: &mut Rng) -> Vec<(&'static str, f64)> {
    let (_, _, h2) = char_entropies(ws);
    let l: Vec<f64> = ws.iter().map(|w| w.len() as f64).collect();
    let n = l.len() as f64; let m = l.iter().sum::<f64>() / n;
    let (ex, nr) = near_repeat(ws, 10);
    vec![("h2", h2), ("wlen", m), ("wsd", (l.iter().map(|x| (x - m).powi(2)).sum::<f64>() / n).sqrt()),
         ("ttr", counter(ws.iter()).len() as f64 / n), ("zipf", zipf_slope(ws)), ("near", nr), ("rep", ex),
         ("topic", topic_info(ws, 64, 10, 10, rng)), ("gap", word_order_gap(ws, rng))]
}

/// Voynich B paragraph lines (non-empty), as generator.py builds them
pub fn b_lines(pages: &[Page]) -> Vec<Vec<String>> {
    pages.iter().filter(|p| p.v.get(&'L') == Some(&'B')).flat_map(|p| p.lines.iter()).filter(|l| l.kind == 'P')
        .map(|l| l.words.iter().flatten().cloned().collect::<Vec<_>>()).filter(|l| !l.is_empty()).collect()
}
