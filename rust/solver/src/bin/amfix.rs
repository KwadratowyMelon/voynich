//! Port of analysis/amfix.py: decipher with line-final -am read as an a-ending. Rule, learned on TRAIN pages only:
//! every line-last word ending in -am gets back the a-ending (-ar/-aiin/-al) its stem takes most often mid-line
//! (the commonest of the three overall when the stem never appears mid-line). Known-answer check: a 2-letter
//! Italian cipher in Voynich B's lines whose line-last -ar/-aiin/-al are merged into -am.
//! Usage: amfix <data_dir> [k/n]
use solver::{dec::*, edges::*, setup::*, *};
use std::collections::HashMap;

const AEND: [&str; 3] = ["ar", "aiin", "al"];
/// first maximum, like Python's max()
fn argmax_first<F: Fn(&str) -> usize>(f: F) -> &'static str { AEND.iter().fold(AEND[0], |b, e| if f(e) > f(b) { e } else { b }) }

fn expand_am(tp: &Pages) -> (Pages, usize) {
    let mut mid: HashMap<String, usize> = HashMap::new();
    for w in tp.iter().step_by(2).flatten() { let (c, b) = split_tag(w); if c != "$" { *mid.entry(b.to_string()).or_insert(0) += 1; } }
    let get = |w: &str| *mid.get(w).unwrap_or(&0);
    let glob = argmax_first(|e| mid.iter().filter(|(w, _)| w.ends_with(e)).map(|x| *x.1).sum());
    let mut n = 0;
    let out = tp.iter().map(|pg| pg.iter().map(|w| {
        let (c, b) = split_tag(w);
        if c == "$" && b.ends_with("am") && b.len() > 2 {
            let st = &b[..b.len() - 2];
            let best = argmax_first(|e| get(&format!("{st}{e}")));
            n += 1;
            format!("{st}{}", if get(&format!("{st}{best}")) > 0 { best } else { glob })
        } else { b.to_string() }
    }).collect()).collect();
    (out, n)
}

fn merged_cipher(plain: &[String], layout: &Layout) -> (Pages, usize) {
    let lt: Vec<char> = letters(plain).chars().collect();
    let fr = freq_order(&letters(plain));
    let (p, s) = (homophone_table(&fr, &owned(&PRE), false), homophone_table(&fr, &owned(&SUFS), false));
    let suf = suffixes();
    let (mut out, mut i, mut merged) = (Vec::new(), 0, 0);
    for pg in layout {
        let mut opg = Vec::new();
        for (ps, ws) in pg {
            for c in line_classes(*ps, ws.len()) {
                let (a, b) = (lt[i], lt[i + 1]); i += 2;
                let combos: Vec<(&String, &String)> = p[&a].iter().flat_map(|x| s[&b].iter().map(move |y| (x, y)))
                    .filter(|(x, y)| ps_units(&format!("{x}{y}"), &suf) == vec![format!("{x}-"), format!("-{y}")]).collect();
                let (x, mut y) = combos.first().map(|(x, y)| (x.to_string(), y.to_string())).unwrap_or((p[&a][0].clone(), s[&b][0].clone()));
                if c == '$' && AEND.contains(&y.as_str()) { y = "am".into(); merged += 1; }
                opg.push(format!("{c}|{x}{y}"));
            }
        }
        out.push(opg);
        if i + 10 >= lt.len() { break; }
    }
    (out, merged)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (part, nparts) = part_arg(a.get(2));
    let dt = Data::load(&a[1]);
    let e = Edge::new(&dt);
    let (ctl, n_merged) = merged_cipher(dt.ita2(), &e.lb);
    let (ctl_fix, n_ctl) = expand_am(&ctl);
    let ((eb, nb), (ea, na)) = (expand_am(&e.tb), expand_am(&e.ta));
    if part == 0 {
        let tot = |p: &Pages| p.iter().map(|x| x.len()).sum::<usize>() as f64;
        println!("known cipher: {n_merged} line-last words merged into -am, rule rewrote {n_ctl}; Voynich B: rule rewrote {nb} words ({:.1}%); Voynich A: {na} ({:.1}%)",
                 100.0 * nb as f64 / tot(&e.tb), 100.0 * na as f64 / tot(&e.ta));
        let ex: Vec<String> = e.tb.iter().zip(&eb).flat_map(|(pa, pb)| pa.iter().zip(pb)).filter(|(a, b)| split_tag(a).1 != b.as_str())
            .take(12).map(|(a, b)| format!("{}->{b}", split_tag(a).1)).collect();
        println!("examples (B): {}", ex.join("  "));
    }
    use Model::*;
    let mut jobs: Vec<(&str, &Pages, &str, Model)> = Vec::new();
    let raw = no_rule(&ctl);
    jobs.push(("CONTROL Ita 2-letter, -am merge, raw", &raw, "Ita-70%", PrefixSuffix));
    jobs.push(("CONTROL Ita 2-letter, -am merge, rule", &ctl_fix, "Ita-70%", PrefixSuffix));
    for lm in ["Latin", "Italian", "German"] { for m in [Glyph, PrefixSuffix] { jobs.push(("VOYNICH B, -am rule", &eb, lm, m)); } }
    for lm in ["Latin", "Italian"] { for m in [Glyph, PrefixSuffix] { jobs.push(("VOYNICH A, -am rule", &ea, lm, m)); } }
    for (i, (name, pg, lm, m)) in jobs.iter().enumerate() {
        if i % nparts == part { run(name, pg, lm, &dt.lms[lm], *m, 60000, 8, &mut Rng(1000 + i as u64)); }
    }
}
