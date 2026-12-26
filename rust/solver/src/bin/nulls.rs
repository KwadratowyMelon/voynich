//! Port of analysis/nulls.py: nulls at line edges removed by a FIXED rule before solving.
//!   N1 (edge glyphs): drop a leading gallows from line-first/paragraph-first words, a final m from line-last words
//!   N2 (edge words) : drop every line-first, paragraph-first and line-last word
//! Known ciphers padded the same way are solved with and without the rule. Usage: nulls <data_dir> [k/n]
use solver::{dec::*, edges::*, setup::*, *};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (part, nparts) = part_arg(a.get(2));
    let dt = Data::load(&a[1]);
    let e = Edge::new(&dt);
    if part == 0 {
        for (nm, tp) in [("Voynich B", &e.tb), ("Voynich A", &e.ta)] {
            let n0: usize = tp.iter().map(|p| p.len()).sum();
            let g = |p: &Pages| p.iter().flatten().map(|w| w.len()).sum::<usize>();
            let (g0, g1) = (g(&no_rule(tp)), g(&rule_n1(tp)));
            let n2: usize = rule_n2(tp).iter().map(|p| p.len()).sum();
            println!("{nm}: N1 removes {} glyphs ({:.1}% of all); N2 removes {} of {n0} words ({:.0}%)", g0 - g1, 100.0 * (g0 - g1) as f64 / g0 as f64, n0 - n2, 100.0 * (n0 - n2) as f64 / n0 as f64);
        }
    }
    use Model::*;
    let mut jobs: Vec<(String, Pages, &str, Model)> = vec![
        ("CONTROL Latin glyph+edge nulls  N1".into(), rule_n1(&e.pad_lat), "Lat-1st", Glyph),
        ("CONTROL Latin glyph+edge nulls  none".into(), no_rule(&e.pad_lat), "Lat-1st", Glyph),
        ("CONTROL Italian 2-letter+fillers N2".into(), rule_n2(&e.pad_ita), "Ita-70%", PrefixSuffix),
        ("CONTROL Italian 2-letter+fillers none".into(), no_rule(&e.pad_ita), "Ita-70%", PrefixSuffix),
        ("NONSENSE self-citation N1".into(), rule_n1(&e.neg), "Latin", Glyph),
        ("NONSENSE self-citation N2".into(), rule_n2(&e.neg), "Latin", PrefixSuffix)];
    for (nm, tp, lms) in [("VOYNICH B", &e.tb, vec!["Latin", "Italian"]), ("VOYNICH A", &e.ta, vec!["Latin"])] {
        for lm in lms { for (r, f) in [("N1", rule_n1 as fn(&Pages) -> Pages), ("N2", rule_n2)] { for m in [Glyph, PrefixSuffix] {
            jobs.push((format!("{nm} {r}"), f(tp), lm, m));
        }}}
    }
    std::fs::create_dir_all("results/keys").unwrap();
    for (i, (name, pg, lm, m)) in jobs.iter().enumerate() {
        if i % nparts != part { continue; }
        let r = run(name, pg, lm, &dt.lms[lm], *m, 60000, 8, &mut Rng(1000 + i as u64));
        save_key(&format!("results/keys/nullkey_{i}.txt"), &r.key);
    }
}
