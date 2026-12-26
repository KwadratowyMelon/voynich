//! Letter solver (port of decipher.solve_py): homophonic substitution by simulated annealing,
//! KL letter-frequency penalty, polish, letter swaps, iterated local search.
use crate::Rng;
pub const K: usize = 26;

pub struct S<'a> { pub l: &'a [f64], pub p1: &'a [f64], pub n: usize, pub lambda: f64 }
impl S<'_> {
    #[inline] pub fn at(&self, p: &[usize], e: usize) -> f64 {
        self.l[((p[e - 3] * K + p[e - 2]) * K + p[e - 1]) * K + p[e]]
    }
    fn sc(&self, p: &[usize], es: &[usize]) -> f64 { es.iter().map(|&e| self.at(p, e)).sum() }
    fn all(&self, p: &[usize]) -> f64 { (3..self.n).map(|e| self.at(p, e)).sum() }
    fn kl(&self, c: &[f64]) -> f64 {
        let n = self.n as f64;
        self.lambda * n * c.iter().zip(self.p1).filter(|(c, _)| **c > 0.0)
            .map(|(c, p)| { let q = c / n; q * (q / p).log2() }).sum::<f64>()
    }
}

struct St { key: Vec<usize>, p: Vec<usize>, cnt: Vec<f64>, tot: f64, pen: f64 }

fn polish(s: &S, st: &mut St, movable: &[usize], aff: &[Vec<usize>], pos: &[Vec<usize>], freq: &[f64]) {
    let mut improved = true;
    while improved {
        improved = false;
        for &t in movable {
            let e = &aff[t]; let cur = st.key[t];
            let base = s.sc(&st.p, e) - st.pen;
            let (mut bc, mut bd) = (cur, 0.0);
            for c in 0..K {
                if c == cur { continue; }
                for &i in &pos[t] { st.p[i] = c; }
                st.cnt[cur] -= freq[t]; st.cnt[c] += freq[t];
                let d = s.sc(&st.p, e) - s.kl(&st.cnt) - base;
                st.cnt[c] -= freq[t]; st.cnt[cur] += freq[t];
                if d > bd + 1e-9 { bc = c; bd = d; }
            }
            for &i in &pos[t] { st.p[i] = bc; }
            if bc != cur {
                st.cnt[cur] -= freq[t]; st.cnt[bc] += freq[t]; st.key[t] = bc;
                st.pen = s.kl(&st.cnt); st.tot += bd; improved = true;
            }
        }
    }
}

fn swaps(s: &S, st: &mut St, movable: &[usize], aff: &[Vec<usize>], pos: &[Vec<usize>], freq: &[f64]) {
    let mut improved = true;
    while improved {
        improved = false;
        // windows touching each letter: a swap a<->b only changes windows that contain a or b
        let mut w: Vec<Vec<usize>> = vec![Vec::new(); K];
        for e in 3..s.n {
            let p = &st.p[e - 3..=e];
            for (j, &x) in p.iter().enumerate() { if !p[..j].contains(&x) { w[x].push(e); } }
        }
        let lsw = |e: usize, a: usize, b: usize| {
            let f = |x: usize| if x == a { b } else if x == b { a } else { x };
            let p = &st.p;
            s.l[((f(p[e - 3]) * K + f(p[e - 2])) * K + f(p[e - 1])) * K + f(p[e])] - s.at(p, e)
        };
        let mut best: (f64, Option<(usize, usize)>) = (0.0, None);
        for a in 0..K {
            for b in a + 1..K {
                if st.cnt[a] == 0.0 && st.cnt[b] == 0.0 { continue; }
                let mut dl: f64 = w[a].iter().map(|&e| lsw(e, a, b)).sum();
                dl += w[b].iter().filter(|&&e| !st.p[e - 3..=e].contains(&a)).map(|&e| lsw(e, a, b)).sum::<f64>();
                let mut c2 = st.cnt.clone(); c2.swap(a, b);
                let d = dl - s.kl(&c2) + st.pen;
                if d > best.0 + 1e-9 { best = (d, Some((a, b))); }
            }
        }
        if let Some((a, b)) = best.1 {
            let sw = |x: &mut usize| *x = if *x == a { b } else if *x == b { a } else { *x };
            st.key.iter_mut().for_each(sw); st.p.iter_mut().for_each(sw); st.cnt.swap(a, b);
            st.pen = s.kl(&st.cnt); st.tot = s.all(&st.p) - st.pen;
            polish(s, st, movable, aff, pos, freq); improved = true;
        }
    }
}

pub fn solve(u: &[usize], s: &S, iters: usize, restarts: usize, ils: usize, tstart: f64, rng: &mut Rng) -> (Vec<usize>, f64) {
    solve_from(u, s, iters, restarts, ils, tstart, None, rng)
}
/// `solve`, but with `init` every restart starts from that key instead of a fresh one (Round 43: basin test, EM start);
/// iters = 0 skips the anneal, leaving polish, letter swaps and the kicks
pub fn solve_from(u: &[usize], s: &S, iters: usize, restarts: usize, ils: usize, tstart: f64, init: Option<&[usize]>, rng: &mut Rng) -> (Vec<usize>, f64) {
    let n = u.len(); let t_n = u.iter().max().unwrap() + 1;
    let mut pos = vec![Vec::new(); t_n];
    for (i, &t) in u.iter().enumerate() { pos[t].push(i); }
    let freq: Vec<f64> = pos.iter().map(|p| p.len() as f64).collect();
    let aff: Vec<Vec<usize>> = pos.iter().map(|p| {
        let mut e: Vec<usize> = p.iter().flat_map(|&i| i..i + 4).filter(|&e| e >= 3 && e < n).collect();
        e.sort_unstable(); e.dedup(); e
    }).collect();
    let movable: Vec<usize> = (0..t_n).filter(|&t| freq[t] > 0.0).collect();
    // picks weighted by sqrt(freq)
    let mut cum = Vec::with_capacity(movable.len()); let mut acc = 0.0;
    for &t in &movable { acc += freq[t].sqrt(); cum.push(acc); }
    let mut best = (f64::NEG_INFINITY, Vec::new());
    for r in 0..restarts {
        let mut key = vec![0usize; t_n]; let mut load = [0.0f64; K];
        let mut ord = movable.clone(); ord.sort_by(|a, b| freq[*b].partial_cmp(&freq[*a]).unwrap());
        if let Some(k) = init { key.copy_from_slice(&k[..t_n]); ord.clear(); }
        for &t in &ord {
            let c = if r == 0 {
                (0..K).max_by(|&a, &b| (s.p1[a] * n as f64 - load[a]).partial_cmp(&(s.p1[b] * n as f64 - load[b])).unwrap().then(b.cmp(&a))).unwrap()
            } else { rng.below(K) };
            key[t] = c; load[c] += freq[t];
        }
        let p: Vec<usize> = u.iter().map(|&t| key[t]).collect();
        let mut cnt = vec![0.0; K]; for &c in &p { cnt[c] += 1.0; }
        let pen = s.kl(&cnt); let tot = s.all(&p) - pen;
        let mut st = St { key, p, cnt, tot, pen };
        let (a, b) = (n as f64 / tstart, 0.5f64);
        for it in 0..iters {
            let temp = a * (b / a).powf(if iters > 1 { it as f64 / (iters - 1) as f64 } else { 0.0 });
            let x = rng.unit() * acc;
            let t = movable[cum.partition_point(|&v| v < x).min(movable.len() - 1)];
            let c = rng.below(K); let lu = rng.unit().ln();
            let old_c = st.key[t];
            if c == old_c { continue; }
            let e = &aff[t]; let old = s.sc(&st.p, e);
            for &i in &pos[t] { st.p[i] = c; }
            st.cnt[old_c] -= freq[t]; st.cnt[c] += freq[t];
            let npen = s.kl(&st.cnt);
            let d = s.sc(&st.p, e) - old - (npen - st.pen);
            if d >= 0.0 || lu < d / temp {
                st.key[t] = c; st.tot += d; st.pen = npen;
            } else {
                for &i in &pos[t] { st.p[i] = old_c; }
                st.cnt[c] -= freq[t]; st.cnt[old_c] += freq[t];
            }
        }
        polish(s, &mut st, &movable, &aff, &pos, &freq);
        swaps(s, &mut st, &movable, &aff, &pos, &freq);
        let kick = (movable.len() / 8).max(2).min(movable.len());
        for _ in 0..ils {
            let saved = (st.key.clone(), st.p.clone(), st.cnt.clone(), st.tot, st.pen);
            let mut pool = movable.clone();
            for j in 0..kick {
                let k = j + rng.below(pool.len() - j); pool.swap(j, k);
                let t = pool[j]; let c = rng.below(K);
                st.cnt[st.key[t]] -= freq[t]; st.cnt[c] += freq[t]; st.key[t] = c;
                for &i in &pos[t] { st.p[i] = c; }
            }
            st.pen = s.kl(&st.cnt); st.tot = s.all(&st.p) - st.pen;
            polish(s, &mut st, &movable, &aff, &pos, &freq);
            swaps(s, &mut st, &movable, &aff, &pos, &freq);
            if st.tot < saved.3 {
                st.key = saved.0; st.p = saved.1; st.cnt = saved.2; st.tot = saved.3; st.pen = saved.4;
            }
        }
        if st.tot > best.0 { best = (st.tot, st.key.clone()); }
    }
    (best.1, best.0)
}

