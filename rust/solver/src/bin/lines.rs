//! Port of analysis/lines.py: line-position effects on lines that do not start a paragraph, against a
//! within-page word shuffle that keeps line lengths. Usage: lines <data_dir>
use solver::*;
use std::collections::HashMap;

fn main() {
    let d = std::env::args().nth(1).expect("usage: lines <data_dir>");
    let mut rng = Rng(1);
    let pages = parse_zl(&format!("{d}/ZL3b-n.txt"));
    let body: Vec<(&String, Vec<String>)> = pages.iter().flat_map(|p| p.lines.iter().map(move |l| (p, l)))
        .filter(|(_, l)| l.kind == 'P' && l.pos != '@' && l.pos != '*')
        .map(|(p, l)| (&p.folio, l.words.iter().flatten().cloned().collect::<Vec<_>>())).filter(|x| x.1.len() >= 3).collect();
    let real = line_effect(&body.iter().map(|x| x.1.clone()).collect::<Vec<_>>());
    let mut order: Vec<&String> = Vec::new(); let mut bypage: HashMap<&String, Vec<&Vec<String>>> = HashMap::new();
    for (f, ws) in &body { if !bypage.contains_key(f) { order.push(f); } bypage.entry(f).or_default().push(ws); }
    let nulls: Vec<(f64, f64)> = (0..20).map(|_| {
        let mut out = Vec::new();
        for f in &order {
            let ls = &bypage[f];
            let mut pool: Vec<String> = ls.iter().flat_map(|l| l.iter().cloned()).collect(); rng.shuffle(&mut pool);
            let mut i = 0; for l in ls { out.push(pool[i..i + l.len()].to_vec()); i += l.len(); }
        }
        line_effect(&out)
    }).collect();
    let mean = |f: &dyn Fn(&(f64, f64)) -> f64| nulls.iter().map(f).sum::<f64>() / nulls.len() as f64;
    let max = |f: &dyn Fn(&(f64, f64)) -> f64| nulls.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
    println!("non-paragraph-initial lines: {}; Cramer V first-letter {:.3} last-letter {:.3}", body.len(), real.0, real.1);
    println!("within-page shuffle null: first {:.3} (max {:.3}), last {:.3} (max {:.3})", mean(&|x| x.0), max(&|x| x.0), mean(&|x| x.1), max(&|x| x.1));
    let fc = |w: &String| w.chars().next().unwrap(); let lc = |w: &String| w.chars().last().unwrap();
    let fst = counter(body.iter().map(|x| fc(&x.1[0])));
    let mid = counter(body.iter().flat_map(|x| x.1[1..x.1.len() - 1].iter().map(fc)));
    let lst = counter(body.iter().map(|x| lc(x.1.last().unwrap())));
    let midl = counter(body.iter().flat_map(|x| x.1[1..x.1.len() - 1].iter().map(lc)));
    let tot = |m: &HashMap<char, usize>| m.values().sum::<usize>() as f64;
    for (title, a, b) in [("line-initial over-representation (first glyph: share at line start vs mid-line):", &fst, &mid), ("line-final over-representation (last glyph):", &lst, &midl)] {
        println!("{title}");
        let r = |c: &char| (a[c] as f64 / tot(a)) / (*b.get(c).unwrap_or(&0) as f64 / tot(b)).max(1e-4);
        let mut cs: Vec<&char> = a.keys().collect(); cs.sort_by(|x, y| r(y).partial_cmp(&r(x)).unwrap().then(x.cmp(y)));
        for c in cs.into_iter().take(6) { println!("   {c}: {:.1}% vs {:.1}%", 100.0 * a[c] as f64 / tot(a), 100.0 * *b.get(c).unwrap_or(&0) as f64 / tot(b)); }
    }
    let m = |v: Vec<usize>| v.iter().sum::<usize>() as f64 / v.len() as f64;
    println!("mean word length first/mid/last in line: {:.2} / {:.2} / {:.2}", m(body.iter().map(|x| x.1[0].len()).collect()),
             m(body.iter().flat_map(|x| x.1[1..x.1.len() - 1].iter().map(|w| w.len())).collect()), m(body.iter().map(|x| x.1.last().unwrap().len()).collect()));
}
