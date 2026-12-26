//! Round 28: another unit cut (TODO "other unit cuts"): every two consecutive glyphs of a word stand for one
//! plaintext letter (an odd last glyph is a unit of its own). Same four checks as Round 4: one fixed key fitted on
//! train pages, scored on unseen test pages, one language per run, the unit rule fixed in advance. Known-answer
//! tests: Latin and Italian written with a random table of 26 glyph pairs, 1-3 letters per word.
//! With "layers" as third argument the cut is Stolfi-style layers instead: glyphs are core (gallows k t p f and the
//! platform gallows), mantle (benches ch sh and e) or crust (everything else), and each maximal run of one layer is a unit.
//! Its known-answer tests write each letter with one of three forms, one per layer, picking a layer that differs from the
//! previous unit's, so the cipher words split back exactly (a homophonic cipher, 78 forms).
//! Usage: glyphpairs <data_dir> [k/n] [layers]
use solver::{dec::*, edges::GLYPH26, letters::{solve, S}, setup::*, *};
use std::collections::HashMap;

fn pair_units(w: &str) -> Vec<String> { glyph_units(w).chunks(2).map(|c| c.concat()).collect() }

fn layer(g: &str) -> u8 {
    if ["k", "t", "p", "f", "ckh", "cth", "cph", "cfh"].contains(&g) { 2 } else if ["ch", "sh", "e", "ee"].contains(&g) { 1 } else { 0 }
}
fn layer_units(w: &str) -> Vec<String> {
    let mut out: Vec<(u8, String)> = Vec::new();
    for g in glyph_units(w) {
        match out.last_mut() { Some((l, s)) if *l == layer(&g) => s.push_str(&g), _ => out.push((layer(&g), g)) }
    }
    out.into_iter().map(|x| x.1).collect()
}

/// each letter has one form per layer (1-2 glyph runs of that layer); within a word each unit takes a layer other than
/// the previous unit's, so a word splits back into its letters' forms
fn layer_cipher(plain: &[String], n: usize, rng: &mut Rng) -> Vec<String> {
    let lt: Vec<char> = letters(plain).chars().collect();
    let glyphs = [vec!["q", "o", "a", "y", "d", "l", "r", "s", "n", "m", "i", "g", "x", "v"], vec!["ch", "sh", "e"], vec!["k", "t", "p", "f", "ckh", "cth", "cph", "cfh"]];
    let forms: Vec<Vec<String>> = glyphs.iter().enumerate().map(|(li, gs)| {
        let mut v: Vec<String> = gs.iter().map(|g| g.to_string()).chain(gs.iter().flat_map(|a| gs.iter().map(move |b| format!("{a}{b}")))).chain(
            gs.iter().flat_map(|a| gs.iter().flat_map(move |b| gs.iter().map(move |c| format!("{a}{b}{c}"))))).collect();
        v.sort(); v.dedup();
        v.retain(|f| layer_units(f).len() == 1 && glyph_units(f).iter().all(|g| layer(g) as usize == li));
        rng.shuffle(&mut v); v
    }).collect();
    let order = freq_order(&letters(plain));
    let table: HashMap<char, [String; 3]> = order.iter().enumerate().map(|(i, &c)| (c, [0, 1, 2].map(|l| forms[l][i].clone()))).collect();
    let (mut toks, mut i, mut bad) = (Vec::new(), 0, 0);
    while i < lt.len() && toks.len() < n {
        let k = 1 + rng.below(3);
        let (mut ps, mut prev): (Vec<String>, Option<usize>) = (Vec::new(), None);
        for c in &lt[i..(i + k).min(lt.len())] {
            let ok: Vec<usize> = (0..3).filter(|&l| Some(l) != prev).collect();
            let l = ok[rng.below(ok.len())];
            ps.push(table[c][l].clone()); prev = Some(l);
        }
        i += k;
        let w: String = ps.concat();
        if layer_units(&w) != ps { bad += 1; }
        toks.push(w);
    }
    println!("layer cipher: {bad} of {} words do not split back into their letters' forms", toks.len());
    toks
}

/// Latin/Italian letters as glyph pairs; only pairs whose concatenation splits back into the same two glyphs
fn pair_cipher(plain: &[String], n: usize, rng: &mut Rng) -> Vec<String> {
    let lt: Vec<char> = letters(plain).chars().collect();
    let mut combos: Vec<String> = GLYPH26.iter().flat_map(|a| GLYPH26.iter().map(move |b| format!("{a}{b}")))
        .filter(|p| glyph_units(p).len() == 2).collect();
    rng.shuffle(&mut combos);
    let table: HashMap<char, String> = freq_order(&letters(plain)).into_iter().zip(combos).collect();
    let (mut toks, mut i, mut bad) = (Vec::new(), 0, 0);
    while i < lt.len() && toks.len() < n {
        let k = 1 + rng.below(3);
        let ps: Vec<&str> = lt[i..(i + k).min(lt.len())].iter().map(|c| table[c].as_str()).collect(); i += k;
        let w: String = ps.concat();
        if pair_units(&w) != ps.iter().map(|p| p.to_string()).collect::<Vec<_>>() { bad += 1; }
        toks.push(w);
    }
    println!("pair cipher: {bad} of {} words do not split back into their letter pairs", toks.len());
    toks
}

fn run_pairs(name: &str, pages: &Pages, lm_name: &str, lm: &Lm, uf: UnitFn, cut: &str, rng: &mut Rng) {
    let (train, test) = train_test(pages);
    let vi = vocab_f(&train, uf);
    let u = encode_f(&train, uf, &vi);
    let s = S { l: &lm.l, p1: &lm.p1, n: u.len(), lambda: LAMBDA };
    let (key, _) = solve(&u, &s, 60000, 8, ILS, TSTART, rng);
    let tr = evaluate_f(&key, &vi, &train, uf, lm, rng);
    let ev = evaluate_f(&key, &vi, &test, uf, lm, rng);
    println!("{:28}{:8}{:14}{:6} | train H {:.2} | TEST H {:.2}  gain(word order) {:+.3}  gain(all order) {:+.3}  dict hits/1000ch {:5.1} (x{:.2} vs shuffled)",
             name, lm_name, cut, vi.len(), tr.h, ev.h, ev.gain_word, ev.gain_unit, ev.dict_per_k, ev.dict_ratio);
    println!("{:28}test sample: {}", "", ev.sample);
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (part, nparts) = part_arg(a.get(2));
    let dt = Data::load(&a[1]);
    let mut rng = Rng(26);
    let layers = a.get(3).is_some_and(|x| x == "layers");
    let (uf, cut, cipher): (UnitFn, &str, fn(&[String], usize, &mut Rng) -> Vec<String>) =
        if layers { (&layer_units, "layer runs", layer_cipher) } else { (&pair_units, "glyph pairs", pair_cipher) };
    let pos_lat = paginate(&cipher(dt.lat2(), dt.n_tok, &mut rng));
    let pos_ita = paginate(&cipher(dt.ita2(), dt.n_tok, &mut rng));
    let neg = paginate(&dt.nonsense_lines(&mut Rng(11)).concat()[..dt.n_tok]);
    if part == 0 {
        let vb_units: Vec<String> = dt.vb.iter().flatten().flat_map(|w| uf(w)).collect();
        let c = counter(vb_units.iter());
        let mut top: Vec<_> = c.iter().collect(); top.sort_by(|x, y| y.1.cmp(x.1));
        println!("Voynich B: {:.2} {cut} units per word, {} unit types; commonest: {}", vb_units.len() as f64 / dt.n_tok as f64, c.len(),
                 top.iter().take(15).map(|(u, n)| format!("{u} {n}")).collect::<Vec<_>>().join(", "));
    }
    let mut jobs: Vec<(&str, &Pages, &str)> = vec![("CONTROL Latin", &pos_lat, "Lat-1st"), ("CONTROL Italian", &pos_ita, "Ita-70%"),
        ("NONSENSE self-citation", &neg, "Latin"), ("NONSENSE self-citation", &neg, "Italian")];
    for lm in ["Latin", "Italian", "German"] { jobs.push(("VOYNICH B", &dt.vb, lm)); }
    for lm in ["Latin", "Italian"] { jobs.push(("VOYNICH A", &dt.va, lm)); }
    for (i, (name, pg, lm)) in jobs.iter().enumerate() {
        if i % nparts == part { run_pairs(name, pg, lm, &dt.lms[lm], uf, cut, &mut Rng(1000 + i as u64)); }
    }
}
