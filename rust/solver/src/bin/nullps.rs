//! Round 38 (TODO "nulls inside a two-letter cipher"): the two-letters-per-word cipher (prefix = one letter, ending =
//! the next) with null glyphs b, j, z inserted anywhere in a word, 1 time in 10 before each glyph and at the word's end.
//! The attack does not know which glyphs are nulls.
//!   order: rank glyph types (50+ train tokens) by how little their neighbours depend on them: the KL divergence of the
//!          next glyph's (and the previous glyph's) distribution given this glyph from the overall one. A null inserted
//!          at random has neighbours like any other position, so it ranks first.
//!   choose: delete the first m types (m = 0..4) everywhere, cut the words into prefix+suffix units, solve a key on the
//!          train pages; keep the m with the lowest TRAIN bits per letter (the Round 26 rule), then score its test pages.
//! (A first version chose nulls one at a time with quick solves; it failed its known-answer test, since deleting one of
//! the three nulls leaves the text as garbled as before. Output kept in analysis/results/nullps_greedy_failed.txt.)
//! Usage: nullps <data_dir> [k/n] [restarts=8]
use solver::{dec::*, setup::*, *};
use std::collections::{HashMap, HashSet};


fn strip(w: &str, nulls: &HashSet<String>) -> String { glyph_units(w).into_iter().filter(|g| !nulls.contains(g)).collect() }

fn null_cipher(plain: &[String], n: usize, rng: &mut Rng) -> Vec<String> {
    verbose2(plain, n, false, rng).iter().map(|w| {
        let mut out = String::new();
        for g in glyph_units(w) { if rng.unit() < 0.1 { out.push_str(["b", "j", "z"][rng.below(3)]); } out.push_str(&g); }
        if rng.unit() < 0.1 { out.push_str(["b", "j", "z"][rng.below(3)]); }
        out
    }).collect()
}

/// neighbour dependence of each glyph type: KL(next | g || next) + KL(prev | g || prev), words framed by '#'
fn independence(train: &Pages) -> Vec<(f64, String, usize)> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for w in train.iter().flatten() {
        let g: Vec<String> = std::iter::once("#".to_string()).chain(glyph_units(w)).chain(std::iter::once("#".to_string())).collect();
        for p in g.windows(2) { pairs.push((p[0].clone(), p[1].clone())); }
    }
    let n = pairs.len() as f64;
    let (right, left) = (counter(pairs.iter().map(|p| &p.1)), counter(pairs.iter().map(|p| &p.0)));
    let kl = |cond: &HashMap<&String, usize>, all: &HashMap<&String, usize>| {
        let m: usize = cond.values().sum();
        cond.iter().map(|(x, &c)| { let p = c as f64 / m as f64; p * (p / (all[x] as f64 / n)).log2() }).sum::<f64>()
    };
    let mut out: Vec<(f64, String, usize)> = left.keys().filter(|g| g.as_str() != "#" && left[*g] >= 50).map(|g| {
        let nx = counter(pairs.iter().filter(|p| &p.0 == *g).map(|p| &p.1));
        let pv = counter(pairs.iter().filter(|p| &p.1 == *g).map(|p| &p.0));
        (kl(&nx, &right) + kl(&pv, &left), g.to_string(), left[*g])
    }).collect();
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    out
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (part, nparts) = part_arg(a.get(2));
    let dt = Data::load(&a[1]);
    let restarts: usize = a.get(3).map_or(8, |x| x.parse().unwrap());
    let (nl, ni) = (paginate(&null_cipher(dt.lat2(), dt.n_tok, &mut Rng(38))), paginate(&null_cipher(dt.ita2(), dt.n_tok, &mut Rng(39))));
    let neg = paginate(&dt.nonsense_lines(&mut Rng(11)).concat()[..dt.n_tok]);
    let mut jobs: Vec<(&str, &Pages, &str)> = vec![("CONTROL Latin 2-letter + nulls", &nl, "Lat-1st"), ("CONTROL Italian 2-letter + nulls", &ni, "Ita-70%"),
        ("NONSENSE self-citation", &neg, "Latin"), ("NONSENSE self-citation", &neg, "Italian")];
    for lm in ["Latin", "Italian", "German"] { jobs.push(("VOYNICH B", &dt.vb, lm)); }
    for lm in ["Latin", "Italian"] { jobs.push(("VOYNICH A", &dt.va, lm)); }
    let suf = suffixes();
    for (i, (name, pg, lm_name)) in jobs.iter().enumerate() {
        if i % nparts != part { continue; }
        let lm = &dt.lms[lm_name];
        let (train, _) = train_test(pg);
        let ind = independence(&train);
        println!("{name:36}{lm_name:8} glyph types by neighbour dependence (bits, tokens): {}", ind.iter().take(8)
                 .map(|(d, g, c)| format!("{g} {d:.3} ({c})")).collect::<Vec<_>>().join(", "));
        let (mut best, mut best_h) = (0, f64::INFINITY);
        for m in 0..=4 {
            let nulls: HashSet<String> = ind.iter().take(m).map(|x| x.1.clone()).collect();
            let uf = |w: &str| { let s = strip(w, &nulls); if s.is_empty() { vec![] } else { ps_units(&s, &suf) } };
            let label: Vec<&str> = ind.iter().take(m).map(|x| x.1.as_str()).collect();
            let r = run_f(&format!("{name} -[{}]", label.join(" ")), pg, lm_name, lm, &uf, "prefix+suffix", 60000, restarts, &mut Rng(4800 + i as u64));
            let h = bits_per_char(&encode_f(&train, &uf, &r.vi).into_iter().map(|x| r.key[x]).collect::<Vec<_>>(), &lm.l);
            if h < best_h { best_h = h; best = m; }
        }
        println!("{name:36}{lm_name:8} CHOSEN (lowest train bits/letter {best_h:.3}): delete [{}]",
                 ind.iter().take(best).map(|x| x.1.as_str()).collect::<Vec<_>>().join(" "));
    }
}
