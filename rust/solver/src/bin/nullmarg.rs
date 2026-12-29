//! Round 57 (TODO "solve on the skip-a-word score"): null words again, with a complete probability model instead of a
//! patched letter score. Round 51 let a letter model skip words, but it charged a skipped word by the letters it spells,
//! so a wrong key could make its nulls cheap. Here every cipher word is either
//!   a null (prior eps): drawn from the text's own word frequencies, a cost no key can change; or
//!   kept: two letters from the 4-gram model, given the letters of the kept words before it, each written with one of
//!   the signs its key gives that letter, in proportion to the sign's count.
//! The score sums over every way to choose the nulls (forward algorithm, up to 4 nulls in a row), in bits per word
//! above "every word is a null". If nulls were made this way, the true key has the best score there is, given enough text.
//! Key search: annealing on that score itself (change one sign's letter, or swap two), then a greedy polish of the best run.
//! Ciphers: those of Rounds 48 and 51 (two letters a word, plain or homophonic, 0-60% null words), and ones with four
//! or eight signs a letter in each place, used unequally: about 170 and 320 signs, where Voynichese has 280 to 340.
//! Usage: nullmarg <data_dir> truth
//!        nullmarg <data_dir> solve [k/n] [restarts=20] [steps=40000] [words=5000] [t0=50] [only=<text in the job name>]
use solver::{dec::*, letters::K, setup::*, *};
use std::collections::HashMap;

const D: usize = 5; // a kept word looks back at most this far for the kept word before it
const EPS: f64 = 0.3;
const NONE: u16 = u16::MAX;
/// a cipher text ready to score: signs of each word (front or NONE, back), the word's own frequency, counts per sign
struct Text { w: Vec<[u16; 2]>, inv: Vec<f64>, cnt: Vec<f64>, class: Vec<u8> }
/// P(new | x, b, c) with the oldest letter x last in memory: p[new + K c + K^2 b][x]; q is the same without x
struct Model { p: Vec<[f32; K]>, q: Vec<f32> }
#[inline] fn at(b: usize, c: usize, new: usize) -> usize { (b * K + c) * K + new }
impl Model {
    fn new(lm: &Lm) -> Model {
        let n = K * K * K; let p: Vec<[f32; K]> = (0..n).map(|i| std::array::from_fn(|x| lm.l[x * n + i].exp2() as f32)).collect();
        let q = p.iter().map(|r| r.iter().zip(&lm.p1).map(|(a, b)| a * *b as f32).sum()).collect(); Model { p, q }
    }
}
/// the prefix + suffix cut; words of the many-sign test cipher say themselves where to cut ("12.7")
fn units(w: &str, suf: &[&str]) -> Vec<String> { w.split_once('.').map_or_else(|| ps_units(w, suf), |(a, b)| vec![format!("{a}-"), format!("-{b}")]) }
/// signs numbered from the training words; words with a sign seen once are left out
fn text(words: &[String], vi: &HashMap<String, usize>, freq: &HashMap<&String, usize>, total: usize) -> Text {
    let suf = suffixes(); let mut t = Text { w: vec![], inv: vec![], cnt: vec![0.0; vi.len()], class: vec![0; vi.len()] };
    for (u, &i) in vi { t.class[i] = if u.ends_with('-') { 0 } else if u.starts_with('-') { 1 } else { 2 }; }
    for w in words {
        let u: Vec<Option<&usize>> = units(w, &suf).iter().map(|x| vi.get(x)).collect(); if u.contains(&None) { continue; }
        let u: Vec<u16> = u.into_iter().map(|x| *x.unwrap() as u16).collect(); for &x in &u { t.cnt[x as usize] += 1.0; }
        t.w.push(if u.len() == 2 { [u[0], u[1]] } else { [NONE, u[0]] }); t.inv.push(total as f64 / freq[w] as f64);
    }
    t
}
/// share of its letter's signs that each sign takes, front, back and single signs apart
fn emission(t: &Text, key: &[u8]) -> Vec<f64> {
    let mut s = vec![0.0; 3 * K]; for (i, &k) in key.iter().enumerate() { s[t.class[i] as usize * K + k as usize] += t.cnt[i]; }
    key.iter().enumerate().map(|(i, &k)| t.cnt[i] / s[t.class[i] as usize * K + k as usize].max(1.0)).collect()
}
/// log2 P(text | key) - log2 P(text | all nulls); a kept word looks back at most `dm` words for the kept word before it
fn score_d(t: &Text, m: &Model, key: &[u8], em: &[f64], eps: f64, dm: usize) -> f64 {
    let n = t.w.len() + 2; let e = (b'e' - b'a') as usize;
    let mut a = vec![[e, e]; 2]; a.extend(t.w.iter().map(|w| [if w[0] == NONE { K } else { key[w[0] as usize] as usize }, key[w[1] as usize] as usize]));
    let mut f = vec![[0f64; D + 1]; n]; f[1][1] = 1.0; let (mut scale, mut pe) = (0.0, [1.0; D + 1]);
    for d in 1..=D { pe[d] = if d == 1 { 1.0 - eps } else { pe[d - 1] * eps }; }
    for i in 2..n {
        let w = t.w[i - 2]; let two = w[0] != NONE; let first = if two { a[i][0] } else { a[i][1] };
        let emit = em[w[1] as usize] * if two { em[w[0] as usize] } else { 1.0 } * t.inv[i - 2];
        for d in 1..=dm.min(i - 1) {
            let j = i - d; let [b, c] = a[j]; let mut s = 0.0;
            if b < K { let row = &m.p[at(b, c, first)]; for d2 in 1..=dm.min(j) { s += f[j][d2] * row[a[j - d2][1]] as f64; }
                if two { s *= m.p[at(c, first, a[i][1])][b] as f64; }
            } else { for d2 in 1..=dm.min(j) { let x = a[j - d2][1]; s += f[j][d2] * m.q[at(x, c, first)] as f64 * if two { m.p[at(c, first, a[i][1])][x] as f64 } else { 1.0 }; } }
            f[i][d] = s * emit * pe[d];
        }
        if i % 16 == 0 {
            let lo = i + 1 - D.min(i); let z: f64 = f[lo..=i].iter().flatten().sum(); if z == 0.0 { return -1e18; }
            for g in &mut f[lo..=i] { for x in g { *x /= z; } } scale += z.log2();
        }
    }
    scale + (0..dm).map(|q| f[n - 1 - q].iter().sum::<f64>() * eps.powi(q as i32)).sum::<f64>().log2()
}
fn score(t: &Text, m: &Model, key: &[u8], em: &[f64], eps: f64) -> f64 { score_d(t, m, key, em, eps, D) }
fn total(t: &Text, m: &Model, key: &[u8]) -> f64 { score(t, m, key, &emission(t, key), EPS) }
/// the search looks back less far, which is quicker
fn quick(t: &Text, m: &Model, key: &[u8]) -> f64 { score_d(t, m, key, &emission(t, key), EPS, 3) }
/// first key: signs of each class dealt to letters by frequency, several signs to a common letter
fn start(t: &Text, p1: &[f64], rng: &mut Rng) -> Vec<u8> {
    let mut key = vec![0u8; t.cnt.len()];
    for cl in 0..3 {
        let mut s: Vec<usize> = (0..key.len()).filter(|&i| t.class[i] == cl).collect(); s.sort_by(|&a, &b| t.cnt[b].total_cmp(&t.cnt[a]));
        let n: f64 = s.iter().map(|&i| t.cnt[i]).sum(); let mut room: Vec<f64> = p1.iter().map(|p| p * n * (0.7 + 0.6 * rng.unit())).collect();
        for i in s { let l = (0..K).max_by(|&a, &b| room[a].total_cmp(&room[b])).unwrap(); key[i] = l as u8; room[l] -= t.cnt[i]; }
    }
    key
}
fn solve(t: &Text, m: &Model, p1: &[f64], mut key: Vec<u8>, steps: usize, t0: f64, rng: &mut Rng) -> (f64, Vec<u8>) {
    let nu = key.len(); let mut s = quick(t, m, &key); let mut best = (s, key.clone());
    for step in 0..steps {
        let temp = t0 * (1.0f64 / t0).powf(step as f64 / steps as f64);
        let (i, old) = (rng.below(nu), key.clone());
        if rng.unit() < 0.5 { key[i] = rng.pick(p1) as u8; } else { let j = rng.below(nu); if t.class[j] != t.class[i] { continue; } key.swap(i, j); }
        if key == old { continue; }
        let n = quick(t, m, &key);
        if n >= s || rng.unit() < ((n - s) / temp).exp() { s = n; if s > best.0 { best = (s, key.clone()); } } else { key = old; }
    }
    best
}
fn polish(t: &Text, m: &Model, mut best: (f64, Vec<u8>)) -> (f64, Vec<u8>) {
    let nu = best.1.len();
    loop {
        let before = best.0;
        for i in 0..nu { for l in 0..K as u8 { let mut k = best.1.clone(); if k[i] == l { continue; } k[i] = l; let n = total(t, m, &k); if n > best.0 + 1e-6 { best = (n, k); } } }
        for i in 0..nu { for j in 0..i { if t.class[i] == t.class[j] && best.1[i] != best.1[j] { let mut k = best.1.clone(); k.swap(i, j); let n = total(t, m, &k); if n > best.0 + 1e-6 { best = (n, k); } } } }
        if best.0 < before + 1.0 { return best; }
    }
}
struct Job { name: String, pages: Pages, lm: &'static str, truth: Option<HashMap<String, usize>> }
fn jobs(dt: &Data, shares: &[f64]) -> Vec<Job> {
    let mut v = Vec::new();
    for (lang, plain, lm) in [("Latin", dt.lat2(), "Lat-1st"), ("Italian", dt.ita2(), "Ita-70%")] { for hom in [false, true] {
        let base = verbose2(plain, dt.n_tok, hom, &mut Rng(49 + hom as u64)); let fr = freq_order(&letters(plain));
        let mut tm = HashMap::new();
        for (c, us) in homophone_table(&fr, &owned(&PRE), hom) { for x in us { tm.insert(format!("{x}-"), (c as u8 - b'a') as usize); } }
        for (c, us) in homophone_table(&fr, &owned(&SUFS), hom) { for x in us { tm.insert(format!("-{x}"), (c as u8 - b'a') as usize); } }
        for &p in shares { v.push(Job { name: format!("{lang} {} {:2.0}% nulls", if hom { "homophonic" } else { "plain     " }, 100.0 * p), pages: paginate(&with_nulls(&base, p, dt.n_tok, &mut Rng(5700 + (100.0 * p) as u64))), lm, truth: Some(tm.clone()) }); }
    }
    }
    let ger = &dt.ger[(dt.ger.len() as f64 * 0.7) as usize..];
    for (lang, plain, lm) in [("Latin", dt.lat2(), "Lat-1st"), ("Italian", dt.ita2(), "Ita-70%"), ("German", ger, "Ger-70%")] { for k in [4, 8] { // k signs a letter, used 1 : 1/2 : 1/3 ...
        let lt: Vec<u8> = letters(plain).bytes().map(|b| b - b'a').collect(); let mut rng = Rng(571); let use_: Vec<f64> = (1..=k).map(|x| 1.0 / x as f64).collect();
        let base: Vec<String> = lt.chunks_exact(2).take(dt.n_tok).map(|c| { let mut s = |l: u8| l as usize * k + rng.pick(&use_); let (a, b) = (s(c[0]), s(c[1])); format!("{a}.{b}") }).collect();
        let tm: HashMap<String, usize> = (0..k * K).flat_map(|i| [(format!("{i}-"), i / k), (format!("-{i}"), i / k)]).collect();
        for &p in shares { v.push(Job { name: format!("{lang} {k}-sign     {:2.0}% nulls", 100.0 * p), pages: paginate(&with_nulls(&base, p, dt.n_tok, &mut Rng(5700 + (100.0 * p) as u64))), lm, truth: Some(tm.clone()) }); }
    } }
    v
}
/// words of the training and test pages, and the sign list of the training part
fn split(j: &Job, words: usize) -> (Text, Text, HashMap<String, usize>) {
    let suf = suffixes(); let (tr, te) = train_test(&j.pages);
    let cut = |p: Pages| { let mut c: Vec<String> = p.concat(); c.truncate(words); c }; let (tr, te) = (cut(tr), cut(te));
    let vi = vocab_f(&vec![tr.clone()], &|w: &str| units(w, &suf)); let f = counter(tr.iter().chain(&te)); let n = tr.len() + te.len();
    (text(&tr, &vi, &f, n), text(&te, &vi, &f, n), vi)
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let mut dt = Data::load(&a[1]);
    let g = lm_entry(&dt.ger[..(dt.ger.len() as f64 * 0.7) as usize]); dt.lms.insert("Ger-70%", g);
    let arg = |k: &str, d: usize| a.iter().find_map(|x| x.strip_prefix(k)).map_or(d, |x| x.parse().unwrap());
    let words = arg("words=", 5000); let only = a.iter().find_map(|x| x.strip_prefix("only="));
    if a[2] == "truth" {
        println!("bits per word above 'all nulls', first {words} training words: the true key, the true key with half its signs shuffled, frequency-matched keys (best of 20)");
        for j in jobs(&dt, &[0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6]) {
            let (t, _, vi) = split(&j, words); let lm = &dt.lms[j.lm]; let m = Model::new(lm); let mut rng = Rng(57);
            let mut k = vec![4u8; vi.len()]; for (u, &i) in &vi { k[i] = *j.truth.as_ref().unwrap().get(u).unwrap_or(&4) as u8; }
            let mut h = k.clone(); for cl in 0..2 { let s: Vec<usize> = (0..k.len()).filter(|&i| t.class[i] == cl && rng.unit() < 0.5).collect(); let mut l: Vec<u8> = s.iter().map(|&i| k[i]).collect(); rng.shuffle(&mut l); for (i, l) in s.iter().zip(l) { h[*i] = l; } }
            let r = (0..20).map(|_| total(&t, &m, &start(&t, &lm.p1, &mut rng))).fold(f64::MIN, f64::max); let n = t.w.len() as f64;
            println!("{:34} {:+.3}  {:+.3}  {:+.3}", j.name, total(&t, &m, &k) / n, total(&t, &m, &h) / n, r / n);
        }
        return;
    }
    let (part, nparts) = part_arg(a.get(3)); let (restarts, steps) = (arg("restarts=", 20), arg("steps=", 40000));
    let mut js = jobs(&dt, &[0.0, 0.1, 0.2, 0.3, 0.4, 0.5]);
    let neg = paginate(&dt.nonsense_lines(&mut Rng(11)).concat()[..dt.n_tok]);
    for lm in ["Latin", "Italian", "German"] {
        js.push(Job { name: format!("nonsense, as {lm}"), pages: neg.clone(), lm, truth: None });
        js.push(Job { name: format!("VOYNICH B, as {lm}"), pages: dt.vb.clone(), lm, truth: None });
        js.push(Job { name: format!("VOYNICH A, as {lm}"), pages: dt.va.clone(), lm, truth: None });
    }
    for (q, j) in js.iter().filter(|j| only.map_or(true, |o| j.name.contains(o))).enumerate() {
        if q % nparts != part { continue; }
        let (t, te, vi) = split(j, words); let lm = &dt.lms[j.lm]; let m = Model::new(lm); let n = t.w.len() as f64;
        let tk = j.truth.as_ref().map(|tm| { let mut k = vec![4u8; vi.len()]; for (u, &i) in &vi { k[i] = *tm.get(u).unwrap_or(&4) as u8; } k });
        let mut runs: Vec<(f64, Vec<u8>)> = (0..restarts).map(|r| { let mut rng = Rng(570 + r as u64); let k = start(&t, &lm.p1, &mut rng); solve(&t, &m, &lm.p1, k, steps, arg("t0=", 50) as f64, &mut rng) }).collect();
        runs.sort_by(|a, b| b.0.total_cmp(&a.0)); let share = |key: &[u8]| tk.as_ref().map(|k| (0..k.len()).filter(|&i| k[i] == key[i]).map(|i| t.cnt[i]).sum::<f64>() / t.cnt.iter().sum::<f64>());
        let hit = if tk.is_some() { format!(", {} of {restarts} found it", runs.iter().filter(|r| share(&r.1).unwrap() > 0.6).count()) } else { String::new() };
        runs[0] = polish(&t, &m, runs[0].clone()); let key = &runs[0].1; let em = emission(&t, key);
        // word order on unseen pages: score in order against the mean of 10 shuffles
        let real = score(&te, &m, key, &em, EPS); let mut rng = Rng(5777); let nt = te.w.len();
        let sh: f64 = (0..10).map(|_| { let mut o: Vec<usize> = (0..nt).collect(); rng.shuffle(&mut o); score(&Text { w: o.iter().map(|&i| te.w[i]).collect(), inv: o.iter().map(|&i| te.inv[i]).collect(), cnt: vec![], class: vec![] }, &m, key, &em, EPS) }).sum::<f64>() / 10.0;
        let right = tk.as_ref().map_or(String::new(), |k| format!(" | signs right {:3.0}%, true key {:+.3}", 100.0 * share(key).unwrap(), total(&t, &m, k) / n));
        println!("{:34} {:3} signs | best {:+.3} (next runs {}{hit}) | unseen pages {:+.3}, word order {:+.3}{right}", j.name, key.len(), runs[0].0 / n, runs[1..].iter().take(4).map(|r| format!("{:+.3}", r.0 / n)).collect::<Vec<_>>().join(" "), real / nt as f64, (real - sh) / nt as f64);
    }
}
