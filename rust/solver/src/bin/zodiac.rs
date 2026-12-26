//! Port of analysis/zodiac.py (counting only): do the ~30 nymph labels per zodiac page behave like day names or
//! numbers? 1. recurrence of label forms across zodiac pages vs other labels; 2. are labels at the same relative
//! ring position in two months more alike than at other positions? Null: shuffle labels within each page.
//! Usage: zodiac <data_dir>
use solver::*;
use std::collections::HashSet;

fn sim(a: &str, b: &str) -> f64 {
    let (a, b) = (a.as_bytes(), b.as_bytes()); let m = b.len();
    let mut d: Vec<usize> = (0..=m).collect();
    for i in 1..=a.len() {
        let mut prev = d[0]; d[0] = i;
        for j in 1..=m { let t = d[j]; d[j] = (d[j] + 1).min(d[j - 1] + 1).min(prev + (a[i - 1] != b[j - 1]) as usize); prev = t; }
    }
    1.0 - d[m] as f64 / a.len().max(m) as f64
}
fn alignment(p: &[Vec<String>]) -> f64 {
    let (mut s, mut ns, mut o, mut no) = (0.0, 0.0, 0.0, 0.0);
    for i in 0..p.len() { for j in i + 1..p.len() {
        let (a, b) = (&p[i], &p[j]);
        for (x, wa) in a.iter().enumerate() { for (y, wb) in b.iter().enumerate() {
            let d = (x as f64 / a.len() as f64 - y as f64 / b.len() as f64).abs(); let d = d.min(1.0 - d);
            if d < 0.5 / a.len().max(b.len()) as f64 { s += sim(wa, wb); ns += 1.0; } else { o += sim(wa, wb); no += 1.0; }
        }}
    }}
    s / ns - o / no
}

fn main() {
    let d = std::env::args().nth(1).expect("usage: zodiac <data_dir>");
    let lp = label_pages(&d);
    let zod: Vec<(&String, &Vec<String>)> = lp.iter().filter(|x| x.1 == Some('Z')).map(|x| (&x.0, &x.2)).collect();
    let other: Vec<String> = lp.iter().filter(|x| x.1 != Some('Z')).flat_map(|x| x.2.clone()).collect();
    let allz: Vec<String> = zod.iter().flat_map(|x| x.1.clone()).collect();
    println!("zodiac pages {}, labels per page: {}", zod.len(), zod.iter().map(|(p, l)| format!("{p}:{}", l.len())).collect::<Vec<_>>().join(" "));
    for (nm, ws) in [("zodiac labels", &allz), ("other labels", &other)] {
        let sh = |pre: &str| 100.0 * ws.iter().filter(|w| w.starts_with(pre)).count() as f64 / ws.len() as f64;
        println!("  {nm:14} n={:4}  start ot- {:.0}%  ok- {:.0}%  o- {:.0}%  distinct forms {:.0}%", ws.len(), sh("ot"), sh("ok"), sh("o"),
                 100.0 * ws.iter().collect::<HashSet<_>>().len() as f64 / ws.len() as f64);
    }
    let mut cnt: Vec<(String, usize)> = most_common(&zod.iter().flat_map(|x| { let mut s: Vec<String> = Vec::new(); for w in x.1 { if !s.contains(w) { s.push(w.clone()); } } s }).collect::<Vec<_>>());
    let nforms = cnt.len();
    cnt.retain(|x| x.1 >= 2);
    println!("\n1. label forms on 2+ zodiac pages: {} of {nforms} forms: {}", cnt.len(), cnt.iter().take(15).map(|(w, c)| format!("{w}({c})")).collect::<Vec<_>>().join(", "));
    let p: Vec<Vec<String>> = zod.iter().map(|x| x.1.clone()).filter(|l| l.len() >= 8).collect();
    let obs = alignment(&p);
    let mut rng = Rng(3);
    let null: Vec<f64> = (0..200).map(|_| alignment(&p.iter().map(|l| { let mut v = l.clone(); rng.shuffle(&mut v); v }).collect::<Vec<_>>())).collect();
    let m = null.iter().sum::<f64>() / null.len() as f64;
    let sd = (null.iter().map(|x| (x - m).powi(2)).sum::<f64>() / null.len() as f64).sqrt();
    println!("2. same-position minus other-position similarity: {obs:+.4}; shuffled null mean {m:+.4} sd {sd:.4}; p = {:.3}", null.iter().filter(|x| **x >= obs).count() as f64 / null.len() as f64);
}
