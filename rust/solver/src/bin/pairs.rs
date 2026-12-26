//! Round 41: where does Voynich B's start+ending real-word remainder (Rounds 30, 39, 40) live? Writes surrogate texts
//! for `syllabic <data_dir> k/n - 0 <seed> x gen=<file>` and prints how much each text's word start tells about its ending.
//! Usage: pairs <data_dir> <out_dir> [generator text ...]
//!   B_same.txt        Voynich B's words in order (the gen= loader cuts any text into 278-word pages, not Voynich's own)
//!   B_shufend.txt     the same with the endings permuted among the words that have one: the sequence of starts and the
//!                     count of each ending kept, which start goes with which ending lost
//!   <gen>_voyend.txt  a generator text with each ending redrawn from Voynich B's endings for the same start
//!   B_lastglyph.txt   (Round 46) Voynich B with each ending redrawn from Voynich B's endings after a start with the
//!                     same last glyph: a local spelling rule in place of the full start-ending table
use solver::{dec::*, setup::*, *};
use std::collections::HashMap;

/// the [pre+suf] cut of `ps_units`: (start, ending), or None for a word without a listed ending
fn split<'a>(w: &'a str, suf: &[&str]) -> Option<(&'a str, &'a str)> {
    suf.iter().find(|s| w.ends_with(*s) && w.len() > s.len()).map(|s| w.split_at(w.len() - s.len()))
}
/// start-ending dependence over the words that split: I(start; ending), and the same with the endings permuted
/// (what the estimate gives with no dependence at all), in bits
fn stats(name: &str, ws: &[String], suf: &[&str], rng: &mut Rng) {
    let pairs: Vec<(&str, &str)> = ws.iter().filter_map(|w| split(w, suf)).collect();
    let mut e: Vec<&str> = pairs.iter().map(|p| p.1).collect();
    rng.shuffle(&mut e);
    let sh: Vec<(&str, &str)> = pairs.iter().zip(e).map(|(p, x)| (p.0, x)).collect();
    let (i, i0, hs) = (mi(&pairs), mi(&sh), entropy(&counter(pairs.iter().map(|p| p.1))));
    println!("{name:24} words {:5}  split {:4.1}%  start-end types {:5}  H(end) {hs:.3}  I(start;end) {i:.3}  permuted {i0:.3}  excess {:.3} = {:4.1}% of H(end)",
        ws.len(), 100.0 * pairs.len() as f64 / ws.len() as f64, counter(pairs.iter().cloned()).len(), i - i0, 100.0 * (i - i0) / hs);
}
/// endings permuted among the split words; a pair whose new word would split differently is swapped again with
/// another one until both split as built, so the multiset of endings is kept exactly. Returns the text and the
/// number of words left with a pair that re-splits.
fn shuf_ends(ws: &[String], suf: &[&str], rng: &mut Rng) -> (Vec<String>, usize) {
    let idx: Vec<usize> = (0..ws.len()).filter(|&i| split(&ws[i], suf).is_some()).collect();
    let starts: Vec<&str> = idx.iter().map(|&i| split(&ws[i], suf).unwrap().0).collect();
    let mut ends: Vec<&str> = idx.iter().map(|&i| split(&ws[i], suf).unwrap().1).collect();
    rng.shuffle(&mut ends);
    let ok = |s: &str, e: &str| split(&format!("{s}{e}"), suf) == Some((s, e));
    for j in 0..ends.len() {
        for _ in 0..200 {
            if ok(starts[j], ends[j]) { break; }
            let k = rng.below(ends.len());
            if ok(starts[j], ends[k]) && ok(starts[k], ends[j]) { ends.swap(j, k); }
        }
    }
    let bad = (0..ends.len()).filter(|&j| !ok(starts[j], ends[j])).count();
    let mut out = ws.to_vec();
    for (n, &i) in idx.iter().enumerate() { out[i] = format!("{}{}", starts[n], ends[n]); }
    (out, bad)
}
/// each split word whose start Voynich B also uses gets the ending of a random Voynich B token with that start
/// (so it re-splits the same way: start+ending is then a Voynich word); returns the text and the share changed
fn voy_ends(gen: &[String], voy: &[String], suf: &[&str], rng: &mut Rng) -> (Vec<String>, f64) {
    let mut by: HashMap<&str, Vec<&str>> = HashMap::new();
    for w in voy { if let Some((s, e)) = split(w, suf) { by.entry(s).or_default().push(e); } }
    let mut n = 0;
    let out = gen.iter().map(|w| match split(w, suf).and_then(|(s, _)| by.get(s).map(|v| (s, v))) {
        Some((s, v)) => { n += 1; format!("{s}{}", rng.choice(v)) }
        None => w.clone(),
    }).collect();
    (out, n as f64 / gen.len() as f64)
}
/// Round 46: each split word gets the ending of a random Voynich B split token whose start ends in the same glyph, drawn
/// again (up to 50 times) until the new word re-splits as built; returns the text and the share of split words kept as
/// they were because no draw re-split
fn last_glyph_ends(ws: &[String], suf: &[&str], rng: &mut Rng) -> (Vec<String>, f64) {
    let mut by: HashMap<char, Vec<&str>> = HashMap::new();
    for w in ws { if let Some((s, e)) = split(w, suf) { by.entry(s.chars().last().unwrap()).or_default().push(e); } }
    let (mut kept, mut n) = (0, 0);
    let out = ws.iter().map(|w| match split(w, suf) {
        Some((s, _)) => {
            n += 1;
            let v = &by[&s.chars().last().unwrap()];
            (0..50).map(|_| format!("{s}{}", rng.choice(v))).find(|x| split(x, suf).is_some_and(|p| p.0 == s))
                .unwrap_or_else(|| { kept += 1; w.clone() })
        }
        None => w.clone(),
    }).collect();
    (out, kept as f64 / n as f64)
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (d, out) = (&a[1], &a[2]);
    let dt = Data::load(d);
    let suf = suffixes();
    let vb = dt.vb.concat();
    let write = |name: &str, ws: &[String]| {
        std::fs::write(format!("{out}/{name}.txt"), ws.chunks(10).map(|c| c.join(" ")).collect::<Vec<_>>().join("\n")).unwrap()
    };
    let mut rng = Rng(41);
    let (se, bad) = shuf_ends(&vb, &suf, &mut rng);
    write("B_same", &vb);
    write("B_shufend", &se);
    let (lg, kept) = last_glyph_ends(&vb, &suf, &mut rng);
    write("B_lastglyph", &lg);
    println!("B_lastglyph: {:.1}% of split words kept as they were (no re-splitting draw)", 100.0 * kept);
    println!("B_shufend: {bad} split words left with a pair that re-splits differently");
    // the syllable test's nonsense texts, built as there
    let mut grng = Rng(11);
    let sc = dt.nonsense_lines(&mut grng).concat()[..dt.n_tok].to_vec();
    let gr = grille_gen(&dt.blines.concat(), dt.n_tok, &mut grng);
    for (name, ws) in [("Voynich B", &vb), ("Voynich A", &dt.va.concat()), ("B_shufend", &se), ("B_lastglyph", &lg), ("NONSENSE self-citation", &sc), ("NONSENSE grille", &gr)] {
        stats(name, ws, &suf, &mut rng);
    }
    for g in &a[3..] {
        let ws: Vec<String> = std::fs::read_to_string(g).unwrap().split_whitespace().take(dt.n_tok).map(String::from).collect();
        let stem = std::path::Path::new(g).file_stem().unwrap().to_str().unwrap();
        stats(&format!("GEN {stem}"), &ws, &suf, &mut rng);
        let (v, f) = voy_ends(&ws, &vb, &suf, &mut rng);
        write(&format!("{stem}_voyend"), &v);
        stats(&format!("GEN {stem}_voyend"), &v, &suf, &mut rng);
        println!("  {stem}_voyend: {:.1}% of the words got a Voynich ending for their start", 100.0 * f);
    }
}
