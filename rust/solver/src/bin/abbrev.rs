//! Port of analysis/abbrev.py: are line-last words abbreviated or truncated? Counting only, no solver.
//! Positions within lines of 4+ words: first, second, middle, penultimate, last; length, grammar fit, hapax,
//! unseen among held-out middle words, cut-short / cut-front. Controls: Caesar and Dante wrapped at Voynich B's
//! mean line width, self-citation nonsense in its own lines. Then which endings line-final -m stands in for.
//! Usage: abbrev <data_dir>
use solver::{dec::*, edges::*, setup::*, *};
use std::collections::{HashMap, HashSet};

fn pct(x: f64, w: usize) -> String { if x.is_nan() { format!("{:>w$}", "nan%") } else { format!("{:>w$}", format!("{:.1}%", 100.0 * x)) } }
fn mean<T, F: Fn(&T) -> f64>(v: &[T], f: F) -> f64 { v.iter().map(f).sum::<f64>() / v.len() as f64 }

fn lines_of(layout: &Layout) -> Vec<Vec<String>> { layout.iter().flatten().map(|x| x.1.clone()).filter(|l| l.len() >= 4).collect() }
fn wrap(words: &[String], width: usize) -> Vec<Vec<String>> {
    let (mut out, mut cur, mut n): (Vec<Vec<String>>, Vec<String>, usize) = (Vec::new(), Vec::new(), 0);
    for w in words {
        let wl = w.chars().count();
        if !cur.is_empty() && n + 1 + wl > width { out.push(std::mem::take(&mut cur)); n = 0; }
        n += if cur.is_empty() { 0 } else { 1 } + wl; cur.push(w.clone());
    }
    out.into_iter().filter(|l| l.len() >= 4).collect()
}
type Groups = HashMap<&'static str, Vec<String>>;
const POS: [&str; 5] = ["first", "second", "middle", "penult", "last"];

fn report(name: &str, lines: &[Vec<String>], length: &dyn Fn(&str) -> usize, rng: &mut Rng) -> Groups {
    let mut g: Groups = POS.iter().map(|p| (*p, Vec::new())).collect();
    for l in lines {
        let n = l.len();
        g.get_mut("first").unwrap().push(l[0].clone()); g.get_mut("second").unwrap().push(l[1].clone());
        g.get_mut("penult").unwrap().push(l[n - 2].clone()); g.get_mut("last").unwrap().push(l[n - 1].clone());
        g.get_mut("middle").unwrap().extend(l[2..n - 2].iter().cloned());
    }
    let mid = g["middle"].clone();
    let mut idx: Vec<usize> = (0..mid.len()).collect(); rng.shuffle(&mut idx);
    let held: HashSet<&String> = idx[mid.len() / 2..].iter().map(|&i| &mid[i]).collect();
    g.insert("middle", idx[..mid.len() / 2].iter().map(|&i| mid[i].clone()).collect());
    let pre: HashSet<&str> = held.iter().flat_map(|w| w.char_indices().skip(1).map(move |(k, _)| &w[..k])).collect();
    let suf: HashSet<&str> = held.iter().flat_map(|w| w.char_indices().skip(1).map(move |(k, _)| &w[k..])).collect();
    let allc = counter(lines.iter().flatten());
    println!("\n{name}: {} lines of 4+ words, {:.1} words per line", lines.len(), mean(lines, |l| l.len() as f64));
    println!("{:8}{:>8}{:>8}{:>9}{:>8}{:>8}{:>10}{:>10}", "position", "tokens", "length", "grammar", "hapax", "unseen", "cut-short", "cut-front");
    let gram_on = name.starts_with("Voynich") || name.starts_with("nonsense");
    for pos in POS {
        let ws = &g[pos];
        let un: Vec<bool> = ws.iter().map(|w| !held.contains(w)).collect();
        let gram = if gram_on { mean(ws, |w| slot_match(w).is_some() as u8 as f64) } else { f64::NAN };
        println!("{pos:8}{:8}{:8.2}{}{}{}{}{}", ws.len(), mean(ws, |w| length(w) as f64), pct(gram, 9), pct(mean(ws, |w| (allc[w] == 1) as u8 as f64), 8),
                 pct(mean(&un, |u| *u as u8 as f64), 8),
                 pct(ws.iter().zip(&un).filter(|(w, u)| **u && pre.contains(w.as_str())).count() as f64 / ws.len() as f64, 10),
                 pct(ws.iter().zip(&un).filter(|(w, u)| **u && suf.contains(w.as_str())).count() as f64 / ws.len() as f64, 10));
    }
    g
}

const ENDS: [&str; 22] = ["aiin", "ain", "aiiin", "ar", "al", "am", "as", "an", "oiin", "or", "ol", "om", "os", "dy", "edy", "eedy", "y", "ey", "eey", "chy", "shy", "ody"];
fn ending(w: &str) -> &'static str { ENDS.iter().filter(|e| w.ends_with(*e)).fold(None, |b: Option<&&str>, e| if b.map_or(true, |b| e.len() > b.len()) { Some(e) } else { b }).map_or("other", |e| *e) }
fn stem_vec<'a>(words: &'a [String], end: &str) -> HashMap<&'a str, f64> {
    let mut m = HashMap::new();
    for w in words.iter().filter(|w| ending(w) == end) { *m.entry(&w[..w.len() - end.len()]).or_insert(0.0) += 1.0; }
    m
}
fn cos(a: &HashMap<&str, f64>, b: &HashMap<&str, f64>) -> f64 {
    let g = |m: &HashMap<&str, f64>, k: &str| *m.get(k).unwrap_or(&0.0);
    let ks: HashSet<&&str> = a.keys().chain(b.keys()).collect();
    let (xy, xx, yy) = ks.iter().fold((0.0, 0.0, 0.0), |(p, q, r), k| (p + g(a, k) * g(b, k), q + g(a, k).powi(2), r + g(b, k).powi(2)));
    if xx > 0.0 && yy > 0.0 { xy / (xx * yy).sqrt() } else { f64::NAN }
}
/// sort by key descending, stable, NaN last-ish like Python's comparisons of -nan
fn sort_desc(v: &mut Vec<&'static str>, f: &dyn Fn(&str) -> f64) { v.sort_by(|a, b| f(b).partial_cmp(&f(a)).unwrap_or(std::cmp::Ordering::Equal)); }
fn rest(g: &Groups) -> Vec<String> { [g["middle"].clone(), g["second"].clone(), g["penult"].clone()].concat() }

fn main() {
    let d = std::env::args().nth(1).expect("usage: abbrev <data_dir>");
    let dt = Data::load(&d);
    let e = Edge::new(&dt);
    let mut rng = Rng(77);
    let glen = |w: &str| glyph_units(w).len();
    let la = voy_layout(&dt.pages, 'A');
    let wl: Vec<f64> = e.lb.iter().flatten().map(|(_, l)| (l.iter().map(|w| w.len()).sum::<usize>() + l.len() - 1) as f64).collect();
    let width = (wl.iter().sum::<f64>() / wl.len() as f64).round() as usize;
    let gb = report("Voynich B", &lines_of(&e.lb), &glen, &mut rng);
    let ga = report("Voynich A", &lines_of(&la), &glen, &mut rng);
    let mut grng = Rng(11); for _ in 0..2 { let _ = dt.nonsense_lines(&mut grng); } // as abbrev.py: third draw
    let nl: Vec<Vec<String>> = nonsense_layout(dt.nonsense_lines(&mut grng)).into_iter().flatten().map(|x| x.1).filter(|l| l.len() >= 4).collect();
    report("nonsense (self-citation, own lines)", &nl, &glen, &mut rng);
    let clen = |w: &str| w.chars().count();
    report(&format!("Caesar wrapped at {width} characters"), &wrap(&dt.lat, width), &clen, &mut rng);
    report(&format!("Dante wrapped at {width} characters"), &wrap(&dt.ita, width), &clen, &mut rng);

    for (name, g) in [("Voynich B", &gb), ("Voynich A", &ga)] {
        let (mid, last) = (rest(g), &g["last"]);
        let (cm, cl) = (counter(mid.iter().map(|w| ending(w))), counter(last.iter().map(|w| ending(w))));
        let c = |m: &HashMap<&str, usize>, k: &str| *m.get(k).unwrap_or(&0) as f64;
        let (nm, nl) = (mid.len() as f64, last.len() as f64);
        let ratio = |e: &str| (c(&cl, e) / nl) / (c(&cm, e) / nm).max(1e-9);
        println!("\n{name}: endings, share among middle words -> among line-last words (ratio)");
        let mut rows: Vec<&str> = ENDS.to_vec(); rows.push("other"); sort_desc(&mut rows, &ratio);
        println!("  {}", rows.iter().filter(|e| c(&cm, e) + c(&cl, e) >= 20.0)
            .map(|e| format!("{e} {}->{} (x{:.1})", pct(c(&cm, e) / nm, 0), pct(c(&cl, e) / nl, 0), ratio(e))).collect::<Vec<_>>().join("  "));
        for (fam, members, mm) in [("a-", vec!["aiin", "ain", "aiiin", "ar", "al", "am", "as", "an"], "am"), ("o-", vec!["oiin", "or", "ol", "om", "os"], "om")] {
            let fm = members.iter().map(|e| c(&cm, e)).sum::<f64>() / nm; let fl = members.iter().map(|e| c(&cl, e)).sum::<f64>() / nl;
            let (m1, m2) = (c(&cm, mm) / nm, c(&cl, mm) / nl);
            println!("  family {fam}: share of all words {} middle -> {} last;  its -m member {} -> {};  other members {} -> {}",
                     pct(fm, 0), pct(fl, 0), pct(m1, 0), pct(m2, 0), pct(fm - m1, 0), pct(fl - m2, 0));
        }
        let stems_m = counter(last.iter().filter(|w| w.ends_with('m') && w.len() > 1).map(|w| &w[..w.len() - 1]));
        let midset = counter(mid.iter().map(|w| w.as_str()));
        let has = |w: String| midset.contains_key(w.as_str());
        let tot: usize = stems_m.values().sum();
        let found: usize = stems_m.iter().filter(|(s, _)| ["iin", "in", "r", "l", "s", "n", "iiin"].iter().any(|e| has(format!("{s}{e}")))).map(|x| *x.1).sum();
        println!("  line-final -m words whose stem also appears mid-line with another a/o ending (stem+iin/in/r/l/s/n): {found} of {tot} ({:.0}%);  same stem + m mid-line: {} of {tot}",
                 100.0 * found as f64 / tot.max(1) as f64, stems_m.iter().filter(|(s, _)| has(format!("{s}m"))).map(|x| *x.1).sum::<usize>());
    }
    for (name, g) in [("Voynich B", &gb), ("Voynich A", &ga)] {
        let (mid, last) = (rest(g), &g["last"]);
        let am = stem_vec(last, "am");
        let mut top: Vec<(&&str, &f64)> = am.iter().collect(); top.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap().then(a.0.cmp(b.0)));
        let mut cands = vec!["aiin", "ain", "ar", "al", "edy", "eedy", "ey", "eey", "y", "dy", "ol", "or", "am"];
        let f = |e: &str| cos(&am, &stem_vec(&mid, e)); sort_desc(&mut cands, &f);
        println!("\n{name}: stems before line-final -am ({} words), similarity to stems before each ending mid-line (cosine; top stems at line end: {})",
                 am.values().sum::<f64>(), top.iter().take(6).map(|x| if x.0.is_empty() { "-" } else { x.0 }).collect::<Vec<_>>().join(", "));
        println!("  {}", cands.iter().map(|e| format!("{e} {:.2}", f(e))).collect::<Vec<_>>().join("  "));
        println!("  baseline, same ending line end vs mid-line: {}", ["aiin", "ar", "al", "edy", "y"].iter().map(|e| format!("{e} {:.2}", cos(&stem_vec(last, e), &stem_vec(&mid, e)))).collect::<Vec<_>>().join("  "));
    }
    for (name, g) in [("Voynich B", &gb), ("Voynich A", &ga)] {
        let (mid, last) = (rest(g), &g["last"]);
        for short in ["y", "dy"] {
            let v = stem_vec(last, short);
            let mut cands = vec!["y", "dy", "edy", "eedy", "ey", "eey", "aiin", "ar", "al", "ol"];
            let f = |e: &str| cos(&v, &stem_vec(&mid, e)); sort_desc(&mut cands, &f);
            println!("{name}: stems before line-final -{short} ({} words) vs stems before mid-line endings: {}", v.values().sum::<f64>(),
                     cands.iter().map(|e| format!("{e} {:.2}", f(e))).collect::<Vec<_>>().join("  "));
        }
    }
}
