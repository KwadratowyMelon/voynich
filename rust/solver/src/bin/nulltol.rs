//! Round 51 (TODO "a null-tolerant solver", after Round 48): solve, then mark null words, then solve again without
//! them, a few times over. Marking: walking each page's cipher words in order with the current key, a word is called a
//! null if the letter model, with null prior eps, prefers skipping it:
//!   log2(1-eps) + LL(word, next word | context)  <  log2(eps) + LL_unigram(word) + LL(next word | context)
//! where the context is the last three letters of the words kept so far. eps starts at 0.1 and is set to the share
//! called null after each round (at most 0.5). The next solve starts from the previous key. Test pages get the same
//! marking with the final key, and the word-order gain is measured on the words kept. Known-answer tests: the Round 48
//! two-letter ciphers with 0, 20, 30 and 40% null words; then nonsense and Voynich under the same procedure.
//! Usage: nulltol <data_dir> [k/n] [restarts=8] [rounds=4]
use solver::{dec::*, letters::{solve, solve_from, S, K}, setup::*, *};
use std::collections::HashMap;

fn with_nulls(words: &[String], p: f64, n: usize, rng: &mut Rng) -> Vec<String> {
    let mut out = Vec::with_capacity(n);
    for w in words {
        while out.len() < n && rng.unit() < p { out.push(words[rng.below(words.len())].clone()); }
        if out.len() >= n { break; }
        out.push(w.clone());
    }
    out
}
fn letters_of(w: &str, suf: &[&str], vi: &HashMap<String, usize>, key: &[usize]) -> Vec<usize> {
    ps_units(w, suf).iter().filter_map(|u| vi.get(u)).map(|&i| key[i]).collect()
}
/// log2-likelihood of `xs` after context `ctx` (last three letters; shorter contexts score from the 4th letter on)
fn ll(ctx: &[usize], xs: &[usize], l: &[f64]) -> f64 {
    let mut s: Vec<usize> = ctx.to_vec(); let mut t = 0.0;
    for &x in xs { s.push(x); let n = s.len(); if n >= 4 { t += l[((s[n - 4] * K + s[n - 3]) * K + s[n - 2]) * K + s[n - 1]]; } }
    t
}
/// the pages with the words called null removed, and the share removed
fn unnull(pages: &Pages, suf: &[&str], vi: &HashMap<String, usize>, key: &[usize], lm: &Lm, eps: f64) -> (Pages, f64) {
    let lp1: Vec<f64> = lm.p1.iter().map(|p| p.max(1e-6).log2()).collect();
    let (mut n, mut nul) = (0usize, 0usize);
    let out = pages.iter().map(|pg| {
        let dec: Vec<Vec<usize>> = pg.iter().map(|w| letters_of(w, suf, vi, key)).collect();
        let mut ctx: Vec<usize> = Vec::new();
        let mut kept = Vec::new();
        for i in 0..pg.len() {
            n += 1;
            let w = &dec[i];
            let next: &[usize] = if i + 1 < pg.len() { &dec[i + 1] } else { &[] };
            let c = &ctx[ctx.len().saturating_sub(3)..];
            let with: Vec<usize> = w.iter().chain(next).copied().collect();
            let keep_score = (1.0 - eps).log2() + ll(c, &with, &lm.l);
            let skip_score = eps.log2() + w.iter().map(|&x| lp1[x]).sum::<f64>() + ll(c, next, &lm.l);
            if ctx.len() >= 3 && !w.is_empty() && skip_score > keep_score { nul += 1; continue; }
            ctx.extend(w); kept.push(pg[i].clone());
        }
        kept
    }).collect();
    (out, nul as f64 / n.max(1) as f64)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (part, nparts) = part_arg(a.get(2));
    let dt = Data::load(&a[1]);
    let restarts: usize = a.get(3).map_or(8, |x| x.parse().unwrap());
    let rounds: usize = a.get(4).map_or(4, |x| x.parse().unwrap());
    let suf = suffixes();
    let mut jobs: Vec<(String, Pages, &str)> = Vec::new();
    for (lang, plain, lm) in [("Latin", dt.lat2(), "Lat-1st"), ("Italian", dt.ita2(), "Ita-70%")] {
        for hom in [false, true] {
            let base = verbose2(plain, dt.n_tok, hom, &mut Rng(49 + hom as u64));
            for p in [0.0, 0.2, 0.3, 0.4] {
                let ws = with_nulls(&base, p / (1.0 - p), dt.n_tok, &mut Rng(4900 + (100.0 * p) as u64));
                jobs.push((format!("CONTROL {lang} {} + {:.0}% nulls", if hom { "homoph 2-letter" } else { "2-letter" }, 100.0 * p), paginate(&ws), lm));
            }
        }
    }
    let neg = paginate(&dt.nonsense_lines(&mut Rng(11)).concat()[..dt.n_tok]);
    for lm in ["Latin", "Italian"] { jobs.push(("NONSENSE self-citation".into(), neg.clone(), lm)); }
    for lm in ["Latin", "Italian", "German"] { jobs.push(("VOYNICH B".into(), dt.vb.clone(), lm)); }
    for lm in ["Latin", "Italian"] { jobs.push(("VOYNICH A".into(), dt.va.clone(), lm)); }
    let uf = |w: &str| ps_units(w, &suf);
    for (j, (name, pg, lm_name)) in jobs.iter().enumerate() {
        if j % nparts != part { continue; }
        let lm = &dt.lms[lm_name];
        let mut r = Rng(5100 + j as u64);
        let (train0, test) = train_test(pg);
        let (mut train, mut eps) = (train0.clone(), 0.1);
        let mut vi = vocab_f(&train, &uf);
        let u = encode_f(&train, &uf, &vi);
        let mut key = solve(&u, &S { l: &lm.l, p1: &lm.p1, n: u.len(), lambda: LAMBDA }, 60000, restarts, ILS, TSTART, &mut r).0;
        let mut log = Vec::new();
        for _ in 0..rounds {
            let (kept, share) = unnull(&train0, &suf, &vi, &key, lm, eps);
            eps = share.clamp(0.02, 0.5);
            train = kept;
            let vi2 = vocab_f(&train, &uf);
            let mut init = vec![0usize; vi2.len()];
            for (unit, &i) in &vi2 { init[i] = vi.get(unit).map_or(r.below(K), |&o| key[o]); }
            let u = encode_f(&train, &uf, &vi2);
            key = solve_from(&u, &S { l: &lm.l, p1: &lm.p1, n: u.len(), lambda: LAMBDA }, 60000, restarts, ILS, 20.0 * TSTART, Some(&init), &mut r).0;
            vi = vi2;
            log.push(format!("{:.0}%", 100.0 * share));
        }
        let (test_kept, test_share) = unnull(&test, &suf, &vi, &key, lm, eps);
        let (ev, tr) = (evaluate_f(&key, &vi, &test_kept, &uf, lm, &mut r), evaluate_f(&key, &vi, &train, &uf, lm, &mut r));
        let (ev0, _) = (evaluate_f(&key, &vi, &test, &uf, lm, &mut r), 0);
        println!("{name:40}{lm_name:8} nulls called by round {} test {:.0}% | train H {:.2} | TEST, nulls removed: H {:.2} gain(word order) {:+.3} dict/1000ch {:5.1} | TEST as is: gain {:+.3} dict {:5.1}",
                 log.join(" "), 100.0 * test_share, tr.h, ev.h, ev.gain_word, ev.dict_per_k, ev0.gain_word, ev0.dict_per_k);
        println!("{:48}test sample: {}", "", ev.sample.chars().take(120).collect::<String>());
    }
}
