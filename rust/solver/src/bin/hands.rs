//! Port of analysis/hands.py (counting only). (1) Per scribe (Davis' hands, $H): do the line-unit effect and the
//! line-edge forms hold for every hand? (2) Zodiac labels' o-: is the remainder an ordinary paragraph word?
//! Usage: hands <data_dir>
use solver::{dec::*, *};

fn excess(ps: &[(String, String)], rng: &mut Rng) -> f64 {
    let xs: Vec<String> = ps.iter().map(|p| p.0.clone()).collect(); let mut ys: Vec<String> = ps.iter().map(|p| p.1.clone()).collect();
    mi(ps) - (0..30).map(|_| { rng.shuffle(&mut ys); mi(&xs.iter().cloned().zip(ys.iter().cloned()).collect::<Vec<_>>()) }).sum::<f64>() / 30.0
}
fn pct(x: f64, w: usize) -> String { format!("{:>w$}", format!("{:.1}%", 100.0 * x)) }
fn share<F: Fn(&String) -> bool>(v: &[&String], f: F) -> f64 { v.iter().filter(|w| f(w)).count() as f64 / v.len() as f64 }

fn main() {
    let d = std::env::args().nth(1).expect("usage: hands <data_dir>");
    let pages = parse_zl(&format!("{d}/ZL3b-n.txt"));
    let mut rng = Rng(99);
    let lastg = |w: &String| glyph_units(w).last().unwrap().clone();
    let firstg = |w: &String| glyph_units(w)[0].clone();
    println!("1. per scribe (paragraph text only)");
    println!("{:6}{:5}{:>7}{:>7} | {:>16}{:>8} | {:>14}{:>7} | {:>14}{:>8}", "hand", "lang", "words", "lines", "junction inside", "across", "line-first p-", "mid p-", "line-last -am", "mid -am");
    for h in ['1', '2', '3', '4', '5'] { for l in ['A', 'B'] {
        let lay: Layout = pages.iter().filter(|p| p.v.get(&'H') == Some(&h) && p.v.get(&'L') == Some(&l))
            .map(|p| p.lines.iter().filter(|x| x.kind == 'P' && x.words.iter().any(|w| w.is_some()))
                .map(|x| (x.pos == '@', x.words.iter().flatten().cloned().collect())).collect()).collect();
        let lines: Vec<&Vec<String>> = lay.iter().flatten().map(|x| &x.1).filter(|w| !w.is_empty()).collect();
        let nw: usize = lines.iter().map(|x| x.len()).sum();
        if nw < 800 { continue; }
        let mut ins: Vec<(String, String)> = lines.iter().flat_map(|x| x.windows(2).map(|p| (lastg(&p[0]), firstg(&p[1])))).collect();
        let acr: Vec<(String, String)> = lay.iter().flat_map(|pg| pg.windows(2).filter(|p| !p[0].1.is_empty() && !p[1].1.is_empty() && !p[1].0)
            .map(|p| (lastg(p[0].1.last().unwrap()), firstg(&p[1].1[0])))).collect();
        rng.shuffle(&mut ins); ins.truncate(acr.len());
        let long: Vec<&&Vec<String>> = lines.iter().filter(|x| x.len() >= 4).collect();
        let first: Vec<&String> = long.iter().map(|x| &x[0]).collect();
        let last: Vec<&String> = long.iter().map(|x| x.last().unwrap()).collect();
        let mid: Vec<&String> = long.iter().flat_map(|x| x[1..x.len() - 1].iter()).collect();
        println!("{h:6}{l:5}{nw:7}{:7} | {:16.3}{:8.3} | {}{} | {}{}", lines.len(), excess(&ins, &mut rng), excess(&acr, &mut rng),
                 pct(share(&first, |w| w.starts_with('p')), 14), pct(share(&mid, |w| w.starts_with('p')), 7),
                 pct(share(&last, |w| w.ends_with("am")), 14), pct(share(&mid, |w| w.ends_with("am")), 8));
    }}
    println!("\n2. o- in zodiac labels: is what follows o- an ordinary paragraph word?");
    let lp = label_pages(&d);
    let zod: Vec<String> = lp.iter().filter(|x| x.1 == Some('Z')).flat_map(|x| x.2.clone()).collect();
    let other: Vec<String> = lp.iter().filter(|x| x.1 != Some('Z')).flat_map(|x| x.2.clone()).collect();
    let para: Vec<String> = pages.iter().flat_map(|p| p.lines.iter()).filter(|l| l.kind == 'P').flat_map(|l| l.words.iter().flatten().cloned()).collect();
    let vocab = counter(para.iter().map(|w| w.as_str()));
    let seen = |w: &str| *vocab.get(w).unwrap_or(&0) >= 3;
    for (nm, ws) in [("zodiac labels", &zod), ("other labels", &other), ("paragraph words", &para)] {
        let o: Vec<&String> = ws.iter().filter(|w| w.starts_with('o') && w.len() > 2).collect();
        println!("  {nm:16} o-words {:6}: remainder after o- is a paragraph word (seen 3+ times) {:.0}%; the o-word itself is {:.0}%", o.len(),
                 100.0 * share(&o, |w| seen(&w[1..])), 100.0 * share(&o, |w| seen(w)));
    }
}
