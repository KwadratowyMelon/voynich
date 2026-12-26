//! Port of analysis/hints.py: which glyphs behave like vowels (Sukhotin's algorithm, no language assumed), and is
//! any glyph -> letter assignment stable across independent solves? Usage: hints <data_dir> [only-name-part]
use solver::{dec::*, letters::{solve, S}, setup::*, *};
use std::collections::{BTreeSet, HashMap};

/// classic vowel finder: vowels are the symbols that most often stand next to other (consonant) symbols
fn sukhotin(seqs: &[Vec<String>]) -> Vec<String> {
    let syms: Vec<&String> = seqs.iter().flatten().collect::<BTreeSet<_>>().into_iter().collect();
    let ix: HashMap<&String, usize> = syms.iter().enumerate().map(|(i, s)| (*s, i)).collect();
    let n = syms.len(); let mut m = vec![vec![0.0; n]; n];
    for s in seqs { for p in s.windows(2) { if p[0] != p[1] { let (a, b) = (ix[&p[0]], ix[&p[1]]); m[a][b] += 1.0; m[b][a] += 1.0; } } }
    let mut sums: Vec<f64> = m.iter().map(|r| r.iter().sum()).collect(); let mut vowel = vec![false; n];
    loop {
        let (i, best) = (0..n).fold((0, f64::NEG_INFINITY), |(bi, bv), i| { let v = if vowel[i] { f64::NEG_INFINITY } else { sums[i] }; if v > bv { (i, v) } else { (bi, bv) } });
        if best <= 0.0 { break; }
        vowel[i] = true; for k in 0..n { sums[k] -= 2.0 * m[k][i]; }
    }
    let freq = counter(seqs.iter().flatten());
    let mut v: Vec<String> = syms.iter().filter(|s| vowel[ix[*s]]).map(|s| (*s).clone()).collect();
    v.sort_by(|a, b| freq[b].cmp(&freq[a]));
    v
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let only = a.get(2);
    let dt = Data::load(&a[1]);
    let mut rng = Rng(5);
    let glyph_lat = paginate(&glyph_cipher(dt.lat2(), dt.n_tok, &mut rng));
    let mut grng = Rng(11);
    let neg_sc = paginate(&dt.nonsense_lines(&mut grng).concat()[..dt.n_tok]);
    let neg_gr = paginate(&grille_gen(&dt.blines.concat(), dt.n_tok, &mut grng));
    let glyphs = |p: &Pages| p.iter().flatten().map(|w| glyph_units(w)).collect::<Vec<_>>();
    let lets = |w: &[String]| w.iter().take(30000).map(|x| letters(&[x]).chars().map(String::from).collect()).collect::<Vec<Vec<String>>>();
    if only.is_none() {
        println!("1. Sukhotin vowels (most frequent first):");
        for (name, seqs) in [("Latin (letters)", lets(&dt.lat)), ("Italian (letters)", lets(&dt.ita)), ("Voynich B (glyph groups)", glyphs(&dt.vb)),
                             ("Voynich A (glyph groups)", glyphs(&dt.va)), ("nonsense self-citation", glyphs(&neg_sc)), ("nonsense grille", glyphs(&neg_gr))] {
            println!("   {name:26} {}", sukhotin(&seqs).join(" "));
        }
    }
    println!("\n2. Is any glyph -> letter assignment stable? (glyph model, 6 independent solves per text)");
    let suf = suffixes();
    for (name, pg, lm) in [("KNOWN Latin glyph cipher", &glyph_lat, "Lat-1st"), ("Voynich B", &dt.vb, "Latin"), ("Voynich B", &dt.vb, "Italian"),
                           ("nonsense self-citation", &neg_sc, "Latin"), ("nonsense grille", &neg_gr, "Latin")] {
        if only.is_some_and(|o| !name.contains(o.as_str())) { continue; }
        let lmv = &dt.lms[lm];
        let (train, _) = train_test(pg);
        let vi = vocab(&train, Model::Glyph, &suf);
        let mut keep: Vec<(&String, &usize)> = vi.iter().collect(); keep.sort_by_key(|x| *x.1);
        let u = encode(&train, Model::Glyph, &suf, &vi);
        let freq = counter(u.iter());
        let keys: Vec<Vec<usize>> = (0..6).map(|r| solve(&u, &S { l: &lmv.l, p1: &lmv.p1, n: u.len(), lambda: LAMBDA }, 60000, 1, ILS, TSTART, &mut Rng(1000 + r)).0).collect();
        let mut top: Vec<usize> = (0..keep.len()).collect(); top.sort_by(|a, b| freq[b].cmp(&freq[a])); top.truncate(12);
        let vow = |k: usize| b"aeiouy".contains(&AB[k]);
        let agree = top.iter().map(|&i| most_common(&keys.iter().map(|k| k[i]).collect::<Vec<_>>())[0].1 as f64 / 6.0).sum::<f64>() / 12.0;
        let vc = top.iter().map(|&i| { let f = keys.iter().filter(|k| vow(k[i])).count() as f64 / 6.0; f.max(1.0 - f) }).sum::<f64>() / 12.0;
        println!("   {name:26}{lm:8} same letter in {:.0}% of runs, same vowel/consonant class in {:.0}% (12 commonest units)", 100.0 * agree, 100.0 * vc);
        println!("      {}", top.iter().map(|&i| format!("{}={}", keep[i].0, keys.iter().map(|k| AB[k[i]] as char).collect::<String>())).collect::<Vec<_>>().join("  "));
    }
}
