//! Round 24 (counting only, no solver): three questions about Voynich lines.
//! 1. Do lines fill a width, and does the room left steer word choice? Within-page variance of line length
//!    (characters + spaces) against a null that shuffles a page's words among its lines, keeping each line's word
//!    count; and the correlation of the first / last word's length with the length of the rest of the line.
//! 2. Is a paragraph's first line its own class beyond its first word? Word-form distance (JSD) between first lines'
//!    words 2+ and other lines' words 2+, against random line sets of the same size from the same pages; again after
//!    reading p as k and f as t.
//! 3. Why do -edy/-ey thin at line end? Share by position, which endings gain at line end, and whether the stems
//!    in front of -edy/-ey stay at line end (ending swapped) or go (other words chosen).
//! Paragraph-last lines are left out of part 1 (they end early). Usage: linestats <data_dir>
use solver::{cb::norm, dec::*, edges::*, setup::*, *};
use std::collections::HashMap;

type Pg = Vec<(bool, Vec<String>)>;
fn width(l: &[String]) -> f64 { l.iter().map(|w| w.len()).sum::<usize>() as f64 + l.len() as f64 - 1.0 }
fn mean(x: &[f64]) -> f64 { x.iter().sum::<f64>() / x.len() as f64 }
fn corr(x: &[f64], y: &[f64]) -> f64 {
    let (mx, my) = (mean(x), mean(y));
    let (sxy, sxx, syy) = x.iter().zip(y).fold((0.0, 0.0, 0.0), |a, (a1, b1)| (a.0 + (a1 - mx) * (b1 - my), a.1 + (a1 - mx).powi(2), a.2 + (b1 - my).powi(2)));
    sxy / (sxx * syy).sqrt()
}
/// lines of each page that are not paragraph-last (next line starts a paragraph, or last on the page)
fn full_lines(pages: &[Pg]) -> Vec<Vec<Vec<String>>> {
    pages.iter().map(|pg| (0..pg.len()).filter(|&i| i + 1 < pg.len() && !pg[i + 1].0).map(|i| pg[i].1.clone()).filter(|l| !l.is_empty()).collect()).collect()
}
/// (within-page variance of line width, corr(first word length, rest), corr(last word length, rest), corr(word
/// count, mean word length)); the first two within lines of the same word count (both variables centred on their
/// word-count mean), lines of 3+ words; the last within pages (centred on page means)
fn width_stats(pages: &[Vec<Vec<String>>]) -> (f64, f64, f64, f64) {
    let (mut ss, mut n) = (0.0, 0.0);
    let (mut cn, mut cl) = (Vec::new(), Vec::new());
    let mut by_n: HashMap<usize, Vec<(f64, f64, f64, f64)>> = HashMap::new();
    for pg in pages {
        if pg.len() < 2 { continue; }
        let ws: Vec<f64> = pg.iter().map(|l| width(l)).collect();
        let m = mean(&ws);
        ss += ws.iter().map(|w| (w - m).powi(2)).sum::<f64>(); n += ws.len() as f64;
        let ns: Vec<f64> = pg.iter().map(|l| l.len() as f64).collect();
        let ml: Vec<f64> = pg.iter().map(|l| (width(l) + 1.0) / l.len() as f64 - 1.0).collect();
        let (mn, mm) = (mean(&ns), mean(&ml));
        cn.extend(ns.iter().map(|x| x - mn)); cl.extend(ml.iter().map(|x| x - mm));
        for l in pg.iter().filter(|l| l.len() >= 3) {
            let (f, la) = (l[0].len() as f64, l[l.len() - 1].len() as f64);
            by_n.entry(l.len()).or_default().push((f, width(&l[1..]), la, width(&l[..l.len() - 1])));
        }
    }
    let (mut a, mut b, mut c, mut d) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for v in by_n.values().filter(|v| v.len() >= 5) {
        let mu: Vec<f64> = (0..4).map(|k| mean(&v.iter().map(|t| [t.0, t.1, t.2, t.3][k]).collect::<Vec<_>>())).collect();
        for t in v { a.push(t.0 - mu[0]); b.push(t.1 - mu[1]); c.push(t.2 - mu[2]); d.push(t.3 - mu[3]); }
    }
    (ss / n, corr(&a, &b), corr(&c, &d), corr(&cn, &cl))
}
fn shuffle_pages(pages: &[Vec<Vec<String>>], rng: &mut Rng) -> Vec<Vec<Vec<String>>> {
    pages.iter().map(|pg| {
        let mut ws: Vec<String> = pg.concat(); rng.shuffle(&mut ws);
        let mut it = ws.into_iter();
        pg.iter().map(|l| (&mut it).take(l.len()).collect()).collect()
    }).collect()
}
fn wrap_pages(words: &[String], width: usize) -> Vec<Pg> {
    let (mut lines, mut cur, mut n): (Vec<Vec<String>>, Vec<String>, usize) = (Vec::new(), Vec::new(), 0);
    for w in words.iter().take(23000) {
        if !cur.is_empty() && n + 1 + w.len() > width { lines.push(std::mem::take(&mut cur)); n = 0; }
        n += if cur.is_empty() { 0 } else { 1 } + w.len(); cur.push(w.clone());
    }
    lines.chunks(25).map(|c| c.iter().enumerate().map(|(i, l)| (i == 0, l.clone())).collect()).collect()
}
fn cut_pages(words: &[String], lens: &[usize]) -> Vec<Pg> {
    let (mut lines, mut i) = (Vec::new(), 0);
    for &k in lens { if i + k > words.len() { break; } lines.push(words[i..i + k].to_vec()); i += k; }
    lines.chunks(25).map(|c| c.iter().enumerate().map(|(i, l)| (i == 0, l.clone())).collect()).collect()
}

fn jsd_counts(a: &HashMap<&str, f64>, b: &HashMap<&str, f64>) -> f64 {
    let (sa, sb) = (a.values().sum::<f64>(), b.values().sum::<f64>());
    let h = |p: f64| if p > 0.0 { -p * p.log2() } else { 0.0 };
    let mut keys: Vec<&&str> = a.keys().chain(b.keys()).collect(); keys.sort(); keys.dedup();
    keys.iter().map(|k| { let (p, q) = (a.get(**k).unwrap_or(&0.0) / sa, b.get(**k).unwrap_or(&0.0) / sb); h((p + q) / 2.0) - (h(p) + h(q)) / 2.0 }).sum()
}
/// JSD between words 2+ of the chosen lines and words 2+ of the other lines
fn split_jsd(pages: &[Vec<(bool, Vec<String>)>]) -> f64 {
    let (mut a, mut b): (HashMap<&str, f64>, HashMap<&str, f64>) = (HashMap::new(), HashMap::new());
    for pg in pages { for (sel, l) in pg { for w in l.iter().skip(1) { *if *sel { &mut a } else { &mut b }.entry(w.as_str()).or_default() += 1.0; } } }
    jsd_counts(&a, &b)
}
fn first_line_test(name: &str, pages: &[Pg], rng: &mut Rng) {
    for (label, map) in [("as written", false), ("p read as k, f as t", true)] {
        let pages: Vec<Pg> = pages.iter().map(|pg| pg.iter().map(|(s, l)| (*s, l.iter().map(|w| if map { w.replace('p', "k").replace('f', "t") } else { w.clone() }).collect())).collect()).collect();
        let real = split_jsd(&pages);
        let null: Vec<f64> = (0..200).map(|_| split_jsd(&pages.iter().map(|pg| {
            let k = pg.iter().filter(|x| x.0).count();
            let mut idx: Vec<usize> = (0..pg.len()).collect(); rng.shuffle(&mut idx);
            let chosen: Vec<bool> = (0..pg.len()).map(|i| idx[..k].contains(&i)).collect();
            pg.iter().zip(chosen).map(|((_, l), c)| (c, l.clone())).collect()
        }).collect::<Vec<Pg>>())).collect();
        let (m, sd) = (mean(&null), (null.iter().map(|x| (x - mean(&null)).powi(2)).sum::<f64>() / null.len() as f64).sqrt());
        println!("  {name:10} {label:22} JSD first lines vs others {real:.4}   random line sets {m:.4} ± {sd:.4}   z {:+.1}", (real - m) / sd);
        if map {
            let (mut a, mut b): (HashMap<&str, f64>, HashMap<&str, f64>) = (HashMap::new(), HashMap::new());
            for pg in &pages { for (sel, l) in pg { for w in l.iter().skip(1) { *if *sel { &mut a } else { &mut b }.entry(w.as_str()).or_default() += 1.0; } } }
            let (sa, sb) = (a.values().sum::<f64>(), b.values().sum::<f64>());
            let mut over: Vec<(&str, f64, f64)> = a.iter().filter(|x| *x.1 >= 4.0).map(|(w, c)| (*w, *c, (c / sa) / ((b.get(w).unwrap_or(&0.0) + 0.5) / sb))).collect();
            over.sort_by(|x, y| y.2.partial_cmp(&x.2).unwrap());
            println!("  {name:10} most over-represented in first lines (after the mapping; count, ratio): {}", over.iter().take(12).map(|x| format!("{} {} x{:.0}", x.0, x.1, x.2)).collect::<Vec<_>>().join(", "));
        }
    }
    let share = |sel: bool, f: &dyn Fn(&str) -> bool| {
        let ws: Vec<&String> = pages.iter().flatten().filter(|x| x.0 == sel).flat_map(|x| x.1.iter().skip(1)).collect();
        (ws.iter().filter(|w| f(w)).count() as f64 / ws.len() as f64, ws.len())
    };
    for (lab, f) in [("contain p or f", &(|w: &str| w.contains('p') || w.contains('f')) as &dyn Fn(&str) -> bool),
                     ("contain k or t", &|w: &str| w.contains('k') || w.contains('t')), ("contain any gallows", &|w: &str| w.contains(['k', 't', 'p', 'f']))] {
        let ((a, na), (b, nb)) = (share(true, f), share(false, f));
        println!("  {name:10} words 2+ that {lab:20} first lines {:5.1}% (of {na})   other lines {:5.1}% (of {nb})", 100.0 * a, 100.0 * b);
    }
}

const ENDS: [&str; 22] = ["eedy", "edy", "eey", "ey", "dy", "y", "aiin", "ain", "iin", "in", "ar", "al", "am", "an", "or", "ol", "om", "s", "r", "l", "o", "d"];
fn split_end(w: &str) -> (&str, &str) {
    ENDS.iter().find(|e| w.len() > e.len() && w.ends_with(*e)).map_or((w, "other"), |e| (&w[..w.len() - e.len()], *e))
}
fn is_e(w: &str) -> bool { w.ends_with("edy") || w.ends_with("ey") }
fn endings_test(name: &str, pages: &[Pg]) {
    let lines: Vec<&Vec<String>> = pages.iter().flatten().map(|x| &x.1).filter(|l| l.len() >= 6).collect();
    let pos = |l: &Vec<String>, k: usize| -> usize { let n = l.len(); if k == 0 { 0 } else if k == 1 { 1 } else if k == n - 1 { 5 } else if k == n - 2 { 4 } else if k == 2 { 2 } else { 3 } };
    let mut cnt = [[0.0f64; 2]; 6];
    for l in &lines { for (k, w) in l.iter().enumerate() { let p = pos(l, k); cnt[p][0] += 1.0; if is_e(w) { cnt[p][1] += 1.0; } } }
    println!("  {name}: share of -edy/-ey words by position (lines of 6+ words): {}", ["first", "2nd", "3rd", "middle", "penult", "last"].iter().enumerate()
        .map(|(p, s)| format!("{s} {:.1}%", 100.0 * cnt[p][1] / cnt[p][0])).collect::<Vec<_>>().join("  "));
    let lines: Vec<&Vec<String>> = pages.iter().flatten().map(|x| &x.1).filter(|l| l.len() >= 4).collect();
    let mid: Vec<&String> = lines.iter().flat_map(|l| l[1..l.len() - 1].iter()).collect();
    let last: Vec<&String> = lines.iter().map(|l| l.last().unwrap()).collect();
    let share = |ws: &[&String], e: &str| ws.iter().filter(|w| split_end(w).1 == e).count() as f64 / ws.len() as f64;
    let mut rows: Vec<(&str, f64, f64)> = ENDS.iter().chain(["other"].iter()).map(|e| (*e, share(&mid, e), share(&last, e))).collect();
    rows.sort_by(|a, b| (b.2 - b.1).partial_cmp(&(a.2 - a.1)).unwrap());
    println!("  {name}: ending share mid-line -> line-last (lines of 4+ words), by change: {}", rows.iter().map(|r| format!("-{} {:.1}->{:.1}", r.0, 100.0 * r.1, 100.0 * r.2)).collect::<Vec<_>>().join("  "));
    // stems in front of -edy/-ey mid-line: are they as common at line end (ending swapped) or rarer (words avoided)?
    let stem_e: HashMap<&str, f64> = mid.iter().filter(|w| is_e(w)).fold(HashMap::new(), |mut m, w| { *m.entry(split_end(w).0).or_default() += 1.0; m });
    let tot: f64 = stem_e.values().sum();
    let in_e = |ws: &[&String]| ws.iter().filter(|w| stem_e.contains_key(split_end(w).0)).count() as f64 / ws.len() as f64;
    let w_e = |ws: &[&String]| ws.iter().filter(|w| is_e(w)).count() as f64 / ws.len() as f64;
    println!("  {name}: words whose stem takes -edy/-ey mid-line: mid {:.1}%  last {:.1}%  (x{:.2});  -edy/-ey words themselves: mid {:.1}%  last {:.1}%  (x{:.2})",
             100.0 * in_e(&mid), 100.0 * in_e(&last), in_e(&last) / in_e(&mid), 100.0 * w_e(&mid), 100.0 * w_e(&last), w_e(&last) / w_e(&mid));
    fullness_test(name, pages, true);
    let top: Vec<(&str, f64)> = { let mut v: Vec<(&str, f64)> = stem_e.iter().map(|(k, v)| (*k, *v)).collect(); v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap()); v.into_iter().take(6).collect() };
    for (s, c) in top {
        let ends = |ws: &[&String]| { let v: Vec<&str> = ws.iter().filter(|w| split_end(w).0 == s).map(|w| split_end(w).1).collect(); let n = v.len() as f64;
            let mut m: Vec<(&str, usize)> = most_common(&v); m.truncate(4); (n, m.into_iter().map(|(e, k)| format!("-{e} {:.0}%", 100.0 * k as f64 / n)).collect::<Vec<_>>().join(" ")) };
        let ((nm, em), (nl, el)) = (ends(&mid), ends(&last));
        println!("    stem {s:6} ({:.1}% of mid -edy/-ey): mid-line {nm:4} words, {em:40} | line-last {nl:3} words, {el}", 100.0 * c / tot);
    }
}

/// first and last word of each line by how wide the words between them are (terciles, relative to the page mean;
/// paragraph-last lines left out). If the last word is fitted to the room left, it shrinks with fuller lines more than
/// the first word does. With `ends`, also the Voynich ending shares.
fn fullness_test(name: &str, pages: &[Pg], ends: bool) {
    let fl = full_lines(pages);
    let mut rows: Vec<(f64, &str, &str)> = Vec::new();
    for pg in &fl {
        let ls: Vec<&Vec<String>> = pg.iter().filter(|l| l.len() >= 4).collect();
        if ls.len() < 2 { continue; }
        let mw = mean(&ls.iter().map(|l| width(&l[1..l.len() - 1])).collect::<Vec<_>>());
        for l in ls { rows.push((width(&l[1..l.len() - 1]) - mw, l[0].as_str(), l.last().unwrap().as_str())); }
    }
    rows.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let k = rows.len() / 3;
    println!("  {name}: first and last word by how wide the words between them are ({} lines; narrowest third / middle / widest third):", rows.len());
    let all: Vec<(&str, &dyn Fn(&str) -> bool)> = vec![("-am", &|w: &str| split_end(w).1 == "am"), ("-y (not -dy/-ey)", &|w: &str| split_end(w).1 == "y"),
                     ("-edy/-ey", &|w: &str| is_e(w)), ("length", &|_: &str| true)];
    for (lab, f) in all.into_iter().filter(|x| ends || x.0 == "length") {
        let cell = |r: &[(f64, &str, &str)], last: bool| { let ws: Vec<&str> = r.iter().map(|x| if last { x.2 } else { x.1 }).collect();
            if lab == "length" { format!("{:.2}", mean(&ws.iter().map(|w| w.len() as f64).collect::<Vec<_>>())) }
            else { format!("{:.1}%", 100.0 * ws.iter().filter(|w| f(w)).count() as f64 / ws.len() as f64) } };
        let parts = [&rows[..k], &rows[k..2 * k], &rows[2 * k..]];
        println!("    {lab:18} first word {:>24}   last word {}", parts.iter().map(|r| cell(r, false)).collect::<Vec<_>>().join(" / "), parts.iter().map(|r| cell(r, true)).collect::<Vec<_>>().join(" / "));
    }
}

fn main() {
    let d = std::env::args().nth(1).expect("usage: linestats <data_dir>");
    let dt = Data::load(&d);
    let (lb, la) = (voy_layout(&dt.pages, 'B'), voy_layout(&dt.pages, 'A'));
    let lat = norm(&dt.lat); let ita = norm(&dt.ita);
    let b_lens: Vec<usize> = lb.iter().flatten().map(|x| x.1.len()).collect();
    let mut rng = Rng(24);
    let nonsense = nonsense_layout(dt.nonsense_lines(&mut rng));
    let texts: Vec<(&str, Vec<Pg>)> = vec![("Voynich B", lb.clone()), ("Voynich A", la.clone()), ("Caesar wrapped at 56", wrap_pages(&lat, 56)),
        ("Dante wrapped at 56", wrap_pages(&ita, 56)), ("Caesar in B's word counts", cut_pages(&lat, &b_lens)), ("nonsense, own lines", nonsense)];
    println!("1. Do lines fill a width? (paragraph-last lines left out; null = words shuffled among the lines of each page)");
    println!("  {:28}{:>10}{:>10}{:>8}{:>22}{:>22}{:>24}", "text", "var real", "var null", "ratio", "first word vs rest", "last word vs rest", "words/line vs length");
    for (name, pages) in &texts {
        let fl = full_lines(pages);
        let (v, cf, cl, cw) = width_stats(&fl);
        let nulls: Vec<(f64, f64, f64, f64)> = (0..50).map(|_| width_stats(&shuffle_pages(&fl, &mut rng))).collect();
        let m = |f: &dyn Fn(&(f64, f64, f64, f64)) -> f64| mean(&nulls.iter().map(f).collect::<Vec<_>>());
        let (vn, cfn, cln, cwn) = (m(&|x| x.0), m(&|x| x.1), m(&|x| x.2), m(&|x| x.3));
        println!("  {name:28}{v:10.1}{vn:10.1}{:8.2}{:>22}{:>22}{:>24}", v / vn, format!("{cf:+.3} (null {cfn:+.3})"), format!("{cl:+.3} (null {cln:+.3})"), format!("{cw:+.3} (null {cwn:+.3})"));
    }
    for (name, pages) in &texts { fullness_test(name, pages, false); }
    // Round 53 check: paragraph-first lines have longer first words, so the first word's shrinkage is also measured without them
    let no_first = |l: &[Pg]| -> Vec<Pg> { l.iter().map(|pg| (0..pg.len()).filter(|&i| !pg[i].0 && i + 1 < pg.len() && !pg[i + 1].0).map(|i| pg[i].clone()).chain([(false, vec![])]).collect()).collect() };
    fullness_test("Voynich B, no paragraph-first lines", &no_first(&lb), true);
    fullness_test("Voynich A, no paragraph-first lines", &no_first(&la), true);
    println!("\n2. Is the paragraph's first line its own class beyond its first word?");
    first_line_test("Voynich B", &lb, &mut rng);
    first_line_test("Voynich A", &la, &mut rng);
    println!("\n3. Why do -edy/-ey thin at line end?");
    endings_test("Voynich B", &lb);
    endings_test("Voynich A", &la);
}
