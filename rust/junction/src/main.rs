//! Round 18: fit the copy-and-change generator with a word-junction habit (Round 17) to Voynich B.
//! Every property is fitted EXCEPT the word-order gap, which is held out as the test: if the fitted
//! generator also lands on Voynich's gap, the junction habit explains Voynich word order without meaning.
//! Port of analysis/generator.py + junction.py (generator, learned edits, vms.py metrics).
//! Usage: junction <B_lines.txt> <out_prefix> [random_configs=400] [threads=3] [grammar|edgegrammar|-] [tight|tight1|tightq]
//! B_lines.txt: one Voynich B paragraph line per row, words separated by spaces.
//! Writes <out_prefix>_junction.txt and <out_prefix>_nojunction.txt: text of the best fit with and without the habit.
//! Second mode, junction-preserving shuffle: junction shuffle <out_prefix> <lines.txt>...
//!   permutes words only among words with the same line position and the same first k and last k glyphs (k = 1, 2),
//!   so every glyph junction and line-edge habit stays exactly as it was, but which word follows which is scrambled.
//! Fourth mode (Round 22): junction endings <data_dir> <generator_dir> [models=latin,italian,german]  decipher the grammar layer: map each text's
//!   word-ending classes one-to-one onto Latin / Italian / German ending classes so adjacent endings follow that
//!   language's pair statistics; fitted on even 25-line blocks, scored on odd ones, with relabeled-language controls.
//! Third mode: junction pairs <lines.txt>...  which adjacent word pairs carry the word-level order that the
//!   edge-keeping shuffle (1+1 glyphs, 25-line blocks) destroys: reduplications, one-edit neighbours, or other pairs,
//!   and whether the other pairs cluster in a few places (copying) or recur all over the text (grammar-like).
use std::collections::HashMap;
use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};
use std::{env, fs, thread};

const N: usize = 20000;
const ENDS: [&[u8]; 14] = [b"aiin", b"ain", b"ar", b"al", b"am", b"or", b"ol", b"om", b"edy", b"eedy", b"ey", b"eey", b"dy", b"y"];
const NAMES: [&str; 13] = ["h2", "wlen", "wsd", "ttr", "zipf", "near", "rep", "topic", "j_in", "j_acr", "p-1st", "-am", "GAP*"];
const SCALE: [f64; 12] = [0.15, 0.3, 0.2, 0.03, 0.1, 0.03, 0.02, 0.05, 0.03, 0.02, 0.02, 0.02];
type W = Vec<u8>;
type Stats = [f64; 13];

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { // splitmix64
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, m: usize) -> usize { (self.next() % m as u64) as usize }
    fn unit(&mut self) -> f64 { ((self.next() >> 11) as f64 + 0.5) / (1u64 << 53) as f64 }
    fn shuffle<T>(&mut self, v: &mut [T]) { for i in (1..v.len()).rev() { let j = self.below(i + 1); v.swap(i, j); } }
    fn weighted(&mut self, w: &[f64]) -> usize {
        let mut x = self.unit() * w.iter().sum::<f64>();
        for (i, &v) in w.iter().enumerate() { if x < v { return i; } x -= v; }
        w.len() - 1
    }
}

fn ix(a: u8, b: u8) -> usize { (a as usize) << 8 | b as usize }
/// glyph pairs of ^w$ (word start and end included)
fn bigrams(w: &[u8]) -> impl Iterator<Item = (u8, u8)> + '_ {
    std::iter::once(b'^').chain(w.iter().copied()).zip(w.iter().copied().chain(std::iter::once(b'$')))
}
fn ending(w: &[u8]) -> usize {
    (0..ENDS.len()).filter(|&i| w.ends_with(ENDS[i])).max_by_key(|&i| ENDS[i].len()).unwrap_or(ENDS.len())
}
fn lev(a: &[u8], b: &[u8]) -> usize {
    if a.len().abs_diff(b.len()) > 1 { return 2; }
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, &ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, &cb) in b.iter().enumerate() {
            cur.push((prev[j + 1] + 1).min(cur[j] + 1).min(prev[j] + (ca != cb) as usize));
        }
        prev = cur;
    }
    prev[b.len()]
}
/// the single edit turning a into b: (0 sub old new | 1 ins left-context new | 2 del left-context old)
fn edit_op(a: &[u8], b: &[u8]) -> (u8, u8, u8) {
    if a.len() == b.len() {
        let i = (0..a.len()).find(|&i| a[i] != b[i]).unwrap(); (0, a[i], b[i])
    } else if b.len() == a.len() + 1 {
        let i = (0..a.len()).find(|&i| a[i] != b[i]).unwrap_or(a.len()); (1, if i > 0 { b[i - 1] } else { b'^' }, b[i])
    } else {
        let i = (0..b.len()).find(|&i| a[i] != b[i]).unwrap_or(b.len()); (2, if i > 0 { a[i - 1] } else { b'^' }, a[i])
    }
}

/// everything learned from Voynich B: edit operations, glyph-pair grammar, junction / line-start / line-end ratios
struct Model { ops: Vec<(u8, u8, u8)>, cum: Vec<f64>, big: Vec<u32>, uni: Vec<u32>, j: Vec<f64>, s: Vec<f64>, e: Vec<f64>, seed: Vec<Vec<W>>, lens: Vec<usize>,
                stock: std::collections::HashSet<W> }
/// a word's stem: the word minus its ending from ENDS (the whole word when none matches)
fn stem(w: &[u8]) -> &[u8] { let e = ending(w); if e < ENDS.len() { &w[..w.len() - ENDS[e].len()] } else { w } }
impl Model {
    fn new(lines: &[Vec<W>], stock_min: usize) -> Model {
        let b: Vec<&W> = lines.iter().flatten().collect();
        let mut opc: HashMap<(u8, u8, u8), u32> = HashMap::new();
        for i in 0..b.len() {
            for p in &b[i.saturating_sub(10)..i] {
                if *p != b[i] && p.len().min(b[i].len()) >= 3 && lev(p, b[i]) == 1 { *opc.entry(edit_op(p, b[i])).or_insert(0) += 1; }
            }
        }
        let mut opc: Vec<_> = opc.into_iter().collect();
        opc.sort();
        let mut acc = 0.0;
        let cum = opc.iter().map(|(_, c)| { acc += *c as f64; acc }).collect();
        let (mut big, mut uni) = (vec![0u32; 65536], vec![0u32; 256]);
        for w in &b { for (x, y) in bigrams(w) { big[ix(x, y)] += 1; uni[x as usize] += 1; } }
        let (mut pc, mut lc, mut fc, mut np) = (vec![0f64; 65536], vec![0f64; 256], vec![0f64; 256], 0.0);
        for l in lines {
            for p in l.windows(2) {
                let (x, y) = (*p[0].last().unwrap(), p[1][0]);
                pc[ix(x, y)] += 1.0; lc[x as usize] += 1.0; fc[y as usize] += 1.0; np += 1.0;
            }
        }
        let j = (0..65536).map(|i| (pc[i] + 0.5) * np / ((lc[i >> 8] + 1.0) * (fc[i & 255] + 1.0))).collect();
        let (nl, nw) = (lines.len() as f64, b.len() as f64);
        let (mut fl, mut fa) = (vec![0f64; 256], vec![0f64; 256]);
        let (mut el, mut ea) = (vec![0f64; ENDS.len() + 1], vec![0f64; ENDS.len() + 1]);
        for l in lines.iter().filter(|l| l.len() >= 2) { fl[l[0][0] as usize] += 1.0; el[ending(l.last().unwrap())] += 1.0; }
        for w in &b { fa[w[0] as usize] += 1.0; ea[ending(w)] += 1.0; }
        let s = (0..256).map(|y| (fl[y] / nl + 1e-4) / (fa[y] / nw + 1e-4)).collect();
        let e = (0..=ENDS.len()).map(|i| (el[i] / nl + 1e-4) / (ea[i] / nw + 1e-4)).collect();
        // Round 39 stock: stems used at least stock_min times in Voynich B
        let mut sc: HashMap<&[u8], usize> = HashMap::new();
        for w in &b { *sc.entry(stem(w)).or_insert(0) += 1; }
        let stock = sc.into_iter().filter(|x| x.1 >= stock_min).map(|x| x.0.to_vec()).collect();
        Model { ops: opc.into_iter().map(|(k, _)| k).collect(), cum, big, uni, j, s, e,
                seed: lines[..40].to_vec(), lens: lines.iter().map(|l| l.len()).collect(), stock }
    }
    fn valid(&self, w: &[u8]) -> bool { (1..=10).contains(&w.len()) && bigrams(w).all(|(x, y)| self.big[ix(x, y)] >= 5) }
    fn logp(&self, w: &[u8]) -> f64 {
        bigrams(w).map(|(x, y)| ((self.big[ix(x, y)] as f64 + 0.01) / (self.uni[x as usize] as f64 + 1.0)).ln()).sum()
    }
    fn mutate_once(&self, w: &[u8], rng: &mut Rng) -> W {
        let tot = *self.cum.last().unwrap();
        for _ in 0..20 {
            let x0 = rng.unit() * tot;
            let (kind, x, y) = self.ops[self.cum.partition_point(|&c| c <= x0).min(self.ops.len() - 1)];
            let js: Vec<usize> = match kind {
                0 => (0..w.len()).filter(|&k| w[k] == x).collect(),
                1 => if x == b'^' { vec![0] } else { (0..w.len()).filter(|&k| w[k] == x).map(|k| k + 1).collect() },
                _ => if w.len() > 2 { (0..w.len()).filter(|&k| w[k] == y && ((x == b'^' && k == 0) || (k > 0 && w[k - 1] == x))).collect() } else { vec![] },
            };
            if js.is_empty() { continue; }
            let j = js[rng.below(js.len())];
            let mut v = w.to_vec();
            match kind { 0 => v[j] = y, 1 => v.insert(j, y), _ => { v.remove(j); } }
            return v;
        }
        w.to_vec()
    }
    /// one learned edit, accepted Metropolis-style toward Voynich-B word shapes; with tight, only if the new word's
    /// stem is in Voynich B's stock (Round 39), or else with probability p_new (Round 40)
    fn mutate(&self, w: &[u8], tight: bool, p_new: f64, rng: &mut Rng) -> W {
        let lw = self.logp(w);
        for _ in 0..30 {
            let v = self.mutate_once(w, rng);
            if v.as_slice() != w && self.valid(&v) && (!tight || self.stock.contains(stem(&v)) || (p_new > 0.0 && rng.unit() < p_new)) && (rng.unit() + 1e-300).ln() < self.logp(&v) - lw { return v; }
        }
        w.to_vec()
    }
}

/// beta: junction habit strength; gamma: line-edge habit strength; back: lines copied from; c: candidates per word
#[derive(Clone, Copy, Debug)]
/// ncls > 0: a fixed random 'grammar' over ncls word classes (class = hash of the word, or with ecls of its first glyph
/// and ending, so classes show in the spelling), pair weight exp(delta * z)
struct P { beta: f64, gamma: f64, back: usize, p_mut: f64, p_run: f64, p_fresh: f64, c: usize, p_am: f64, ncls: usize, delta: f64, ecls: bool, tight: bool, p_new: f64 }

fn generate(m: &Model, p: &P, rng: &mut Rng) -> Vec<Vec<W>> {
    let seed: Vec<W> = m.seed.iter().flatten().cloned().collect();
    let mut all = seed.clone();
    let mut starts = Vec::new();
    let mut o = 0;
    for l in &m.seed { starts.push(o); o += l.len(); }
    let (mut out, mut total) = (Vec::new(), 0);
    let (salt, gm): (u64, Vec<f64>) = if p.ncls > 0 {
        (rng.next(), (0..p.ncls * p.ncls).map(|_| (p.delta * 2.0 * (rng.unit() + rng.unit() + rng.unit() - 1.5)).exp()).collect())
    } else { (0, Vec::new()) };
    let cls = |w: &[u8]| (if p.ecls { vec![w[0], ending(w) as u8] } else { w.to_vec() }).iter().fold(salt ^ 0xcbf29ce484222325, |h, &b| (h ^ b as u64).wrapping_mul(0x100000001b3)) as usize % p.ncls;
    while total < N {
        let l = m.lens[rng.below(m.lens.len())];
        let from = starts[starts.len().saturating_sub(p.back)];
        let src = all.len() - from;
        let mut new: Vec<W> = Vec::with_capacity(l);
        let mut k: Option<usize> = None;
        while new.len() < l {
            let mut cands: Vec<(usize, W)> = Vec::with_capacity(p.c);
            for _ in 0..p.c {
                let kk = match k { Some(k) if rng.unit() < p.p_run && k + 1 < src => k + 1, _ => rng.below(src) };
                let mut w = if rng.unit() < p.p_fresh { seed[rng.below(seed.len())].clone() } else { all[from + kk].clone() };
                while rng.unit() < p.p_mut { w = m.mutate(&w, p.tight, p.p_new, rng); }
                cands.push((kk, w));
            }
            let last = new.len() + 1 == l;
            let wts: Vec<f64> = cands.iter().map(|(_, w)| {
                let mut x = new.last().map_or(1.0, |pw: &W| m.j[ix(*pw.last().unwrap(), w[0])].powf(p.beta));
                if new.is_empty() { x *= m.s[w[0] as usize].powf(p.gamma); }
                if last { x *= m.e[ending(w)].powf(p.gamma); }
                if p.ncls > 0 { if let Some(pw) = new.last() { x *= gm[cls(pw) * p.ncls + cls(w)]; } }
                x
            }).collect();
            let (kk, mut w) = cands.swap_remove(rng.weighted(&wts));
            k = Some(kk);
            if last && matches!(ending(&w), 0 | 2 | 3) && rng.unit() < p.p_am {
                let cut = w.len() - ENDS[ending(&w)].len();
                w.truncate(cut); w.extend_from_slice(b"am");
            }
            new.push(w);
        }
        starts.push(all.len()); all.extend(new.iter().cloned()); total += l; out.push(new);
    }
    out
}

// ---------------------------------------------------------------- metrics (as in analysis/vms.py)
fn h(c: impl Iterator<Item = f64>) -> f64 {
    let v: Vec<f64> = c.filter(|&x| x > 0.0).collect();
    let n: f64 = v.iter().sum();
    -v.iter().map(|x| x / n * (x / n).log2()).sum::<f64>()
}
fn mi(ps: &[(u8, u8)]) -> f64 {
    let (mut c, mut a, mut b) = (vec![0f64; 65536], [0f64; 256], [0f64; 256]);
    for &(x, y) in ps { c[ix(x, y)] += 1.0; a[x as usize] += 1.0; b[y as usize] += 1.0; }
    let n = ps.len() as f64;
    (0..65536).filter(|&i| c[i] > 0.0).map(|i| c[i] / n * (c[i] * n / (a[i >> 8] * b[i & 255])).log2()).sum()
}
/// mutual information over a shuffled null, bits
fn excess(ps: &[(u8, u8)], rng: &mut Rng) -> f64 {
    let mut ys: Vec<u8> = ps.iter().map(|p| p.1).collect();
    let mut null = 0.0;
    for _ in 0..20 {
        rng.shuffle(&mut ys);
        null += mi(&ps.iter().zip(&ys).map(|(p, &y)| (p.0, y)).collect::<Vec<_>>());
    }
    mi(ps) - null / 20.0
}
/// Montemurro-Zanette style topic clustering, bits/token
fn topic(ids: &[u32], nv: usize, rng: &mut Rng) -> f64 {
    let (chunks, minc, k) = (64, 10, 10);
    let size = ids.len() / chunks;
    let m = size * chunks;
    let mut cnt = vec![0usize; nv];
    for &w in &ids[..m] { cnt[w as usize] += 1; }
    let keep: Vec<usize> = (0..nv).filter(|&w| cnt[w] >= minc).collect();
    let mut slot = vec![usize::MAX; nv];
    for (i, &w) in keep.iter().enumerate() { slot[w] = i; }
    let ent = |ws: &[u32]| -> Vec<f64> {
        let mut per = vec![vec![0f64; chunks]; keep.len()];
        for (i, &w) in ws.iter().enumerate() { let s = slot[w as usize]; if s != usize::MAX { per[s][i / size] += 1.0; } }
        per.iter().map(|v| h(v.iter().copied())).collect()
    };
    let real = ent(&ids[..m]);
    let mut shuf = vec![0f64; keep.len()];
    let mut s = ids[..m].to_vec();
    for _ in 0..k { rng.shuffle(&mut s); for (a, b) in shuf.iter_mut().zip(ent(&s)) { *a += b / k as f64; } }
    keep.iter().enumerate().map(|(i, &w)| cnt[w] as f64 / m as f64 * (shuf[i] - real[i])).sum()
}
fn corr(x: &[f64], y: &[f64]) -> f64 {
    let n = x.len() as f64;
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for (a, b) in x.iter().zip(y) { sxy += (a - mx) * (b - my); sxx += (a - mx).powi(2); syy += (b - my).powi(2); }
    sxy / (sxx * syy).sqrt()
}
/// word-order gap: for frequent words, do the two halves agree on right-neighbour distributions (same word vs random word)?
fn gap(ids: &[u32], nv: usize, rng: &mut Rng) -> f64 {
    let hh = ids.len() / 2;
    let (a, b) = (&ids[..hh], &ids[hh..]);
    let (mut ca, mut cb) = (vec![0usize; nv], vec![0usize; nv]);
    for &w in a { ca[w as usize] += 1; }
    for &w in b { cb[w as usize] += 1; }
    let mut order: Vec<usize> = (0..nv).collect();
    order.sort_by_key(|&w| std::cmp::Reverse(ca[w] + cb[w])); // stable: ties in first-occurrence order, as Counter.most_common
    let shared: Vec<usize> = order.iter().take(400).copied().filter(|&w| ca[w] >= 15 && cb[w] >= 15).take(150).collect();
    if shared.is_empty() { return f64::NAN; }
    let mut vpos = vec![usize::MAX; nv];
    for (i, &w) in order.iter().take(60).enumerate() { vpos[w] = i; }
    let nb = |ws: &[u32]| -> HashMap<usize, Vec<f64>> {
        let mut d: HashMap<usize, Vec<f64>> = shared.iter().map(|&w| (w, vec![0.0; 60])).collect();
        for p in ws.windows(2) {
            if let Some(v) = d.get_mut(&(p[0] as usize)) { let j = vpos[p[1] as usize]; if j != usize::MAX { v[j] += 1.0; } }
        }
        for v in d.values_mut() { let s: f64 = v.iter().sum(); let s = if s == 0.0 { 1.0 } else { s }; v.iter_mut().for_each(|x| *x /= s); }
        d
    };
    let (na, nbb) = (nb(a), nb(b));
    let mean = |v: Vec<f64>| { let v: Vec<f64> = v.into_iter().filter(|x| x.is_finite()).collect(); v.iter().sum::<f64>() / v.len().max(1) as f64 };
    let same = mean(shared.iter().map(|w| corr(&na[w], &nbb[w])).collect());
    let diff = mean(shared.iter().map(|w| corr(&na[w], &nbb[&shared[rng.below(shared.len())]])).collect());
    same - diff
}

fn stats(lines: &[Vec<W>], rng: &mut Rng) -> Stats {
    let words: Vec<&W> = lines.iter().flatten().take(N).collect();
    let mut idmap: HashMap<&[u8], u32> = HashMap::new();
    let ids: Vec<u32> = words.iter().map(|w| { let n = idmap.len() as u32; *idmap.entry(w.as_slice()).or_insert(n) }).collect();
    let nv = idmap.len();
    let n = words.len() as f64;
    let mut s: Vec<u8> = Vec::new();
    for (i, w) in words.iter().enumerate() { if i > 0 { s.push(b' '); } s.extend_from_slice(w); }
    let (mut u, mut bi) = (vec![0f64; 256], vec![0f64; 65536]);
    for &c in &s { u[c as usize] += 1.0; }
    for p in s.windows(2) { bi[ix(p[0], p[1])] += 1.0; }
    let h2 = h(bi.into_iter()) - h(u.into_iter());
    let wlen = words.iter().map(|w| w.len() as f64).sum::<f64>() / n;
    let wsd = (words.iter().map(|w| (w.len() as f64 - wlen).powi(2)).sum::<f64>() / n).sqrt();
    let mut f = vec![0f64; nv];
    for &i in &ids { f[i as usize] += 1.0; }
    f.sort_by(|a, b| b.partial_cmp(a).unwrap());
    f.truncate(1000);
    let xs: Vec<f64> = (1..=f.len()).map(|r| (r as f64).ln()).collect();
    let ys: Vec<f64> = f.iter().map(|v| v.ln()).collect();
    let (mx, my) = (xs.iter().sum::<f64>() / xs.len() as f64, ys.iter().sum::<f64>() / ys.len() as f64);
    let zipf = xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum::<f64>() / xs.iter().map(|x| (x - mx).powi(2)).sum::<f64>();
    let (mut ex, mut nr) = (0.0, 0.0);
    for i in 0..words.len() {
        let lo = i.saturating_sub(10);
        if ids[lo..i].contains(&ids[i]) { ex += 1.0; } else if words[i].len() >= 3 && words[lo..i].iter().any(|p| lev(p, words[i]) == 1) { nr += 1.0; }
    }
    let tp = topic(&ids, nv, rng);
    let gp = gap(&ids, nv, rng);
    let mut ins: Vec<(u8, u8)> = lines.iter().flat_map(|l| l.windows(2).map(|p| (*p[0].last().unwrap(), p[1][0]))).collect();
    let acr: Vec<(u8, u8)> = lines.windows(2).map(|p| (*p[0].last().unwrap().last().unwrap(), p[1][0][0])).collect();
    rng.shuffle(&mut ins);
    ins.truncate(acr.len());
    let (jin, jacr) = (excess(&ins, rng), excess(&acr, rng));
    let long: Vec<&Vec<W>> = lines.iter().filter(|l| l.len() >= 4).collect();
    let pst = long.iter().filter(|l| l[0][0] == b'p').count() as f64 / long.len() as f64;
    let am = long.iter().filter(|l| l.last().unwrap().ends_with(b"am")).count() as f64 / long.len() as f64;
    [h2, wlen, wsd, nv as f64 / n, zipf, nr / n, ex / n, tp, jin, jacr, pst, am, gp]
}
/// RMS distance in scale units over the fitted properties (the word-order gap is left out)
fn dist(s: &Stats, t: &Stats) -> f64 {
    let d = (SCALE.iter().enumerate().map(|(i, sc)| ((s[i] - t[i]) / sc).powi(2)).sum::<f64>() / SCALE.len() as f64).sqrt();
    if d.is_nan() { f64::INFINITY } else { d }
}

fn run_all(m: &Model, jobs: &[(P, u64)], threads: usize) -> Vec<Stats> {
    let next = AtomicUsize::new(0);
    let res = Mutex::new(vec![[f64::NAN; 13]; jobs.len()]);
    thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= jobs.len() { break; }
                let (p, seed) = jobs[i];
                let mut rng = Rng(seed);
                let text = generate(m, &p, &mut rng);
                let s = stats(&text, &mut rng);
                res.lock().unwrap()[i] = s;
                if (i + 1) % 25 == 0 { eprintln!("  {}/{}", i + 1, jobs.len()); }
            });
        }
    });
    res.into_inner().unwrap()
}

fn row(label: &str, s: &Stats) -> String {
    let mut out = format!("{label:44}");
    for v in s { out += &format!("{v:8.3}"); }
    out
}
fn label(p: &P) -> String {
    let g = if p.ncls > 0 { format!(" K{} d{:.1}{}", p.ncls, p.delta, if p.ecls { "e" } else { "" }) } else { String::new() };
    format!("b{:.1} g{:.2} back{} mut{:.1} run{:.2} fr{:.2} C{} am{:.2}{g}{}", p.beta, p.gamma, p.back, p.p_mut, p.p_run, p.p_fresh, p.c, p.p_am, if p.tight { format!(" tight q{:.2}", p.p_new) } else { String::new() })
}

fn read_lines(path: &str) -> Vec<Vec<W>> {
    fs::read_to_string(path).expect("read lines").lines()
        .map(|l| l.split_whitespace().map(|w| w.as_bytes().to_vec()).collect::<Vec<W>>()).filter(|l| !l.is_empty()).collect()
}
fn write_lines(path: &str, text: &[Vec<W>]) {
    let body: String = text.iter().map(|l| l.iter().map(|w| String::from_utf8_lossy(w)).collect::<Vec<_>>().join(" ") + "\n").collect();
    fs::write(path, body).expect("write text");
}

/// permute words among slots with the same line position (first / middle / last) and the same first k and last k bytes
/// block > 0: only within blocks of that many lines (keeps topic clustering)
fn class_shuffle(lines: &[Vec<W>], k: usize, block: usize, rng: &mut Rng) -> Vec<Vec<W>> {
    let mut groups: HashMap<(usize, u8, W, W), Vec<(usize, usize)>> = HashMap::new();
    for (i, l) in lines.iter().enumerate() {
        for (j, w) in l.iter().enumerate() {
            let pc = if j == 0 { 0 } else if j + 1 == l.len() { 2 } else { 1 };
            let kk = k.min(w.len());
            groups.entry((if block > 0 { i / block } else { 0 }, pc, w[..kk].to_vec(), w[w.len() - kk..].to_vec())).or_default().push((i, j));
        }
    }
    let mut keys: Vec<_> = groups.keys().cloned().collect();
    keys.sort();
    let mut out = lines.to_vec();
    for key in keys {
        let slots = &groups[&key];
        let mut ws: Vec<W> = slots.iter().map(|&(i, j)| lines[i][j].clone()).collect();
        rng.shuffle(&mut ws);
        for (&(i, j), w) in slots.iter().zip(ws) { out[i][j] = w; }
    }
    out
}

fn shuffle_main(a: &[String]) {
    let mut head = format!("{:44}", "");
    for nm in NAMES { head += &format!("{nm:>8}"); }
    println!("{head}  GAP sd (5 shuffles)");
    for path in &a[3..] {
        let lines = read_lines(path);
        let name = std::path::Path::new(path).file_stem().unwrap().to_string_lossy().to_string();
        println!("{}", row(&format!("{name}: original"), &stats(&lines, &mut Rng(1))));
        for (k, block) in [(1usize, 0usize), (2, 0), (1, 25), (2, 25)] {
            let runs: Vec<Stats> = (0..5).map(|s| { let mut r = Rng(100 + s); let t = class_shuffle(&lines, k, block, &mut r); stats(&t, &mut r) }).collect();
            let mut mean = [0f64; 13];
            for s in &runs { for i in 0..13 { mean[i] += s[i] / 5.0; } }
            let sd = (runs.iter().map(|s| (s[12] - mean[12]).powi(2)).sum::<f64>() / 4.0).sqrt();
            println!("{}  {sd:.3}", row(&format!("{name}: keep {k}+{k} glyphs{}", if block > 0 { ", in 25-line blocks" } else { "" }), &mean));
            if k == 1 && block == 25 { write_lines(&format!("{}_{name}_k1.txt", a[2]), &class_shuffle(&lines, 1, 25, &mut Rng(1))); }
        }
    }
}

fn pair_counts(t: &[Vec<W>]) -> HashMap<(W, W), f64> {
    let mut c = HashMap::new();
    for l in t { for p in l.windows(2) { *c.entry((p[0].clone(), p[1].clone())).or_insert(0.0) += 1.0; } }
    c
}
/// observed minus expected adjacent-pair counts, summed over pairs seen more often than expected, by category
/// (0 same word, 1 one-edit neighbour, 2 other); expected = mean of 20 edge-keeping block shuffles
fn excess_by_cat(obs: &HashMap<(W, W), f64>, exp: &HashMap<(W, W), f64>) -> [f64; 3] {
    let mut cat = [0f64; 3];
    for (k, &o) in obs {
        let e = exp.get(k).copied().unwrap_or(0.0);
        if o > e { cat[if k.0 == k.1 { 0 } else if lev(&k.0, &k.1) == 1 { 1 } else { 2 }] += o - e; }
    }
    cat
}
/// sum of o*ln(o/e) over pairs of frequent words (top 200), by category: word-pair information beyond the shuffle
fn g_by_cat(obs: &HashMap<(W, W), f64>, exp: &HashMap<(W, W), f64>, top: &std::collections::HashSet<W>) -> [f64; 3] {
    let mut cat = [0f64; 3];
    for (k, &o) in obs {
        if !top.contains(&k.0) || !top.contains(&k.1) { continue; }
        let e = exp.get(k).copied().unwrap_or(0.0).max(0.025);
        cat[if k.0 == k.1 { 0 } else if lev(&k.0, &k.1) == 1 { 1 } else { 2 }] += o * (o / e).ln();
    }
    cat
}
fn pairs_main(a: &[String]) {
    for path in &a[2..] {
        let lines = read_lines(path);
        let name = std::path::Path::new(path).file_stem().unwrap().to_string_lossy().to_string();
        let obs = pair_counts(&lines);
        let n: f64 = obs.values().sum();
        let mut exp: HashMap<(W, W), f64> = HashMap::new();
        for s in 0..20u64 { for (k, v) in pair_counts(&class_shuffle(&lines, 1, 25, &mut Rng(200 + s))) { *exp.entry(k).or_insert(0.0) += v / 20.0; } }
        let mut freq: HashMap<&W, usize> = HashMap::new();
        for w in lines.iter().flatten() { *freq.entry(w).or_insert(0) += 1; }
        let mut fv: Vec<(&W, usize)> = freq.into_iter().collect();
        fv.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(y.0)));
        let top: std::collections::HashSet<W> = fv.iter().take(200).map(|(w, _)| (*w).clone()).collect();
        let gr = g_by_cat(&obs, &exp, &top);
        let gn: Vec<[f64; 3]> = (0..5u64).map(|s| g_by_cat(&pair_counts(&class_shuffle(&lines, 1, 25, &mut Rng(900 + s))), &exp, &top)).collect();
        println!("\n{name}: word-pair information among the 200 commonest words beyond the edge-keeping shuffle, nats per 1000 pairs");
        for (c, nm) in ["same word twice", "one-edit neighbours", "other pairs"].iter().enumerate() {
            let m = gn.iter().map(|g| g[c]).sum::<f64>() / 5.0;
            let sd = (gn.iter().map(|g| (g[c] - m).powi(2)).sum::<f64>() / 4.0).sqrt();
            println!("  {nm:22} real {:7.1}  shuffled {:7.1} +- {:5.1}  signal {:7.1}", 1000.0 * gr[c] / n, 1000.0 * m / n, 1000.0 * sd / n, 1000.0 * (gr[c] - m) / n);
        }
        let real = excess_by_cat(&obs, &exp);
        let null = excess_by_cat(&pair_counts(&class_shuffle(&lines, 1, 25, &mut Rng(999))), &exp);
        println!("\n{name}: {n} adjacent pairs. Excess over the edge-keeping shuffle, per 1000 pairs (real - one shuffled copy = signal):");
        for (c, nm) in ["same word twice", "one-edit neighbours", "other pairs"].iter().enumerate() {
            println!("  {nm:22} real {:6.1}  shuffled {:6.1}  signal {:6.1}", 1000.0 * real[c] / n, 1000.0 * null[c] / n, 1000.0 * (real[c] - null[c]) / n);
        }
        // where do the strong 'other' pairs occur?
        let mut blocks: HashMap<(W, W), Vec<usize>> = HashMap::new();
        for (i, l) in lines.iter().enumerate() { for p in l.windows(2) { blocks.entry((p[0].clone(), p[1].clone())).or_default().push(i / 25); } }
        let mut strong: Vec<(&(W, W), f64, f64)> = obs.iter().filter(|(k, &o)| k.0 != k.1 && lev(&k.0, &k.1) > 1 && o >= 4.0)
            .map(|(k, &o)| (k, o, exp.get(k).copied().unwrap_or(0.0))).filter(|&(_, o, e)| o >= 2.0 * e + 2.0).collect();
        strong.sort_by(|x, y| (y.1 - y.2).partial_cmp(&(x.1 - x.2)).unwrap());
        let spread = |k: &(W, W)| { let mut b = blocks[k].clone(); b.dedup(); b.len() as f64 / blocks[k].len() as f64 };
        let ms = strong.iter().map(|(k, _, _)| spread(k)).sum::<f64>() / strong.len().max(1) as f64;
        println!("  {} strong other pairs (seen 4+ times, at least twice the expected + 2); mean share of their occurrences in different 25-line blocks: {ms:.2}", strong.len());
        for (k, o, e) in strong.iter().take(12) {
            println!("    {:>10} {:<10} seen {o:3}  expected {e:5.1}  in {} blocks", String::from_utf8_lossy(&k.0), String::from_utf8_lossy(&k.1), { let mut b = blocks[*k].clone(); b.dedup(); b.len() });
        }
    }
}

/// word-pair information among the 200 commonest words beyond the edge-keeping block shuffle (other pairs), per 1000 pairs;
/// and the word-order gap left after that shuffle (the part carried by first/last glyphs)
fn word_level(lines: &[Vec<W>]) -> (f64, f64) {
    let obs = pair_counts(lines);
    let n: f64 = obs.values().sum();
    let mut exp: HashMap<(W, W), f64> = HashMap::new();
    for s in 0..10u64 { for (k, v) in pair_counts(&class_shuffle(lines, 1, 25, &mut Rng(200 + s))) { *exp.entry(k).or_insert(0.0) += v / 10.0; } }
    let mut freq: HashMap<&W, usize> = HashMap::new();
    for w in lines.iter().flatten() { *freq.entry(w).or_insert(0) += 1; }
    let mut fv: Vec<(&W, usize)> = freq.into_iter().collect();
    fv.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(y.0)));
    let top: std::collections::HashSet<W> = fv.iter().take(200).map(|(w, _)| (*w).clone()).collect();
    let real = g_by_cat(&obs, &exp, &top)[2];
    let null = (0..3u64).map(|s| g_by_cat(&pair_counts(&class_shuffle(lines, 1, 25, &mut Rng(900 + s))), &exp, &top)[2]).sum::<f64>() / 3.0;
    let edge_gap = (0..2u64).map(|s| { let mut r = Rng(300 + s); stats(&class_shuffle(lines, 1, 25, &mut r), &mut r)[12] }).sum::<f64>() / 2.0;
    (1000.0 * (real - null) / n, edge_gap)
}

// ---------------------------------------------------------------- Round 22: the ending layer
const NC: usize = 15;
type M = [[f64; NC]; NC];
/// each word -> its ending class: last two letters (whole word if shorter); the 14 commonest classes, then 'other'
fn ending_classes(lines: &[Vec<W>]) -> (Vec<Vec<usize>>, Vec<String>) {
    let key = |w: &W| w[w.len().saturating_sub(2)..].to_vec();
    let mut f: HashMap<W, usize> = HashMap::new();
    for w in lines.iter().flatten() { *f.entry(key(w)).or_insert(0) += 1; }
    let mut fv: Vec<(W, usize)> = f.into_iter().collect();
    fv.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(&y.0)));
    let idx: HashMap<W, usize> = fv.iter().take(NC - 1).enumerate().map(|(i, (k, _))| (k.clone(), i)).collect();
    let mut names: Vec<String> = fv.iter().take(NC - 1).map(|(k, _)| format!("-{}", String::from_utf8_lossy(k))).collect();
    names.push("other".into());
    (lines.iter().map(|l| l.iter().map(|w| *idx.get(&key(w)).unwrap_or(&(NC - 1))).collect()).collect(), names)
}
/// adjacent ending-class pair counts inside lines, train (even 25-line blocks) or test (odd)
fn pairs_of(cls: &[Vec<usize>], test: bool) -> M {
    let mut m = [[0.0; NC]; NC];
    for (i, l) in cls.iter().enumerate() { if (i / 25) % 2 == test as usize { for p in l.windows(2) { m[p[0]][p[1]] += 1.0; } } }
    m
}
fn shuffled_pairs(cls: &[Vec<usize>], rng: &mut Rng) -> M {
    let mut c: Vec<Vec<usize>> = cls.to_vec();
    for l in c.iter_mut() { rng.shuffle(l); }
    pairs_of(&c, true)
}
fn score(n: &M, l: &M, f: &[usize]) -> f64 { let mut s = 0.0; for a in 0..NC { for b in 0..NC { s += n[a][b] * l[f[a]][f[b]]; } } s }
/// bits per pair of the test pairs under the model, after mapping with f
fn bits(n: &M, l: &M, f: &[usize]) -> f64 { -score(n, l, f) / (n.iter().flatten().sum::<f64>() * std::f64::consts::LN_2) }
/// one-to-one key maximising the model likelihood of the train pairs: annealing over swaps, 40 restarts, then hill-climb
fn solve_key(n: &M, l: &M, rng: &mut Rng) -> Vec<usize> {
    let mut best = (f64::NEG_INFINITY, Vec::new());
    for _ in 0..40 {
        let mut f: Vec<usize> = (0..NC).collect();
        rng.shuffle(&mut f);
        let mut cur = score(n, l, &f);
        let iters = 20000;
        for it in 0..iters {
            let t = 200.0 * (0.01f64 / 200.0).powf(it as f64 / iters as f64);
            let (i, j) = (rng.below(NC), rng.below(NC));
            if i == j { continue; }
            f.swap(i, j);
            let new = score(n, l, &f);
            if new >= cur || rng.unit().ln() < (new - cur) / t { cur = new; } else { f.swap(i, j); }
        }
        let mut improved = true;
        while improved {
            improved = false;
            for i in 0..NC { for j in i + 1..NC {
                f.swap(i, j);
                let new = score(n, l, &f);
                if new > cur + 1e-9 { cur = new; improved = true; } else { f.swap(i, j); }
            } }
        }
        if cur > best.0 { best = (cur, f); }
    }
    best.1
}
fn endings_main(a: &[String]) {
    let (dd, gd) = (&a[2], &a[3]);
    let models: Vec<&str> = a.get(4).map_or("latin,italian,german", |s| s.as_str()).split(',').collect();
    let mut texts: Vec<(String, String)> = vec![("Voynich B".into(), format!("{dd}/B_lines.txt")), ("Voynich A".into(), format!("{dd}/A_lines.txt"))];
    for m in &models { texts.push((m.to_string(), format!("{dd}/{m}_lines.txt"))); }
    for (nm, f) in [("generator, spelling classes", "efit_grammar"), ("generator, hashed classes", "gfit_grammar"), ("generator, junction only", "jfit_junction")] {
        texts.push((nm.into(), format!("{gd}/{f}.txt")));
    }
    let data: Vec<(String, Vec<Vec<usize>>, Vec<String>)> = texts.iter().map(|(n, p)| { let (c, nm) = ending_classes(&read_lines(p)); (n.clone(), c, nm) }).collect();
    let shuf_bits = |cls: &[Vec<usize>], l: &M, f: &[usize]| (0..10u64).map(|s| bits(&shuffled_pairs(cls, &mut Rng(50 + s)), l, f)).sum::<f64>() / 10.0;
    let model_of = |c: &[Vec<usize>]| -> M {
        let tr = pairs_of(c, false);
        let tot: f64 = tr.iter().flatten().sum();
        let mut l = [[0.0; NC]; NC];
        for x in 0..NC { for y in 0..NC { l[x][y] = ((tr[x][y] + 0.5) / (tot + 0.5 * (NC * NC) as f64)).ln(); } }
        l
    };
    let id: Vec<usize> = (0..NC).collect();
    println!("each text under its OWN ending-pair model (trained on its even blocks, scored on its odd blocks): the best any key can do");
    println!("  {:34}{:>12}{:>12}{:>10}   endings", "text", "test bits", "shuffled", "gain");
    let mut own: HashMap<String, (f64, f64)> = HashMap::new();
    for (n, c, nm) in &data {
        let l = model_of(c);
        let (h, hs) = (bits(&pairs_of(c, true), &l, &id), shuf_bits(c, &l, &id));
        println!("  {n:34}{h:12.3}{hs:12.3}{:10.3}   {}", hs - h, nm.join(" "));
        own.insert(n.clone(), (h, hs - h));
    }
    for &m in &models {
        let (_, mc, mn) = data.iter().find(|d| d.0 == m).unwrap();
        let l = model_of(mc);
        let (hs, hss) = (bits(&pairs_of(mc, true), &l, &id), shuf_bits(mc, &l, &id));
        println!("\nmodel {m}: endings {}", mn.join(" "));
        println!("  {:34}{:>12}{:>12}{:>10}{:>12}{:>14}{:>14}", "text (key fitted on train blocks)", "test bits", "shuffled", "gain", "key right", "bits over own", "gain kept");
        println!("  {:34}{hs:12.3}{hss:12.3}{:10.3}{:>12}", format!("{m} itself (true key)"), hss - hs, "-");
        for (n, c, nm) in &data {
            let mut rng = Rng(7);
            let (cls, sigma): (Vec<Vec<usize>>, Option<Vec<usize>>) = if n == m {
                let mut p: Vec<usize> = (0..NC).collect(); rng.shuffle(&mut p);
                (c.iter().map(|l| l.iter().map(|&x| p[x]).collect()).collect(), Some(p))
            } else { (c.clone(), None) };
            let f = solve_key(&pairs_of(&cls, false), &l, &mut rng);
            let (ht, hsh) = (bits(&pairs_of(&cls, true), &l, &f), shuf_bits(&cls, &l, &f));
            let right = sigma.as_ref().map_or("-".to_string(), |p| format!("{}/{NC}", (0..NC).filter(|&x| f[p[x]] == x).count()));
            let label = if n == m { format!("{m} relabeled (control)") } else { n.clone() };
            let (oh, og) = own[n];
            println!("  {label:34}{ht:12.3}{hsh:12.3}{:10.3}{right:>12}{:14.3}{:>13.0}%", hsh - ht, ht - oh, 100.0 * (hsh - ht) / og);
            if n.starts_with("Voynich") {
                println!("      key: {}", (0..NC).map(|x| format!("{}={}", nm[x], mn[f[x]])).collect::<Vec<_>>().join(" "));
            }
        }
    }
}

/// a setting as printed by `label`, read back
fn parse(s: &str) -> P {
    let mut p = P { beta: 0.0, gamma: 0.0, back: 0, p_mut: 0.0, p_run: 0.0, p_fresh: 0.0, c: 0, p_am: 0.0, ncls: 0, delta: 0.0, ecls: false, tight: false, p_new: 0.0 };
    for w in s.split_whitespace() {
        let i = w.find(|c: char| c.is_ascii_digit()).expect("number in setting");
        if w.starts_with('d') { p.ecls = w.ends_with('e'); }
        let v: f64 = w[i..].trim_end_matches('e').parse().expect("setting value");
        match &w[..i] { "b" => p.beta = v, "g" => p.gamma = v, "back" => p.back = v as usize, "mut" => p.p_mut = v, "run" => p.p_run = v, "fr" => p.p_fresh = v, "C" => p.c = v as usize,
            "am" => p.p_am = v, "K" => p.ncls = v as usize, "d" => p.delta = v, x => panic!("unknown setting {x}") }
    }
    assert_eq!(label(&p), s, "setting read back wrongly");
    p
}
/// Round 52: junction more <B_lines.txt> <out_prefix> <n> "<setting as printed by a fit>": n fresh texts from one setting, each with
/// its own seed (and so its own word-class table), written to <out_prefix>_<seed>.txt
fn more_main(a: &[String]) {
    let p = parse(&a[5]);
    let m = Model::new(&read_lines(&a[2]), 2);
    for s in 1..=a[4].parse::<u64>().unwrap() { write_lines(&format!("{}_{s}.txt", a[3]), &generate(&m, &p, &mut Rng(9000 + s))); }
}
/// Round 55: junction measure <B_lines.txt> <folder>: for Voynich B and every .txt text of a folder, the numbers of Rounds 18-21
/// on one row: fit distance, word-order gap, word-pair preferences beyond the edges, and the gap kept by first/last glyphs
fn measure_main(a: &[String]) {
    let b = read_lines(&a[2]); let target = stats(&b, &mut Rng(1));
    let mut fs: Vec<String> = fs::read_dir(&a[3]).unwrap().flatten().map(|e| e.path().to_string_lossy().into_owned()).filter(|p| p.ends_with(".txt")).collect();
    fs.sort(); fs.insert(0, a[2].clone());
    let (next, out) = (AtomicUsize::new(0), Mutex::new(vec![String::new(); fs.len()]));
    thread::scope(|sc| for _ in 0..3 { sc.spawn(|| loop {
        let i = next.fetch_add(1, Ordering::Relaxed); if i >= fs.len() { break; }
        let l = read_lines(&fs[i]); let s = stats(&l, &mut Rng(1)); let (wp, we) = word_level(&l);
        out.lock().unwrap()[i] = format!("{:28} dist {:5.2}  gap {:.3}  pairs {wp:5.1}  edge {we:.3}", std::path::Path::new(&fs[i]).file_name().unwrap().to_string_lossy(), dist(&s, &target), s[12]);
    }); });
    for l in out.into_inner().unwrap() { println!("{l}"); }
}
/// Round 55: junction joint <B_lines.txt> <n>: search n settings of the spelling-class generator for one that fits the 12 properties of
/// Round 18 AND the three word-order numbers of Rounds 18-21 at once. The Round 52 link (words two apart) stays out: it is the test.
/// With settings after <n> (as printed): n variants of each instead, one or two knobs changed, two runs each.
fn joint_main(a: &[String]) {
    let b = read_lines(&a[2]); let m = Model::new(&b, 2);
    let target = stats(&b, &mut Rng(1)); let (tp, te) = word_level(&b);
    let n: usize = a[3].parse().unwrap();
    fn pick<T: Copy>(g: &mut Rng, v: &[T]) -> T { v[g.below(v.len())] }
    let mut g = Rng(55);
    let ps: Vec<P> = (0..n).map(|_| P { beta: pick(&mut g, &[1.0, 1.5, 2.0, 3.0, 4.0]), gamma: pick(&mut g, &[0.25, 0.5, 0.75, 1.0]), back: pick(&mut g, &[2, 3, 5, 8, 15, 30, 300]),
        p_mut: pick(&mut g, &[0.3, 0.5, 0.7, 0.9]), p_run: pick(&mut g, &[0.0, 0.1, 0.2, 0.3, 0.45]), p_fresh: pick(&mut g, &[0.0, 0.03, 0.1, 0.2, 0.4]), c: pick(&mut g, &[4, 8, 16, 32]),
        p_am: pick(&mut g, &[0.2, 0.35, 0.5]), ncls: pick(&mut g, &[8, 16, 32, 64, 128]), delta: pick(&mut g, &[0.5, 0.7, 1.0, 1.2, 1.4, 1.6, 2.0]), ecls: true, tight: false, p_new: 0.0 }).collect();
    let near: Vec<P> = a[4..].iter().flat_map(|s| { let p0 = parse(s); std::iter::once(p0).chain((1..n).map(|_| { let mut p = p0; for _ in 0..1 + g.below(2) { let q = ps[g.below(ps.len())]; match g.below(9) {
        0 => p.beta = q.beta, 1 => p.gamma = q.gamma, 2 => p.back = q.back, 3 => p.p_mut = q.p_mut, 4 => p.p_run = q.p_run, 5 => p.p_fresh = q.p_fresh, 6 => p.c = q.c, 7 => p.ncls = q.ncls, _ => p.delta = q.delta } } p })).collect::<Vec<_>>() }).collect();
    let two = !near.is_empty(); let ps = if two { near } else { ps }; let n = ps.len();
    let run = |jobs: &[(P, u64)]| -> Vec<[f64; 5]> {
        let (next, out) = (AtomicUsize::new(0), Mutex::new(vec![[f64::INFINITY; 5]; jobs.len()]));
        thread::scope(|sc| for _ in 0..3 { sc.spawn(|| loop {
            let i = next.fetch_add(1, Ordering::Relaxed); if i >= jobs.len() { break; }
            let l = generate(&m, &jobs[i].0, &mut Rng(jobs[i].1)); let s = stats(&l, &mut Rng(1)); let d = dist(&s, &target);
            if d > 3.0 { continue; } // hopeless on the basic properties: skip the slow part
            let (wp, we) = word_level(&l);
            // scales: about the run-to-run spread of one setting
            let j = ((d * d + ((s[12] - target[12]) / 0.033).powi(2) + ((wp - tp) / 8.0).powi(2) + ((we - te) / 0.025).powi(2)) / 4.0).sqrt();
            out.lock().unwrap()[i] = [if j.is_nan() { f64::INFINITY } else { j }, d, s[12], wp, we];
        }); });
        out.into_inner().unwrap()
    };
    let r1 = run(&ps.iter().enumerate().map(|(i, p)| (*p, 7000 + i as u64)).collect::<Vec<_>>());
    let r1: Vec<[f64; 5]> = if two { let r = run(&ps.iter().enumerate().map(|(i, p)| (*p, 9000 + i as u64)).collect::<Vec<_>>()); r1.iter().zip(r).map(|(a, b)| std::array::from_fn(|q| (a[q] + b[q]) / 2.0)).collect() } else { r1 };
    let mut ix: Vec<usize> = (0..n).collect(); ix.sort_by(|&x, &y| r1[x][0].partial_cmp(&r1[y][0]).unwrap());
    println!("Voynich B: gap {:.3}  pairs {tp:.1}  edge {te:.3}\nhighest edge part of any of the {n} texts: {:.3}\nbest 10 settings, mean of 10 fresh runs: joint misfit, fit distance, gap, pairs, edge", target[12], r1.iter().map(|x| x[4]).filter(|x| x.is_finite()).fold(0.0, f64::max));
    ix.truncate(10);
    let r2 = run(&ix.iter().flat_map(|&i| { let p = ps[i]; (0..10).map(move |s| (p, 20000 + 50 * i as u64 + s)) }).collect::<Vec<_>>());
    for (t, &i) in ix.iter().enumerate() {
        let x: Vec<&[f64; 5]> = r2[10 * t..10 * t + 10].iter().filter(|x| x[0].is_finite()).collect(); let k = x.len() as f64;
        let c = |q: usize| { let mu = x.iter().map(|v| v[q]).sum::<f64>() / k; format!("{mu:7.3} ± {:.3}", (x.iter().map(|v| (v[q] - mu).powi(2)).sum::<f64>() / (k - 1.0)).sqrt()) };
        println!("{:66} {} | {} | {} | {} | {}", label(&ps[i]), c(0), c(1), c(2), c(3), c(4));
    }
}
fn main() {
    let a: Vec<String> = env::args().collect();
    if a[1] == "joint" { return joint_main(&a); }
    if a[1] == "measure" { return measure_main(&a); }
    if a[1] == "more" { return more_main(&a); }
    if a[1] == "endings" { return endings_main(&a); }
    if a[1] == "shuffle" { return shuffle_main(&a); }
    if a[1] == "pairs" { return pairs_main(&a); }
    let lines = read_lines(&a[1]);
    let r: usize = a.get(3).map_or(400, |x| x.parse().unwrap());
    let grammar = a.get(5).map_or(false, |x| x == "grammar" || x == "edgegrammar");
    let ecls = a.get(5).map_or(false, |x| x == "edgegrammar");
    // Round 39: "tight" = mutations may only make stems Voynich B uses twice or more; "tight1" = stems it uses at all
    let tight = a.get(6).map_or(false, |x| x.starts_with("tight"));
    let stock_min = if a.get(6).is_some_and(|x| x == "tight1") { 1 } else { 2 };
    // Round 40: "tightq" = stock 2, but a stem outside it is still accepted with probability p_new, searched by the fit
    let leak = a.get(6).is_some_and(|x| x == "tightq"); // search the word-class grammar; it, not the junction habit, is the feature compared
    let has = |p: &P| if grammar { p.ncls > 0 } else { p.beta > 0.0 };
    let threads: usize = a.get(4).map_or(3, |x| x.parse().unwrap());
    let m = Model::new(&lines, stock_min);
    let target = stats(&lines, &mut Rng(1));
    let mut head = format!("{:44}", "");
    for nm in NAMES { head += &format!("{nm:>8}"); }
    println!("{head}   dist (GAP* is held out, not fitted)");
    let (vp, ve) = word_level(&lines);
    println!("{}   word pairs {vp:.1}, edge-part gap {ve:.3}", row("Voynich B", &target));

    // stage 1: random settings, one run each; a quarter with no junction habit (beta 0) as the control
    let mut g = Rng(7);
    fn pick<T: Copy>(g: &mut Rng, v: &[T]) -> T { v[g.below(v.len())] }
    let configs: Vec<P> = (0..r).map(|i| P {
        beta: if i % 4 == 0 && !grammar { 0.0 } else { pick(&mut g, &[0.0, 0.5, 1.0, 1.5, 2.0, 3.0][!grammar as usize..]) },
        gamma: pick(&mut g, &[0.0, 0.25, 0.5, 0.75, 1.0]),
        back: pick(&mut g, &[2, 3, 5, 8, 15, 30, 80, 300, 100000]),
        p_mut: pick(&mut g, &[0.3, 0.5, 0.7, 0.9]),
        p_run: pick(&mut g, &[0.0, 0.1, 0.2, 0.3, 0.45]),
        p_fresh: pick(&mut g, &[0.0, 0.03, 0.1, 0.2]),
        c: pick(&mut g, &[2, 4, 8, 16]),
        p_am: pick(&mut g, &[0.0, 0.2, 0.35, 0.5]),
        ncls: if !grammar || i % 4 == 0 { 0 } else { pick(&mut g, &[4, 8, 16, 32, 64]) },
        delta: pick(&mut g, &[0.5, 1.0, 1.5, 2.0, 3.0]),
        ecls,
        tight,
        p_new: if leak { pick(&mut g, &[0.0, 0.02, 0.05, 0.1, 0.2, 0.4]) } else { 0.0 },
    }).collect();
    eprintln!("stage 1: {r} settings");
    let s1 = run_all(&m, &configs.iter().enumerate().map(|(i, p)| (*p, 1000 + i as u64)).collect::<Vec<_>>(), threads);
    let mut idx: Vec<usize> = (0..r).collect();
    idx.sort_by(|&x, &y| dist(&s1[x], &target).partial_cmp(&dist(&s1[y], &target)).unwrap());
    let mut top: Vec<usize> = idx.iter().copied().filter(|&i| has(&configs[i])).take(8).collect();
    top.extend(idx.iter().copied().filter(|&i| !has(&configs[i])).take(4));

    // stage 2: the best settings with and without the habit, 5 runs each
    const SEEDS: u64 = 5;
    eprintln!("stage 2: {} settings x {SEEDS} runs", top.len());
    let jobs: Vec<(P, u64)> = top.iter().flat_map(|&i| { let p = configs[i]; (0..SEEDS).map(move |s| (p, 5000 + 100 * i as u64 + s)) }).collect();
    let s2 = run_all(&m, &jobs, threads);
    let mut best = [(f64::INFINITY, 0usize); 2]; // [with habit, without]
    println!("\nbest settings, mean of {SEEDS} runs (sd of dist and of GAP in brackets)");
    for (t, &i) in top.iter().enumerate() {
        let runs = &s2[t * SEEDS as usize..(t + 1) * SEEDS as usize];
        let mut mean = [0f64; 13];
        for s in runs { for k in 0..13 { mean[k] += s[k] / SEEDS as f64; } }
        let ds: Vec<f64> = runs.iter().map(|s| dist(s, &target)).collect();
        let md = ds.iter().sum::<f64>() / SEEDS as f64;
        let sd = |v: &[f64], mu: f64| (v.iter().map(|x| (x - mu).powi(2)).sum::<f64>() / (v.len() - 1) as f64).sqrt();
        let gaps: Vec<f64> = runs.iter().map(|s| s[12]).collect();
        let (wp, we) = word_level(&generate(&m, &configs[i], &mut Rng(1)));
        println!("{}  {md:6.2} ({:.2})  GAP sd {:.3}  word pairs {wp:.1}, edge-part gap {we:.3}", row(&label(&configs[i]), &mean), sd(&ds, md), sd(&gaps, mean[12]));
        let h = !has(&configs[i]) as usize;
        if md < best[h].0 { best[h] = (md, i); }
    }
    let names = if grammar { ["grammar", "nogrammar"] } else { ["junction", "nojunction"] };
    for (h, name) in names.into_iter().enumerate() {
        let i = best[h].1;
        write_lines(&format!("{}_{name}.txt", a[2]), &generate(&m, &configs[i], &mut Rng(1)));
        println!("wrote {}_{name}.txt from {}", a[2], label(&configs[i]));
    }
}
