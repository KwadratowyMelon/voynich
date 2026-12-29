//! Round 52, the Kober test: do word endings depend on each other across a gap? In Latin and Italian an adjective
//! agrees with its noun, so endings go together even one word apart. Voynich's words are linked to their neighbours
//! (Rounds 13-21), and neighbour links alone leak into distance 2. So the null keeps them.
//!
//! Classes: a word's ending = its last k letters (the 14 commonest, else "other"), its start = its first k letters.
//! Pairs: words i and i+d of one line, the line's first and last word left out (they have habits of their own), and
//! pairs of the same or one-edit words left out of the information scores (copying is counted on its own).
//! Null "order": the inner words of each line in random order (keeps what each line contains).
//! Null "chain": inner words in an order drawn from a maximum-entropy model that keeps what each line contains AND the
//!   counts of neighbouring ending-ending, ending-start, start-start and start-ending pairs, of same/one-edit
//!   neighbours, and of the classes next to the line's edges. Excess at distance 2 or 3 over this null is structure
//!   that neighbour habits do not produce.
//! Scores, observed minus null mean, with z: information (millibits) ending-ending and ending-start; the share of pairs
//! with the same ending; the share of same/one-edit pairs.
//! Main score, "misfit": how far the pair table lies from the null's mean table (Kullback-Leibler, millibits), against
//! the same number for null draws. Unlike the information score it can only grow when pairs depart from the null; the
//! information score can fall when agreement is planted on a table that starts out avoiding equal endings.
//! Self-check: "NULL DRAW" is a text drawn from Voynich B's own chain null; it must score about 0. "PLANTED" is that
//! draw with agreement added at distance 2, the same size as a given share of the pairs; it shows what the test can see.
//! "strict" closes two loopholes: the chain null also keeps each class's place along the line (five stretches, not only
//! the two edge slots), and pairs of words that look alike (more than half the letters shared, by edit distance) are
//! left out along with the one-edit pairs.
//! "calib=N" (only this is run then): the mean of the six distance-2 misfit scores (end-end and end-start at k = 1, 2, 3)
//! for Voynich B, and for N texts drawn from its own two-letter chain null, each refitted from scratch: how often does a
//! text with nothing but neighbour habits score as high?
//!   With "bygroup" the null texts come from separate chain nulls for each section-and-scribe group of B (groups under
//!   1,500 words pooled): can a mix of parts with different neighbour habits explain the score?
//! "texts=<folder>": the same mean for every text file of a folder (many texts from one generator setting).
//! Usage: kober <data_dir> [k=2] [draws=200] [strict] [calib=N [bygroup]] [texts=<folder>] [only=<text name part>]
use solver::{setup::*, *};
use std::collections::HashMap;
use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};

const C: usize = 15;
type T4 = [[[f64; C]; C]; 4]; // EE, ES, SS, SE
struct Ln { e: Vec<usize>, s: Vec<usize>, rep: Vec<u8> } // rep[a*n+b]: 0 different, 1 one edit, 2 same, 3 alike (strict)
struct W { p: T4, rep: [f64; 4], pos: [[[f64; C]; 2]; P] } // pos[place][E or S][class]

fn classes(ls: &[Vec<String>], k: usize, end: bool) -> (Vec<Vec<usize>>, Vec<String>) {
    let key = |w: &String| -> String { let c: Vec<char> = w.chars().collect(); if end { c[c.len().saturating_sub(k)..].iter().collect() } else { c[..k.min(c.len())].iter().collect() } };
    let mut mc = most_common(&ls.iter().flatten().map(key).collect::<Vec<_>>());
    mc.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let names: Vec<String> = mc.iter().take(C - 1).map(|x| x.0.clone()).chain(["other".into()]).collect();
    let ix: HashMap<&String, usize> = names[..names.len() - 1].iter().enumerate().map(|(i, n)| (n, i)).collect();
    (ls.iter().map(|l| l.iter().map(|w| *ix.get(&key(w)).unwrap_or(&(C - 1))).collect()).collect(), names)
}
fn build(ls: &[Vec<String>], k: usize) -> (Vec<Ln>, Vec<String>) {
    let ls: Vec<Vec<String>> = ls.iter().filter(|l| l.len() >= 5).cloned().collect();
    let ((e, names), (s, _)) = (classes(&ls, k, true), classes(&ls, k, false));
    (ls.iter().zip(e).zip(s).map(|((l, e), s)| {
        let n = l.len();
        let rep = (0..n * n).map(|i| { let (a, b) = (&l[i / n], &l[i % n]); if a == b { 2 } else if lev(a, b) == 1 { 1 } else if strict() && 2 * dist(a, b) < a.chars().count().max(b.chars().count()) { 3 } else { 0 } }).collect();
        Ln { e, s, rep }
    }).collect(), names)
}
fn edge(l: &Ln, a: usize, b: usize, w: &W) -> f64 {
    w.p[0][l.e[a]][l.e[b]] + w.p[1][l.e[a]][l.s[b]] + w.p[2][l.s[a]][l.s[b]] + w.p[3][l.s[a]][l.e[b]] + w.rep[l.rep[a * l.e.len() + b] as usize]
}
fn site(l: &Ln, o: &[usize], i: usize, w: &W) -> f64 { // position terms of slot i
    let n = o.len(); let mut t = 0.0;
    for h in places(i, n).into_iter().flatten() { t += w.pos[h][0][l.e[o[i]]] + w.pos[h][1][l.s[o[i]]]; }
    t
}
fn sweep(ls: &[Ln], ord: &mut [Vec<usize>], w: &W, times: usize, r: &mut Rng) {
    for (l, o) in ls.iter().zip(ord) {
        let n = o.len();
        for _ in 0..times * (n - 2) {
            let (mut i, mut j) = (1 + r.below(n - 2), 1 + r.below(n - 2));
            if i == j { continue; }
            if i > j { std::mem::swap(&mut i, &mut j); }
            let local = |o: &[usize]| {
                let mut t = edge(l, o[i - 1], o[i], w) + edge(l, o[i], o[i + 1], w) + edge(l, o[j], o[j + 1], w) + site(l, o, i, w) + site(l, o, j, w);
                if j > i + 1 { t += edge(l, o[j - 1], o[j], w); }
                t
            };
            let a = local(o); o.swap(i, j); let b = local(o);
            if b < a && r.unit() >= (b - a).exp() { o.swap(i, j); }
        }
    }
}
/// neighbour and edge-slot counts that the chain null keeps
fn counts(ls: &[Ln], ord: &[Vec<usize>]) -> W {
    let mut c = W { p: [[[0.0; C]; C]; 4], rep: [0.0; 4], pos: [[[0.0; C]; 2]; P] };
    for (l, o) in ls.iter().zip(ord) {
        let n = o.len();
        for q in o.windows(2) {
            let (a, b) = (q[0], q[1]);
            c.p[0][l.e[a]][l.e[b]] += 1.0; c.p[1][l.e[a]][l.s[b]] += 1.0; c.p[2][l.s[a]][l.s[b]] += 1.0; c.p[3][l.s[a]][l.e[b]] += 1.0;
            c.rep[l.rep[a * n + b] as usize] += 1.0;
        }
        for i in 1..n - 1 { for h in places(i, n).into_iter().flatten() { c.pos[h][0][l.e[o[i]]] += 1.0; c.pos[h][1][l.s[o[i]]] += 1.0; } }
    }
    c
}
fn mi_mb(t: &[[f64; C]; C]) -> f64 {
    let n: f64 = t.iter().flatten().sum();
    let r: Vec<f64> = t.iter().map(|x| x.iter().sum()).collect();
    let c: Vec<f64> = (0..C).map(|j| t.iter().map(|x| x[j]).sum()).collect();
    let mut m = 0.0;
    for i in 0..C { for j in 0..C { if t[i][j] > 0.0 { m += t[i][j] / n * (t[i][j] * n / (r[i] * c[j])).log2(); } } }
    1000.0 * m
}
const D: usize = 4;
type Tab = [[f64; C]; C];
fn misfit(o: &Tab, e: &Tab) -> f64 {
    let (no, ne): (f64, f64) = (o.iter().flatten().sum(), e.iter().flatten().map(|x| x + 0.05).sum());
    1000.0 * o.iter().flatten().zip(e.iter().flatten()).filter(|x| *x.0 > 0.0).map(|(o, e)| o / no * (o / no / ((e + 0.05) / ne)).log2()).sum::<f64>()
}
const P: usize = 5; // stretches of the line
static STRICT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
fn strict() -> bool { *STRICT.get().unwrap_or(&false) }
/// which place terms slot i of n carries
fn places(i: usize, n: usize) -> [Option<usize>; 2] {
    if strict() { [Some(((i - 1) * P / (n - 2)).min(P - 1)), None] } else { [(i == 1).then_some(0), (i == n - 2).then_some(1)] }
}
fn dist(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut p: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut c = vec![i + 1];
        for (j, cb) in b.iter().enumerate() { c.push((p[j + 1] + 1).min(c[j] + 1).min(p[j] + (ca != cb) as usize)); }
        p = c;
    }
    p[b.len()]
}
/// per distance 1..=D: [information E-E, information E-S, share same ending %, share same/one-edit %], and the E-E tables
fn score(ls: &[Ln], ord: &[Vec<usize>]) -> ([[f64; 4]; D], Vec<Tab>) {
    let mut out = [[0.0; 4]; D]; let mut tabs = Vec::new();
    for d in 1..=D {
        let (mut ee, mut es) = ([[0.0; C]; C], [[0.0; C]; C]);
        let (mut n, mut nr, mut same, mut nn) = (0.0, 0.0, 0.0, 0.0);
        for (l, o) in ls.iter().zip(ord) {
            let m = o.len();
            for i in 1..(m - 1).saturating_sub(d) {
                let (a, b) = (o[i], o[i + d]); n += 1.0;
                if l.rep[a * m + b] > 0 { nr += 1.0; continue; }
                ee[l.e[a]][l.e[b]] += 1.0; es[l.e[a]][l.s[b]] += 1.0; nn += 1.0;
                if l.e[a] == l.e[b] && l.e[a] < C - 1 { same += 1.0; }
            }
        }
        out[d - 1] = [mi_mb(&ee), mi_mb(&es), 100.0 * same / nn, 100.0 * nr / n];
        tabs.push(ee); tabs.push(es);
    }
    (out, tabs)
}
fn zero() -> W { W { p: [[[0.0; C]; C]; 4], rep: [0.0; 4], pos: [[[0.0; C]; 2]; P] } }
fn fit(ls: &[Ln], start: &[Vec<usize>], r: &mut Rng) -> (W, Vec<Vec<usize>>) {
    let obs = counts(ls, start);
    let (mut w, mut ord) = (zero(), start.to_vec());
    for it in 0..150 {
        let mut m = zero(); const A: usize = 4;
        for _ in 0..A {
            sweep(ls, &mut ord, &w, 2, r);
            let c = counts(ls, &ord);
            for t in 0..4 { for i in 0..C { for j in 0..C { m.p[t][i][j] += c.p[t][i][j] / A as f64; } } }
            for i in 0..4 { m.rep[i] += c.rep[i] / A as f64; }
            for h in 0..P { for t in 0..2 { for i in 0..C { m.pos[h][t][i] += c.pos[h][t][i] / A as f64; } } }
        }
        let lr = if it < 50 { 0.4 } else { 0.4 * 50.0 / it as f64 };
        let up = |w: &mut f64, o: f64, m: f64| *w = (*w + lr * ((o + 1.0) / (m + 1.0)).ln()).clamp(-6.0, 6.0);
        for t in 0..4 { for i in 0..C { for j in 0..C { up(&mut w.p[t][i][j], obs.p[t][i][j], m.p[t][i][j]); } } }
        for i in 0..4 { up(&mut w.rep[i], obs.rep[i], m.rep[i]); }
        for h in 0..P { for t in 0..2 { for i in 0..C { up(&mut w.pos[h][t][i], obs.pos[h][t][i], m.pos[h][t][i]); } } }
    }
    (w, ord)
}
struct Null { mean: [[f64; 4]; D], sd: [[f64; 4]; D], tab2: [[f64; C]; C], tab2sq: [[f64; C]; C], mt: Vec<Tab>, mm: Vec<f64>, ms: Vec<f64> }
fn draw(ls: &[Ln], ord: &mut Vec<Vec<usize>>, w: &W, draws: usize, r: &mut Rng) -> Null {
    let mut xs = Vec::new(); let mut all: Vec<Vec<Tab>> = Vec::new(); let (mut t2, mut t2q) = ([[0.0; C]; C], [[0.0; C]; C]);
    sweep(ls, ord, w, 30, r);
    for _ in 0..draws {
        sweep(ls, ord, w, 8, r);
        let (s, t) = score(ls, ord);
        for i in 0..C { for j in 0..C { t2[i][j] += t[2][i][j] / draws as f64; t2q[i][j] += t[2][i][j].powi(2) / draws as f64; } }
        xs.push(s); all.push(t);
    }
    let n = draws as f64; let (mut mean, mut sd) = ([[0.0; 4]; D], [[0.0; 4]; D]);
    for d in 0..D { for q in 0..4 {
        mean[d][q] = xs.iter().map(|x| x[d][q]).sum::<f64>() / n;
        sd[d][q] = (xs.iter().map(|x| (x[d][q] - mean[d][q]).powi(2)).sum::<f64>() / (n - 1.0)).sqrt();
    } }
    // misfit: the mean table comes from the odd draws, the spread from the even ones
    let (mut mt, mut mm, mut ms) = (Vec::new(), Vec::new(), Vec::new());
    for x in 0..2 * D {
        let mut m = [[0.0; C]; C]; let h = all.iter().skip(1).step_by(2).count() as f64;
        for t in all.iter().skip(1).step_by(2) { for i in 0..C { for j in 0..C { m[i][j] += t[x][i][j] / h; } } }
        let v: Vec<f64> = all.iter().step_by(2).map(|t| misfit(&t[x], &m)).collect();
        let a = v.iter().sum::<f64>() / v.len() as f64;
        mt.push(m); mm.push(a); ms.push((v.iter().map(|y| (y - a).powi(2)).sum::<f64>() / (v.len() - 1) as f64).sqrt());
    }
    Null { mean, sd, tab2: t2, tab2sq: t2q, mt, mm, ms }
}
fn ident(ls: &[Ln]) -> Vec<Vec<usize>> { ls.iter().map(|l| (0..l.e.len()).collect()).collect() }
fn report(name: &str, ls: &[Ln], names: &[String], obs: &[Vec<usize>], draws: usize, r: &mut Rng) -> (String, Vec<Vec<usize>>) {
    let (so, to) = score(ls, obs);
    let n0 = draw(ls, &mut obs.to_vec(), &zero(), draws, r);
    let (w, mut ord) = fit(ls, obs, r);
    let n1 = draw(ls, &mut ord, &w, draws, r);
    let words: usize = obs.iter().map(|o| o.len()).sum();
    let mut s = format!("{name}: {} lines, {words} words\n", ls.len());
    for (nm, nl) in [("order", &n0), ("chain", &n1)] { for d in 0..D {
        s += &format!("  vs {nm} d={}", d + 1);
        for (q, lab) in ["end-end", "end-start", "same end %", "copy %"].iter().enumerate() {
            s += &format!(" | {lab} {:6.2} {:+6.2} z {:+5.1}", so[d][q], so[d][q] - nl.mean[d][q], (so[d][q] - nl.mean[d][q]) / nl.sd[d][q].max(1e-9));
        }
        for (x, lab) in ["misfit end-end", "misfit end-start"].iter().enumerate() {
            let y = 2 * d + x; let v = misfit(&to[y], &nl.mt[y]) - nl.mm[y];
            s += &format!(" | {lab} {v:+6.2} z {:+5.1}", v / nl.ms[y]);
        }
        s += "\n";
    } }
    let mut cells: Vec<(f64, String)> = Vec::new();
    for i in 0..names.len() - 1 { for j in 0..names.len() - 1 {
        let (m, v) = (n1.tab2[i][j], (n1.tab2sq[i][j] - n1.tab2[i][j].powi(2)).max(0.25));
        cells.push(((to[2][i][j] - m) / v.sqrt(), format!("-{}..-{} {:.0}/{m:.0}", names[i], names[j], to[2][i][j])));
    } }
    cells.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    s += &format!("  strongest at d=2 (seen/chain null): {}\n", cells.iter().take(6).map(|c| format!("{} (z {:.1})", c.1, c.0)).collect::<Vec<_>>().join(", "));
    (s, ord)
}
/// swap words inside lines so that a share of the distance-2 pairs gets the same ending, where the line allows it
fn plant(ls: &[Ln], ord: &[Vec<usize>], share: f64, r: &mut Rng) -> Vec<Vec<usize>> {
    ls.iter().zip(ord).map(|(l, o)| { let mut o = o.clone(); let n = o.len();
        for i in 1..(n - 1).saturating_sub(2) { if r.unit() < share {
            if let Some(j) = (1..n - 1).find(|&j| j != i && j != i + 2 && l.e[o[j]] == l.e[o[i]] && l.rep[o[j] * n + o[i]] == 0) { o.swap(i + 2, j); }
        } } o }).collect()
}

/// mean distance-2 misfit over end-end and end-start at k = 1, 2, 3
fn six(ls: &[Vec<String>], draws: usize, r: &mut Rng) -> (f64, Vec<f64>) {
    let mut v = Vec::new();
    for k in 1..=3 {
        let (ln, _) = build(ls, k); let o = ident(&ln);
        let (_, to) = score(&ln, &o);
        let (w, mut ord) = fit(&ln, &o, r);
        let nl = draw(&ln, &mut ord, &w, draws, r);
        for y in [2, 3] { v.push(misfit(&to[y], &nl.mt[y]) - nl.mm[y]); }
    }
    (v.iter().sum::<f64>() / 6.0, v)
}
fn six_all(texts: &[Vec<Vec<String>>], draws: usize) -> Vec<(f64, Vec<f64>)> {
    let (next, out) = (AtomicUsize::new(0), Mutex::new(vec![(0.0, Vec::new()); texts.len()]));
    std::thread::scope(|sc| { for _ in 0..3 { sc.spawn(|| loop {
        let j = next.fetch_add(1, Ordering::SeqCst); if j >= texts.len() { break; }
        let x = six(&texts[j], draws, &mut Rng(5300 + j as u64)); out.lock().unwrap()[j] = x;
    }); } });
    let out = out.into_inner().unwrap();
    out
}
fn calib(groups: &[Vec<Vec<String>>], n: usize, draws: usize) {
    let groups: Vec<Vec<Vec<String>>> = groups.iter().map(|g| g.iter().filter(|l| l.len() >= 5).cloned().collect()).collect();
    let mut r = Rng(5250);
    let mut texts: Vec<Vec<Vec<String>>> = vec![Vec::new(); n + 1];
    for g in &groups {
        texts[0].extend(g.iter().cloned());
        let (ln, _) = build(g, 2);
        let (w, mut ord) = fit(&ln, &ident(&ln), &mut r);
        for t in &mut texts[1..] { sweep(&ln, &mut ord, &w, 40, &mut r); t.extend(g.iter().zip(&ord).map(|(l, o)| o.iter().map(|&i| l[i].clone()).collect())); }
    }
    let out = six_all(&texts, draws);
    for (j, x) in out.iter().enumerate() { println!("{:16} mean {:+.2}   {}", if j == 0 { "Voynich B".into() } else { format!("null draw {j}") }, x.0, x.1.iter().map(|y| format!("{y:+.1}")).collect::<Vec<_>>().join(" ")); }
    let v: Vec<f64> = out[1..].iter().map(|x| x.0).collect(); let m = v.iter().sum::<f64>() / n as f64;
    let sd = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt();
    println!("null draws: mean {m:+.2}, sd {sd:.2}, {} of {n} as high as Voynich B ({:.1} sd above their mean)", v.iter().filter(|x| **x >= out[0].0).count(), (out[0].0 - m) / sd);
}

fn catmus(path: &str, lang: &str, n: usize) -> Vec<Vec<String>> {
    let txt = std::fs::read_to_string(path).unwrap();
    let ls: Vec<Vec<String>> = txt.lines().skip(1).filter_map(|x| {
        let f: Vec<&str> = x.split('\t').collect();
        if f.len() < 11 || f[3] != lang || f[6] != "prose" || f[7] != "MainZone" || !(f[8] == "DefaultLine" || f[8] == "default") { return None; }
        let l: Vec<String> = f[10].to_lowercase().split(|c: char| c.is_whitespace() || ".:;,?!/·‧".contains(c)).filter(|w| w.chars().any(|c| c.is_alphabetic() || c == '⁊')).map(String::from).collect();
        (l.len() >= 5).then_some(l)
    }).collect();
    let tot: usize = ls.iter().map(|l| l.len()).sum();
    let step = (tot as f64 / n as f64).max(1.0); // an even sample over all the manuscripts
    (0..).map(|i| (i as f64 * step) as usize).take_while(|&i| i < ls.len()).map(|i| ls[i].clone()).collect()
}
fn read_lines(p: &str) -> Vec<Vec<String>> {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{p}: {e}")).lines().map(|l| l.split_whitespace().map(String::from).collect()).collect()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = &a[1];
    let k: usize = a.get(2).map_or(2, |x| x.parse().unwrap());
    let draws: usize = a.get(3).map_or(200, |x| x.parse().expect("draws"));
    STRICT.set(a.iter().any(|x| x == "strict")).unwrap();
    let only = a.iter().find_map(|x| x.strip_prefix("only="));
    let dt = Data::load(d);
    let vb = dt.blines.clone();
    if let Some(f) = a.iter().find_map(|x| x.strip_prefix("texts=")) {
        let mut fs: Vec<String> = std::fs::read_dir(f).unwrap().flatten().map(|e| e.path().to_string_lossy().into_owned()).filter(|p| p.ends_with(".txt")).collect();
        fs.sort();
        let out = six_all(&fs.iter().map(|p| read_lines(p)).collect::<Vec<_>>(), draws);
        for (p, x) in fs.iter().zip(&out) { println!("{:24} mean {:+.2}   {}", std::path::Path::new(p).file_name().unwrap().to_string_lossy(), x.0, x.1.iter().map(|y| format!("{y:+.1}")).collect::<Vec<_>>().join(" ")); }
        return;
    }
    if let Some(n) = a.iter().find_map(|x| x.strip_prefix("calib=")) {
        let mut by: Vec<(String, Vec<Vec<String>>)> = Vec::new();
        if a.iter().any(|x| x == "bygroup") {
            for p in dt.pages.iter().filter(|p| p.v.get(&'L') == Some(&'B')) {
                let key = format!("section {} hand {}", p.v.get(&'I').unwrap_or(&'?'), p.v.get(&'H').unwrap_or(&'?'));
                let ls = p.lines.iter().filter(|l| l.kind == 'P').map(|l| l.words.iter().flatten().cloned().collect::<Vec<_>>()).filter(|l| !l.is_empty());
                match by.iter_mut().find(|b| b.0 == key) { Some(b) => b.1.extend(ls), None => by.push((key, ls.collect())) }
            }
            let size = |g: &Vec<Vec<String>>| g.iter().map(|l| l.len()).sum::<usize>();
            let (mut big, small): (Vec<_>, Vec<_>) = by.into_iter().partition(|b| size(&b.1) >= 1500);
            big.push(("pooled small groups".into(), small.into_iter().flat_map(|b| b.1).collect()));
            for b in &big { println!("group: {}, {} words", b.0, size(&b.1)); }
            by = big;
        } else { by.push(("all".into(), vb.clone())); }
        return calib(&by.into_iter().map(|b| b.1).collect::<Vec<_>>(), n.parse().unwrap(), draws);
    }
    let lens: Vec<usize> = vb.iter().map(|l| l.len()).collect();
    let n = dt.n_tok;
    let mut t: Vec<(String, Vec<Vec<String>>)> = vec![("Voynich B".into(), vb.clone()), ("Voynich A".into(), read_lines(&format!("{d}/A_lines.txt")))];
    let secs = |f: &dyn Fn(usize, &Page) -> bool| -> Vec<Vec<String>> { // parts of Voynich B, each fitted on its own
        dt.pages.iter().filter(|p| p.v.get(&'L') == Some(&'B')).enumerate().filter(|(i, p)| f(*i, p)).flat_map(|(_, p)| p.lines.iter()).filter(|l| l.kind == 'P')
            .map(|l| l.words.iter().flatten().cloned().collect::<Vec<_>>()).filter(|l| !l.is_empty()).collect() };
    t.push(("part of B: even pages".into(), secs(&|i, _| i % 2 == 0)));
    t.push(("part of B: odd pages".into(), secs(&|i, _| i % 2 == 1)));
    t.push(("part of B: stars section".into(), secs(&|_, p| p.v.get(&'I') == Some(&'S'))));
    t.push(("part of B: biological section".into(), secs(&|_, p| p.v.get(&'I') == Some(&'B'))));
    t.push(("part of B: the rest".into(), secs(&|_, p| !matches!(p.v.get(&'I'), Some('S' | 'B')))));
    for (nm, x) in [("Latin, Caesar", &dt.lat), ("Italian, Dante", &dt.ita), ("German, Goethe", &dt.ger)] {
        for (i, c) in x.chunks(n).enumerate().take(3) { if c.len() > n / 2 { t.push((format!("{nm}, part {}", i + 1), reflow(c, &lens))); } }
    }
    let la: Vec<usize> = t[1].1.iter().map(|l| l.len()).collect(); // the same languages at Voynich A's size: what can the test see there?
    let na: usize = la.iter().sum();
    for (nm, x) in [("Latin", &dt.lat), ("Italian", &dt.ita), ("German", &dt.ger)] { t.push((format!("{nm} at Voynich A's size"), reflow(&x[..na.min(x.len())], &la))); }
    for l in ["Latin", "Italian", "French", "Castilian", "Middle Dutch"] { t.push((format!("manuscripts, {l}"), catmus(&format!("{d}/catmus_lines.tsv"), l, n))); }
    for s in 0..2 { t.push((format!("self-citation nonsense {}", s + 1), dt.nonsense_lines(&mut Rng(11 + s)))); }
    for (nm, f) in [("generator, no junction habit", "jfit_nojunction"), ("generator, junction habit", "jfit_junction"), ("generator, hashed word classes", "gfit_grammar"), ("generator, spelling classes", "efit_grammar")] {
        let p = format!("{d}/gen/{f}.txt");
        if std::path::Path::new(&p).exists() { t.push((nm.into(), read_lines(&p))); } else { eprintln!("MISSING, skipped: {p}"); }
    }
    for (nm, x) in [("Latin", &dt.lat), ("Italian", &dt.ita)] { t.push((format!("two-letter cipher of {nm}"), reflow(&verbose2(x, n, false, &mut Rng(49)), &lens))); }
    let t: Vec<_> = t.into_iter().enumerate().filter(|(_, x)| only.map_or(true, |o| x.0.contains(o))).collect();
    let (next, out) = (AtomicUsize::new(0), Mutex::new(vec![String::new(); t.len()]));
    std::thread::scope(|sc| { for _ in 0..3 { sc.spawn(|| loop {
        let j = next.fetch_add(1, Ordering::SeqCst); if j >= t.len() { break; }
        let (i, (name, ls)) = &t[j];
        let mut r = Rng(5200 + *i as u64);
        let (ln, names) = build(ls, k);
        let (mut s, ord) = report(name, &ln, &names, &ident(&ln), draws, &mut r);
        if name == "Voynich B" {
            s += &report("NULL DRAW from Voynich B", &ln, &names, &ord, draws, &mut r).0;
            for p in [0.02, 0.05, 0.1, 0.2] { s += &report(&format!("PLANTED agreement, {:.0}% of distance-2 pairs, in that draw", 100.0 * p), &ln, &names, &plant(&ln, &ord, p, &mut r), draws, &mut r).0; }
        }
        eprintln!("done {name}");
        out.lock().unwrap()[j] = s;
    }); } });
    println!("endings and starts of {k} letters, {draws} draws per null; information in millibits, then observed minus null, then z\n");
    for s in out.into_inner().unwrap() { println!("{s}"); }
}
