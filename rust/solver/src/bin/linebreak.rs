//! Port of analysis/linebreak.py (counting only, no solver): what happens at line breaks and line starts.
//! 1. Are lines self-contained? Excess mutual information between the end of one word and the start of the next,
//!    for pairs inside a line and across a line break (same paragraph); wrapped real text should show no difference.
//! 2. Line-first gallows: which mid-line onset do the remainders match?  3. Line-final -om: which endings share its stems?
//! Usage: linebreak <data_dir>
use solver::{dec::*, edges::*, setup::*, *};
use std::collections::{HashMap, HashSet};

type F = Box<dyn Fn(&str) -> String>;
fn excess(pairs: &[(String, String)], rng: &mut Rng) -> f64 {
    let xs: Vec<String> = pairs.iter().map(|p| p.0.clone()).collect();
    let mut ys: Vec<String> = pairs.iter().map(|p| p.1.clone()).collect();
    let null = (0..30).map(|_| { rng.shuffle(&mut ys); mi(&xs.iter().cloned().zip(ys.iter().cloned()).collect::<Vec<_>>()) }).sum::<f64>() / 30.0;
    mi(pairs) - null
}
fn pairs_of(layout: &Layout, fe: &F, fs: &F) -> (Vec<(String, String)>, Vec<(String, String)>) {
    let (mut inside, mut across) = (Vec::new(), Vec::new());
    for pg in layout {
        let mut prev: Option<&Vec<String>> = None;
        for (ps, ws) in pg {
            inside.extend(ws.windows(2).map(|p| (fe(&p[0]), fs(&p[1]))));
            if let Some(p) = prev { if !p.is_empty() && !*ps { across.push((fe(p.last().unwrap()), fs(&ws[0]))); } }
            prev = Some(ws);
        }
    }
    (inside, across)
}
fn wrapped_layout(words: &[String], width: usize) -> Layout {
    let (mut lines, mut cur, mut n): (Vec<Vec<String>>, Vec<String>, usize) = (Vec::new(), Vec::new(), 0);
    for w in words {
        let wl = w.chars().count();
        if !cur.is_empty() && n + 1 + wl > width { lines.push(std::mem::take(&mut cur)); n = 0; }
        n += if cur.is_empty() { 0 } else { 1 } + wl; cur.push(w.clone());
    }
    lines.chunks(30).map(|c| c.iter().enumerate().map(|(i, l)| (i % 12 == 0, l.clone())).collect()).collect()
}
/// Dante by his own verse lines; stanza breaks start paragraphs
fn verse_layout(path: &str) -> Layout {
    let raw = String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned();
    let (a, b) = (raw.find("*** START").unwrap(), raw.find("*** END").unwrap());
    let (mut lines, mut par) = (Vec::new(), true);
    for l in raw[a..b].lines().skip(1) {
        let ws: Vec<String> = l.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '\'')).map(|w| letters(&[w.to_lowercase()])).filter(|w| !w.is_empty()).collect();
        if ws.is_empty() { par = true; continue; }
        lines.push((par, ws)); par = false;
    }
    lines.chunks(30).map(|c| c.to_vec()).collect()
}
/// undo the known line-edge forms: leading gallows off line-first words; line-final -am/-om back to the stem's
/// commonest mid-line a-/o-ending; any other final m off
fn normalize_edges(layout: &Layout) -> Layout {
    let mut mid: HashMap<&str, usize> = HashMap::new();
    for (_, ws) in layout.iter().flatten() { if ws.len() > 2 { for w in &ws[1..ws.len() - 1] { *mid.entry(w).or_insert(0) += 1; } } }
    let get = |w: &str| *mid.get(w).unwrap_or(&0);
    let fix_last = |w: &str| -> String {
        for (tail, ends) in [("am", ["ar", "aiin", "al"]), ("om", ["or", "oiin", "ol"])] {
            if w.ends_with(tail) && w.len() > 2 {
                let st = &w[..w.len() - 2];
                let best = ends.iter().fold(ends[0], |b, e| if get(&format!("{st}{e}")) > get(&format!("{st}{b}")) { e } else { b });
                return format!("{st}{}", if get(&format!("{st}{best}")) > 0 { best } else { ends[0] });
            }
        }
        if w.ends_with('m') && w.len() > 1 { w[..w.len() - 1].to_string() } else { w.to_string() }
    };
    let fix_first = |w: &str| GALLOWS.iter().find(|g| w.starts_with(*g) && w.len() > g.len()).map_or(w.to_string(), |g| w[g.len()..].to_string());
    layout.iter().map(|pg| pg.iter().map(|(ps, ws)| (*ps, if ws.len() > 1 {
        let mut v = vec![fix_first(&ws[0])]; v.extend(ws[1..ws.len() - 1].iter().cloned()); v.push(fix_last(&ws[ws.len() - 1])); v
    } else { ws.clone() })).collect()).collect()
}
fn cos(a: &HashMap<String, f64>, b: &HashMap<String, f64>) -> f64 {
    let g = |m: &HashMap<String, f64>, k: &String| *m.get(k).unwrap_or(&0.0);
    let ks: HashSet<&String> = a.keys().chain(b.keys()).collect();
    let (xy, xx, yy) = ks.iter().fold((0.0, 0.0, 0.0), |(p, q, r), k| (p + g(a, k) * g(b, k), q + g(a, k).powi(2), r + g(b, k).powi(2)));
    if xx > 0.0 && yy > 0.0 { xy / (xx * yy).sqrt() } else { f64::NAN }
}
fn fcount<I: Iterator<Item = String>>(it: I) -> HashMap<String, f64> { let mut m = HashMap::new(); for x in it { *m.entry(x).or_insert(0.0) += 1.0; } m }
const ONSETS: [&str; 16] = ["p", "t", "k", "f", "qok", "qot", "ok", "ot", "q", "o", "ch", "sh", "d", "s", "y", ""];
fn onset(w: &str) -> &'static str { ONSETS.iter().filter(|o| !o.is_empty() && w.starts_with(*o)).fold("", |b, o| if o.len() > b.len() { o } else { b }) }
fn desc(v: &mut Vec<&str>, s: &HashMap<&str, f64>) { v.sort_by(|a, b| s[b].partial_cmp(&s[a]).unwrap_or(std::cmp::Ordering::Equal)); }

fn main() {
    let d = std::env::args().nth(1).expect("usage: linebreak <data_dir>");
    let dt = Data::load(&d);
    let e = Edge::new(&dt);
    let mut rng = Rng(88);
    let la = voy_layout(&dt.pages, 'A');
    let mut grng = Rng(11); for _ in 0..2 { let _ = dt.nonsense_lines(&mut grng); }
    let texts: Vec<(&str, Layout, bool)> = vec![("Voynich B", e.lb.clone(), true), ("Voynich A", la.clone(), true),
        ("Voynich B, edges undone", normalize_edges(&e.lb), true), ("Voynich A, edges undone", normalize_edges(&la), true),
        ("nonsense (own lines)", nonsense_layout(dt.nonsense_lines(&mut grng)), true),
        ("Dante by verse lines", verse_layout(&format!("{d}/pg1012.txt")), false),
        ("Caesar wrapped at 56", wrapped_layout(&dt.lat, 56), false), ("Dante wrapped at 56", wrapped_layout(&dt.ita, 56), false)];
    println!("1. Excess mutual information (bits) between the end of a word and the start of the next; inside-line pairs are");
    println!("   subsampled to the number of across-break pairs so both estimates carry the same small-sample bias");
    println!("{:24}{:>13} | {:>27} | {:>23} | {:>21}", "text", "pairs across", "last glyph -> first glyph", "last 2 -> first 2", "whole word -> word");
    println!("{:24}{:>13} | {:>13}{:>14} | {:>11}{:>12} | {:>10}{:>11}", "", "", "inside", "across", "inside", "across", "inside", "across");
    for (name, lay, voy) in &texts {
        let fns: Vec<(F, F)> = if *voy { vec![
            (Box::new(|w| glyph_units(w).last().unwrap().clone()), Box::new(|w| glyph_units(w)[0].clone())),
            (Box::new(|w| { let g = glyph_units(w); g[g.len().saturating_sub(2)..].concat() }), Box::new(|w| glyph_units(w).iter().take(2).cloned().collect())),
            (Box::new(|w| w.to_string()), Box::new(|w| w.to_string()))]
        } else { vec![
            (Box::new(|w| w.chars().last().unwrap().to_string()), Box::new(|w| w.chars().next().unwrap().to_string())),
            (Box::new(|w| { let c: Vec<char> = w.chars().collect(); c[c.len().saturating_sub(2)..].iter().collect() }), Box::new(|w| w.chars().take(2).collect())),
            (Box::new(|w| w.to_string()), Box::new(|w| w.to_string()))] };
        let mut row = Vec::new(); let mut nacr = 0;
        for (fe, fs) in &fns {
            let (mut ins, acr) = pairs_of(lay, fe, fs);
            rng.shuffle(&mut ins); ins.truncate(acr.len()); nacr = acr.len();
            row.push(excess(&ins, &mut rng)); row.push(excess(&acr, &mut rng));
        }
        println!("{name:24}{nacr:13} | {:13.3}{:14.3} | {:11.3}{:12.3} | {:10.3}{:11.3}", row[0], row[1], row[2], row[3], row[4], row[5]);
    }

    println!("\n2. Line-first words beginning with a gallows: share of line-first vs mid-line words, and which mid-line onset's");
    println!("   remainders the line-first remainders match (cosine of remainder counts; '' = the remainder is itself a mid-line word)");
    for (name, lay) in [("Voynich B", &e.lb), ("Voynich A", &la)] {
        let lines: Vec<&Vec<String>> = lay.iter().flatten().map(|x| &x.1).filter(|l| l.len() >= 4).collect();
        let first: Vec<&String> = lines.iter().map(|l| &l[0]).collect();
        let mid: Vec<&String> = lines.iter().flat_map(|l| l[2..l.len() - 2].iter()).collect();
        for g in ["p", "t", "k", "f"] {
            let sf = first.iter().filter(|w| w.starts_with(g) && !w.starts_with("ch")).count() as f64 / first.len() as f64;
            let sm = mid.iter().filter(|w| w.starts_with(g)).count() as f64 / mid.len() as f64;
            let rem = fcount(first.iter().filter(|w| w.starts_with(g) && w.len() > g.len()).map(|w| w[g.len()..].to_string()));
            let sims: HashMap<&str, f64> = ONSETS.iter().map(|o| (*o, cos(&rem, &if o.is_empty() { fcount(mid.iter().map(|w| w.to_string())) }
                else { fcount(mid.iter().filter(|w| onset(w) == *o).map(|w| w[o.len()..].to_string())) }))).collect();
            let mut top: Vec<&str> = ONSETS.to_vec(); desc(&mut top, &sims);
            println!("  {name}: line-first {g}- {:.1}% (mid-line {:.1}%, x{:.1}); remainders after {g}- ({}) best match: {}", 100.0 * sf, 100.0 * sm, sf / sm.max(1e-9),
                     rem.values().sum::<f64>(), top[..4].iter().map(|o| format!("{} {:.2}", if o.is_empty() { "bare word" } else { o }, sims[o])).collect::<Vec<_>>().join("  "));
        }
    }
    println!("\n3. Line-final -om: stems compared with the stems before mid-line endings (cosine)");
    let ends = ["or", "ol", "oiin", "os", "om", "ar", "aiin", "al", "am", "y", "dy", "edy"];
    for (name, lay) in [("Voynich B", &e.lb), ("Voynich A", &la)] {
        let lines: Vec<&Vec<String>> = lay.iter().flatten().map(|x| &x.1).filter(|l| l.len() >= 4).collect();
        let mid: Vec<&String> = lines.iter().flat_map(|l| l[1..l.len() - 1].iter()).collect();
        let om = fcount(lines.iter().map(|l| l.last().unwrap()).filter(|w| w.ends_with("om")).map(|w| w[..w.len() - 2].to_string()));
        let sims: HashMap<&str, f64> = ends.iter().map(|e| (*e, cos(&om, &fcount(mid.iter().filter(|w| w.ends_with(e)).map(|w| w[..w.len() - e.len()].to_string()))))).collect();
        let mut s: Vec<&str> = ends.to_vec(); desc(&mut s, &sims);
        println!("  {name}: {} line-final -om words; {}", om.values().sum::<f64>(), s.iter().map(|e| format!("{e} {:.2}", sims[e])).collect::<Vec<_>>().join("  "));
    }
}
