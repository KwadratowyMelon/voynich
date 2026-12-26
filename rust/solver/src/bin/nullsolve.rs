//! Port of analysis/nullsolve.py: solver-chosen nulls at line edges, four checks built in.
//!   pass 1: the Round 8 tagged key (saved linepos keys reused for Voynich and nonsense; solved afresh for controls)
//!   nulls : with that key fixed, a tagged unit type becomes NULL if deleting all its tokens raises the train 4-gram
//!           log-likelihood by more than the stream's average cost per character times the tokens deleted
//!   pass 2: re-solve the key on the train stream with the null types removed
//!   test  : decode TEST pages with nulls dropped; word order scored with the class-preserving shuffle
//! With "anywhere" as third argument (Round 34, TODO "nulls anywhere in the line"): untagged glyph units, any unit type
//! may become null, pass 1 is solved afresh, and word order is scored with a plain within-page shuffle. Known-answer
//! tests: Latin and Italian glyph ciphers with null glyphs b, j, z inserted between units anywhere in a word (1 in 10).
//! Usage (from analysis/, after linepos): nullsolve <data_dir> [k/n] [anywhere]
use solver::{dec::*, edges::*, letters::{solve, S, K}, setup::*, *};
use std::collections::{HashMap, HashSet};

fn enc(pg: &Pages, m: Model, vi: &HashMap<String, usize>, nulls: &HashSet<usize>) -> Vec<usize> {
    encode(pg, m, &suffixes(), vi).into_iter().filter(|u| !nulls.contains(u)).collect()
}
fn ll_sum(p: &[usize], l: &[f64]) -> f64 { (3..p.len()).map(|e| l[((p[e - 3] * K + p[e - 2]) * K + p[e - 1]) * K + p[e]]).sum() }

fn choose_nulls(u: &[usize], key: &[usize], edge: &[usize], l: &[f64]) -> HashSet<usize> {
    let p: Vec<usize> = u.iter().map(|&t| key[t]).collect();
    let h0 = -ll_sum(&p, l) / (p.len() - 3) as f64;
    let count = |t: usize| u.iter().filter(|&&x| x == t).count();
    let mut order: Vec<usize> = edge.to_vec(); order.sort_by_key(|&t| std::cmp::Reverse(count(t)));
    let mut mask = vec![true; u.len()]; let mut j = ll_sum(&p, l);
    let mut nulls = HashSet::new(); let mut improved = true;
    while improved {
        improved = false;
        for &t in &order {
            if nulls.contains(&t) || count(t) == 0 { continue; }
            let m2: Vec<bool> = mask.iter().zip(u).map(|(&m, &x)| m && x != t).collect();
            let kept: Vec<usize> = p.iter().zip(&m2).filter(|x| *x.1).map(|x| *x.0).collect();
            let jj = ll_sum(&kept, l) - h0 * (u.len() - kept.len()) as f64;
            if jj > j + 1e-9 { mask = m2; j = jj; nulls.insert(t); improved = true; }
        }
    }
    nulls
}

/// glyph cipher (setup::glyph_cipher) with a null glyph b, j or z before a unit, or at the word's end, 1 time in 10
fn null_cipher(plain: &[String], n: usize, rng: &mut Rng) -> Vec<String> {
    glyph_cipher(plain, n, rng).iter().map(|w| {
        let mut out = String::new();
        for g in glyph_units(w) { if rng.unit() < 0.1 { out.push_str(["b", "j", "z"][rng.below(3)]); } out.push_str(&g); }
        if rng.unit() < 0.1 { out.push_str(["b", "j", "z"][rng.below(3)]); }
        out
    }).collect()
}

fn score(key: &[usize], vi: &HashMap<String, usize>, test: &Pages, m: Model, nulls: &HashSet<usize>, lm: &Lm, rng: &mut Rng) -> (f64, f64, f64, String) {
    let dec = |pg: &Pages| enc(pg, m, vi, nulls).into_iter().map(|u| key[u]).collect::<Vec<usize>>();
    let h = bits_per_char(&dec(test), &lm.l);
    let shuf: Pages = test.iter().map(|p| if m == Model::Glyph { let mut s = p.clone(); rng.shuffle(&mut s); s } else { class_shuffle(p, rng) }).collect();
    let gain = bits_per_char(&dec(&shuf), &lm.l) - h;
    let txt: String = dec(test).iter().map(|&i| AB[i] as char).collect();
    let hits: usize = lm.dict.iter().map(|w| txt.matches(w.as_str()).count()).sum();
    (h, gain, 1000.0 * hits as f64 / txt.len() as f64, txt.chars().take(150).collect())
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (part, nparts) = part_arg(a.get(2));
    let dt = Data::load(&a[1]);
    let e = Edge::new(&dt);
    use Model::*;
    let anywhere = a.get(3).is_some_and(|x| x == "anywhere");
    let (nl, ni) = (paginate(&null_cipher(dt.lat2(), dt.n_tok, &mut Rng(34))), paginate(&null_cipher(dt.ita2(), dt.n_tok, &mut Rng(35))));
    let neg = paginate(&dt.nonsense_lines(&mut Rng(11)).concat()[..dt.n_tok]);
    let jobs: Vec<(&str, &Pages, &str, Model, Option<usize>)> = if anywhere {
        let mut j: Vec<(&str, &Pages, &str, Model, Option<usize>)> = vec![("CONTROL Latin glyph + nulls anywhere", &nl, "Lat-1st", Glyph, None),
            ("CONTROL Italian glyph + nulls anywhere", &ni, "Ita-70%", Glyph, None),
            ("NONSENSE self-citation", &neg, "Latin", Glyph, None), ("NONSENSE self-citation", &neg, "Italian", Glyph, None)];
        for lm in ["Latin", "Italian", "German"] { j.push(("VOYNICH B", &dt.vb, lm, Glyph, None)); }
        for lm in ["Latin", "Italian"] { j.push(("VOYNICH A", &dt.va, lm, Glyph, None)); }
        j
    } else { vec![
        ("CONTROL Latin glyph + edge null glyphs", &e.pad_lat, "Lat-1st", TagGlyph, None),
        ("CONTROL Italian 2-letter + filler edges", &e.pad_ita, "Ita-70%", TagPS, None),
        ("NONSENSE self-citation", &e.neg, "Latin", TagGlyph, Some(4)), ("NONSENSE self-citation", &e.neg, "Latin", TagPS, Some(5)),
        ("VOYNICH B", &e.tb, "Latin", TagGlyph, Some(6)), ("VOYNICH B", &e.tb, "Latin", TagPS, Some(7)),
        ("VOYNICH B", &e.tb, "Italian", TagGlyph, Some(8)), ("VOYNICH B", &e.tb, "Italian", TagPS, Some(9)),
        ("VOYNICH A", &e.ta, "Latin", TagGlyph, Some(12)), ("VOYNICH A", &e.ta, "Latin", TagPS, Some(13))] };
    let suf = suffixes();
    for (i, (name, pg, lm_name, m, saved)) in jobs.iter().enumerate() {
        if i % nparts != part { continue; }
        let lm = &dt.lms[lm_name];
        let mut rng = Rng(2000 + i as u64);
        let (train, test) = train_test(pg);
        let vi = vocab(&train, *m, &suf);
        let none = HashSet::new();
        let u = enc(&train, *m, &vi, &none);
        let key1 = match saved {
            Some(k) => { let key = load_key(&format!("results/keys/lpkey_{k}.txt")); assert_eq!(key.len(), vi.len()); key }
            None => solve(&u, &S { l: &lm.l, p1: &lm.p1, n: u.len(), lambda: LAMBDA }, 60000, 8, ILS, TSTART, &mut rng).0,
        };
        let mut keep: Vec<(&String, &usize)> = vi.iter().collect(); keep.sort_by_key(|x| *x.1);
        let edge: Vec<usize> = keep.iter().filter(|x| anywhere || x.0.contains('@')).map(|x| *x.1).collect();
        let nulls = choose_nulls(&u, &key1, &edge, &lm.l);
        let cnt = |s: &dyn Fn(usize) -> bool| u.iter().filter(|&&t| s(t)).count();
        let edge_set: HashSet<usize> = edge.iter().cloned().collect();
        let (n_edge, n_null) = (cnt(&|t| edge_set.contains(&t)), cnt(&|t| nulls.contains(&t)));
        let u2 = enc(&train, *m, &vi, &nulls);
        let key2 = solve(&u2, &S { l: &lm.l, p1: &lm.p1, n: u2.len(), lambda: LAMBDA }, 60000, 8, ILS, TSTART, &mut rng).0;
        let (h1, g1, d1, _) = score(&key1, &vi, &test, *m, &none, lm, &mut rng);
        let (h2, g2, d2, smp) = score(&key2, &vi, &test, *m, &nulls, lm, &mut rng);
        println!("{:36}{:8}{:13} nulls: {} of {} edge types = {:.0}% of edge tokens, {:.1}% of all | no nulls: TEST H {h1:.2} gain {g1:+.3} dict {d1:.1} | with nulls: TEST H {h2:.2} gain {g2:+.3} dict {d2:.1}/1000",
                 name, lm_name, m.name(), nulls.len(), edge.len(), 100.0 * n_null as f64 / n_edge.max(1) as f64, 100.0 * n_null as f64 / u.len() as f64);
        let mut nu: Vec<&String> = keep.iter().filter(|x| nulls.contains(x.1)).map(|x| x.0).collect(); nu.sort();
        println!("{:36}null units: {}", "", nu.iter().take(30).map(|s| s.as_str()).collect::<Vec<_>>().join(" "));
        println!("{:36}test sample: {smp}", "");
    }
}
