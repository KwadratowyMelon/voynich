//! Word-table (codebook) solver, port of codebook.py `solve`: heat-bath annealing over a table cipher word ->
//! plaintext word, scored by a word-bigram LM minus a word-frequency penalty; plus the word-bigram model.
use crate::*;
use std::collections::HashMap;

/// c: cipher token ids (0..=kc, kc = "other"); lm: (m+1)x(m+1) log2 P(next|prev), m = UNK; p: unigram probabilities.
/// fix: Some((cipher id, plain id)) pins one entry (the word boundary in the syllabic test).
#[allow(clippy::too_many_arguments)]
pub fn solve(c: &[usize], lm: &[f64], p: &[f64], kc: usize, m: usize, sweeps: usize, restarts: usize, lam: f64, fix: Option<(usize, usize)>, rng: &mut Rng) -> (Vec<usize>, f64) {
    let n = c.len(); let mm = m + 1;
    let lp: Vec<f64> = p.iter().map(|x| x.log2()).collect();
    let nf = n as f64;
    let g = |x: f64, w: usize| { let q = x / nf; if q > 0.0 { q * (q.log2() - lp[w]) } else { 0.0 } };

    let mut pos = vec![Vec::new(); kc + 1];
    for (i, &t) in c.iter().enumerate() { pos[t].push(i); }
    let freq: Vec<f64> = pos.iter().map(|v| v.len() as f64).collect();
    let objective = |key: &[usize]| {
        let mut cnt = vec![0.0; mm];
        for &t in c { cnt[key[t]] += 1.0; }
        (1..n).map(|i| lm[key[c[i - 1]] * mm + key[c[i]]]).sum::<f64>() - lam * nf * (0..mm).map(|w| g(cnt[w], w)).sum::<f64>()
    };
    let mut order: Vec<usize> = (0..kc).collect();
    order.sort_by(|x, y| freq[*y].partial_cmp(&freq[*x]).unwrap());
    let mut temps: Vec<f64> = (0..sweeps).map(|i| 30.0 * (0.05f64 / 30.0).powf(if sweeps > 1 { i as f64 / (sweeps - 1) as f64 } else { 0.0 })).collect();
    temps.extend([0.0; 10]);

    let mut best = (f64::NEG_INFINITY, Vec::new());
    let (mut s, mut tot, mut gw) = (vec![0.0; mm], vec![0.0; mm], vec![0.0; mm]);
    for r in 0..restarts {
        let mut key = vec![m; kc + 1];
        let mut load = vec![0.0; m];
        for &t in &order {
            let w = if r == 0 {
                (0..m).fold(0, |b, i| if p[i] * nf - load[i] > p[b] * nf - load[b] { i } else { b })
            } else { rng.pick(&p[..m]) };
            key[t] = w; load[w] += freq[t];
        }
        if let Some((fc, bd)) = fix { key[fc] = bd; }
        let mut pp: Vec<usize> = c.iter().map(|&t| key[t]).collect();
        let mut cnt = vec![0.0; mm];
        for &w in &pp { cnt[w] += 1.0; }
        let mut perm: Vec<usize> = (0..kc).collect();
        for &temp in &temps {
            let mut changed = 0;
            for j in (1..kc).rev() { let k = rng.below(j + 1); perm.swap(j, k); }
            for &t in &perm {
                if pos[t].is_empty() || fix.is_some_and(|f| f.0 == t) { continue; }
                let (f, cur) = (freq[t], key[t]);
                s.iter_mut().for_each(|x| *x = 0.0);
                for &i in &pos[t] {
                    if i > 0 {
                        if c[i - 1] == t { for w in 0..mm { s[w] += lm[w * mm + w]; } }
                        else { let row = &lm[pp[i - 1] * mm..pp[i - 1] * mm + mm]; for w in 0..mm { s[w] += row[w]; } }
                    }
                    if i + 1 < n && c[i + 1] != t { let nx = pp[i + 1]; for w in 0..mm { s[w] += lm[w * mm + nx]; } }
                }
                cnt[cur] -= f;
                for w in 0..mm { gw[w] = g(cnt[w], w); }
                let gsum: f64 = gw.iter().sum();
                for w in 0..mm { tot[w] = s[w] - lam * nf * (gsum - gw[w] + g(cnt[w] + f, w)); }
                tot[m] = f64::NEG_INFINITY;
                if let Some((_, bd)) = fix { tot[bd] = f64::NEG_INFINITY; }
                let mx = tot.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                let w = if temp > 0.0 {
                    for x in tot.iter_mut() { *x = ((*x - mx) / temp).exp(); }
                    rng.pick(&tot)
                } else { tot.iter().position(|&x| x == mx).unwrap() };
                if w != cur { changed += 1; }
                key[t] = w; for &i in &pos[t] { pp[i] = w; } cnt[w] += f;
            }
            if temp == 0.0 && changed == 0 { break; }
        }
        let o = objective(&key);
        if o > best.0 { best = (o, key); }
    }
    (best.1, best.0)
}

pub struct WordLm { pub lm: Vec<f64>, pub p: Vec<f64>, pub vocab: Vec<String>, pub ix: HashMap<String, usize> }
/// bigram model over a fixed vocabulary (ids 0..m-1, m = UNK): log2(0.7 P(b|a) + 0.3 P(b))
pub fn bigram_lm(ids: &[usize], m: usize, vocab: Vec<String>) -> WordLm {
    let mm = m + 1;
    let mut uni = vec![0.5; mm]; for &i in ids { uni[i] += 1.0; }
    let s: f64 = uni.iter().sum(); let p: Vec<f64> = uni.iter().map(|x| x / s).collect();
    let mut big = vec![0.0; mm * mm]; for w in ids.windows(2) { big[w[0] * mm + w[1]] += 1.0; }
    let mut lm = vec![0.0; mm * mm];
    for a in 0..mm {
        let row: f64 = big[a * mm..a * mm + mm].iter().sum();
        for b in 0..mm { let c = if row > 0.0 { big[a * mm + b] / row } else { 0.0 }; lm[a * mm + b] = (0.7 * c + 0.3 * p[b]).log2(); }
    }
    let ix = vocab.iter().enumerate().map(|(i, w)| (w.clone(), i)).collect();
    WordLm { lm, p, vocab, ix }
}
/// word-bigram model of a text over its m commonest words
pub fn word_lm(words: &[String], m: usize) -> WordLm {
    let vocab: Vec<String> = most_common(words).into_iter().take(m).map(|x| x.0).collect();
    let ix: HashMap<&String, usize> = vocab.iter().enumerate().map(|(i, w)| (w, i)).collect();
    let ids: Vec<usize> = words.iter().map(|w| *ix.get(w).unwrap_or(&m)).collect();
    bigram_lm(&ids, m, vocab)
}
/// lower-case words reduced to a-z (accents folded), empty ones dropped
pub fn norm(words: &[String]) -> Vec<String> { words.iter().map(|w| crate::dec::letters(&[w])).filter(|w| !w.is_empty()).collect() }
/// bits per token of a decoded id stream under the bigram model
pub fn h_bigram(p: &[usize], wl: &WordLm) -> f64 { let mm = wl.p.len(); -p.windows(2).map(|w| wl.lm[w[0] * mm + w[1]]).sum::<f64>() / (p.len() - 1) as f64 }
