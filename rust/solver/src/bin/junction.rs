//! Port of analysis/junction.py: can a line-wise copying generator with a word-junction habit reproduce Voynich B?
//! Each word is copied (maybe mutated) from recent lines; the scribe picks among C candidates with weight
//! J(prev last glyph -> candidate first glyph)^beta (J measured on Voynich B); line starts reset the habit; edge
//! habits weight line-first / line-last candidates, a-endings at line end written -am. Fitted: source, J, edge
//! ratios. Not fitted (they test the model): word-order gap, near repeats, topic, Zipf, h2, TTR.
//! Usage: junction <data_dir>
use solver::{gen::*, *};
use std::collections::HashMap;

const ENDS: [&str; 14] = ["aiin", "ain", "ar", "al", "am", "or", "ol", "om", "edy", "eedy", "ey", "eey", "dy", "y"];
fn ending(w: &str) -> &'static str { ENDS.iter().filter(|e| w.ends_with(*e)).fold(None, |b: Option<&&str>, e| if b.map_or(true, |b| e.len() > b.len()) { Some(e) } else { b }).map_or("other", |e| *e) }
fn first(w: &str) -> u8 { w.as_bytes()[0] }
fn last(w: &str) -> u8 { *w.as_bytes().last().unwrap() }

struct Habits { pairs: HashMap<(u8, u8), f64>, lastc: HashMap<u8, f64>, firstc: HashMap<u8, f64>, npairs: f64,
                fs_line: HashMap<u8, f64>, fs_all: HashMap<u8, f64>, el_line: HashMap<&'static str, f64>, el_all: HashMap<&'static str, f64>, nl: f64, nb: f64 }
fn add<K: std::hash::Hash + Eq>(m: &mut HashMap<K, f64>, k: K, c: f64) { *m.entry(k).or_insert(0.0) += c; }
fn g<K: std::hash::Hash + Eq>(m: &HashMap<K, f64>, k: &K) -> f64 { *m.get(k).unwrap_or(&0.0) }
impl Habits {
    fn new(bl: &[Vec<String>]) -> Habits {
        let mut h = Habits { pairs: HashMap::new(), lastc: HashMap::new(), firstc: HashMap::new(), npairs: 0.0, fs_line: HashMap::new(), fs_all: HashMap::new(),
                             el_line: HashMap::new(), el_all: HashMap::new(), nl: bl.len() as f64, nb: 0.0 };
        for l in bl { for p in l.windows(2) { add(&mut h.pairs, (last(&p[0]), first(&p[1])), 1.0); add(&mut h.lastc, last(&p[0]), 1.0); add(&mut h.firstc, first(&p[1]), 1.0); h.npairs += 1.0; } }
        for l in bl.iter().filter(|l| l.len() >= 2) { add(&mut h.fs_line, first(&l[0]), 1.0); add(&mut h.el_line, ending(l.last().unwrap()), 1.0); }
        for w in bl.iter().flatten() { add(&mut h.fs_all, first(w), 1.0); add(&mut h.el_all, ending(w), 1.0); h.nb += 1.0; }
        h
    }
    fn j(&self, x: u8, y: u8) -> f64 { (g(&self.pairs, &(x, y)) + 0.5) * self.npairs / ((g(&self.lastc, &x) + 1.0) * (g(&self.firstc, &y) + 1.0)) }
    fn s(&self, y: u8) -> f64 { (g(&self.fs_line, &y) / self.nl + 1e-4) / (g(&self.fs_all, &y) / self.nb + 1e-4) }
    fn e(&self, w: &str) -> f64 { let e = ending(w); (g(&self.el_line, &e) / self.nl + 1e-4) / (g(&self.el_all, &e) / self.nb + 1e-4) }
}

#[allow(clippy::too_many_arguments)]
fn generate_j(gn: &Gen, h: &Habits, n: usize, back: usize, p_mut: f64, p_run: f64, p_fresh: f64, seed_lines: &[Vec<String>], beta: f64, reset: bool, rng: &mut Rng) -> Vec<Vec<String>> {
    const C: usize = 12; const P_AM: f64 = 0.45;
    let mut lines = seed_lines.to_vec(); let seed: Vec<String> = seed_lines.concat();
    let (mut total, mut out, mut prev_last): (usize, Vec<Vec<String>>, Option<String>) = (0, Vec::new(), None);
    while total < n {
        let l = *rng.choice(&gn.lens);
        let src: Vec<String> = lines[lines.len().saturating_sub(back)..].concat();
        let (mut new, mut k): (Vec<String>, Option<usize>) = (Vec::new(), None);
        while new.len() < l {
            let cands: Vec<(usize, String)> = (0..C).map(|_| {
                let kk = match k { Some(k) if rng.unit() < p_run && k + 1 < src.len() => k + 1, _ => rng.below(src.len()) };
                let mut w = if rng.unit() < p_fresh { rng.choice(&seed).clone() } else { src[kk].clone() };
                while rng.unit() < p_mut { w = gn.mutate_learned(&w, rng); }
                (kk, w)
            }).collect();
            let prev: Option<&String> = if let Some(p) = new.last() { Some(p) } else if reset { None } else { prev_last.as_ref() };
            let wts: Vec<f64> = cands.iter().map(|(_, w)| {
                let mut x = prev.map_or(1.0, |p| h.j(last(p), first(w)).powf(beta));
                if new.is_empty() { x *= h.s(first(w)); }
                if new.len() == l - 1 { x *= h.e(w); }
                x
            }).collect();
            let (kk, mut w) = cands[rng.pick(&wts)].clone();
            k = Some(kk);
            let en = ending(&w);
            if new.len() == l - 1 && ["aiin", "ar", "al"].contains(&en) && rng.unit() < P_AM { w = format!("{}am", &w[..w.len() - en.len()]); }
            new.push(w);
        }
        prev_last = new.last().cloned(); total += l; lines.push(new.clone()); out.push(new);
    }
    out
}

fn excess(ps: &[(u8, u8)], rng: &mut Rng) -> f64 {
    let xs: Vec<u8> = ps.iter().map(|p| p.0).collect(); let mut ys: Vec<u8> = ps.iter().map(|p| p.1).collect();
    mi(ps) - (0..20).map(|_| { rng.shuffle(&mut ys); mi(&xs.iter().cloned().zip(ys.iter().cloned()).collect::<Vec<_>>()) }).sum::<f64>() / 20.0
}
fn junction(lines: &[Vec<String>], rng: &mut Rng) -> (f64, f64) {
    let mut ins: Vec<(u8, u8)> = lines.iter().flat_map(|l| l.windows(2).map(|p| (last(&p[0]), first(&p[1])))).collect();
    let acr: Vec<(u8, u8)> = lines.windows(2).filter(|p| !p[0].is_empty() && !p[1].is_empty()).map(|p| (last(p[0].last().unwrap()), first(&p[1][0]))).collect();
    rng.shuffle(&mut ins); ins.truncate(acr.len());
    (excess(&ins, rng), excess(&acr, rng))
}

fn main() {
    let d = std::env::args().nth(1).expect("usage: junction <data_dir>");
    let mut rng = Rng(11);
    let bl = b_lines(&parse_zl(&format!("{d}/ZL3b-n.txt")));
    let gn = Gen::new(&bl); let h = Habits::new(&bl);
    const N: usize = 20000;
    let s40 = &bl[..40];
    let mut rows: Vec<(String, Vec<Vec<String>>)> = vec![("Voynich B".into(), bl.clone()),
        ("self-citation, Round 3 settings".into(), gn.generate(N, 8, 0.7, 0.15, 0.03, s40, &mut rng))];
    for beta in [1.0, 2.0, 3.0] { rows.push((format!("junction habit beta={beta}"), generate_j(&gn, &h, N, 8, 0.7, 0.15, 0.03, s40, beta, true, &mut rng))); }
    rows.push(("junction beta=2, no line reset".into(), generate_j(&gn, &h, N, 8, 0.7, 0.15, 0.03, s40, 2.0, false, &mut rng)));
    rows.push(("junction beta=2, copy runs 0.45".into(), generate_j(&gn, &h, N, 8, 0.7, 0.45, 0.03, s40, 2.0, true, &mut rng)));
    rows.push(("junction beta=2, back 3 lines".into(), generate_j(&gn, &h, N, 3, 0.7, 0.15, 0.03, s40, 2.0, true, &mut rng)));
    println!("{:34}{:>9}{:>8}{:>9}{:>8} |{:>7}{:>7}{:>7}{:>7}{:>6}{:>6}{:>6}", "text", "junct in", "across", "p- start", "-am end", "GAP", "near", "topic", "zipf", "h2", "ttr", "wlen");
    for (name, lines) in &rows {
        let ws: Vec<String> = lines.concat().into_iter().take(N).collect();
        let (ji, ja) = junction(lines, &mut rng);
        let ls: Vec<&Vec<String>> = lines.iter().filter(|l| l.len() >= 4).collect();
        let ps = ls.iter().filter(|l| l[0].starts_with('p')).count() as f64 / ls.len() as f64;
        let am = ls.iter().filter(|l| l.last().unwrap().ends_with("am")).count() as f64 / ls.len() as f64;
        let s: HashMap<&str, f64> = stats(&ws, &mut rng).into_iter().collect();
        println!("{name:34}{ji:9.3}{ja:8.3}{:>9}{:>8} |{:7.3}{:7.3}{:7.3}{:7.2}{:6.2}{:6.3}{:6.2}", format!("{:.1}%", 100.0 * ps), format!("{:.1}%", 100.0 * am),
                 s["gap"], s["near"], s["topic"], s["zipf"], s["h2"], s["ttr"], s["wlen"]);
    }
}
