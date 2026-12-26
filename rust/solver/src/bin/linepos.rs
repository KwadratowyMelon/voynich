//! Port of analysis/linepos.py: line-position test with the four checks built in.
//! Hypothesis: the key depends on where a word sits in its line (paragraph-first, line-first, line-last, middle).
//! Every unit of an edge word is tagged with its class. Word order is scored with a free shuffle and with a
//! class-preserving shuffle (the fair null once words carry tags).
//! Usage: linepos <data_dir> [k/n]   (keys saved to analysis/results/keys/lpkey_<job>.txt)
use solver::{dec::*, edges::*, setup::*, *};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (part, nparts) = part_arg(a.get(2));
    let dt = Data::load(&a[1]);
    let e = Edge::new(&dt);
    let (tb, ta, edge_lat, edge_ita, bad_i, neg) = (&e.tb, &e.ta, &e.edge_lat, &e.edge_ita, e.bad_i, &e.neg);
    if part == 0 {
        for (nm, tp) in [("Voynich B", tb), ("Voynich A", ta), ("known Latin", edge_lat), ("nonsense", neg)] {
            let cs: Vec<char> = tp.iter().flatten().map(|w| w.chars().next().unwrap()).collect();
            let cnt = counter(cs.iter()); let tot = cs.len() as f64;
            println!("{nm:12} words {:6}  {}", cs.len(), CLASSES.iter().map(|c| format!("{c}:{:.1}%", 100.0 * *cnt.get(c).unwrap_or(&0) as f64 / tot)).collect::<Vec<_>>().join("  "));
        }
        println!("known Italian verbose: {bad_i} words not split back by the unit rule; known Latin glyph pages {}", edge_lat.len());
    }
    use Model::*;
    let mut jobs: Vec<(&str, &Pages, &str, Model)> = vec![
        ("CONTROL Latin edge-glyph", edge_lat, "Lat-1st", TagGlyph), ("CONTROL Latin edge-glyph", edge_lat, "Lat-1st", UntagGlyph),
        ("CONTROL Italian edge-verbose", edge_ita, "Ita-70%", TagPS), ("CONTROL Italian edge-verbose", edge_ita, "Ita-70%", UntagPS),
        ("NONSENSE self-citation", neg, "Latin", TagGlyph), ("NONSENSE self-citation", neg, "Latin", TagPS)];
    for lm in ["Latin", "Italian", "German"] { for m in [TagGlyph, TagPS] { jobs.push(("VOYNICH B", tb, lm, m)); } }
    for lm in ["Latin", "Italian"] { for m in [TagGlyph, TagPS] { jobs.push(("VOYNICH A", ta, lm, m)); } }
    let keydir = "results/keys"; std::fs::create_dir_all(keydir).unwrap(); // run from analysis/
    for (i, (name, pg, lm, m)) in jobs.iter().enumerate() {
        if i % nparts != part { continue; }
        let mut r = Rng(1000 + i as u64);
        let res = run(name, pg, lm, &dt.lms[lm], *m, 60000, 8, &mut r);
        let test: Pages = pg.iter().skip(1).step_by(2).map(|p| class_shuffle(p, &mut r)).collect();
        println!("{:28}class-preserving word-order gain {:+.3}", "", h_pages(&res.key, &res.vi, &test, *m, &dt.lms[lm]) - res.ev.h);
        save_key(&format!("{keydir}/lpkey_{i}.txt"), &res.key);
    }
}
