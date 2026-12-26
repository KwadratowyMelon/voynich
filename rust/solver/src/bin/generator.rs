//! Port of analysis/generator.py: can a tuned copy-and-mutate generator reproduce Voynich B,
//! including its word-order consistency? Usage: generator <data_dir>
use solver::{gen::*, *};

const SCALE: [(&str, f64); 9] = [("h2", 0.15), ("wlen", 0.3), ("wsd", 0.2), ("ttr", 0.03), ("zipf", 0.1), ("near", 0.03), ("rep", 0.02), ("topic", 0.05), ("gap", 0.05)];
fn fmt(s: &[(&str, f64)]) -> String { s.iter().map(|(k, v)| format!("{k}={v:.3}")).collect::<Vec<_>>().join(" ") }

fn main() {
    let d = std::env::args().nth(1).expect("usage: generator <data_dir>");
    let mut rng = Rng(11);
    let blines = b_lines(&parse_zl(&format!("{d}/ZL3b-n.txt")));
    let b: Vec<String> = blines.concat();
    let g = Gen::new(&blines);
    const N: usize = 20000;
    let target = stats(&b[..N], &mut rng);
    let dist = |s: &[(&str, f64)]| (SCALE[..8].iter().enumerate().map(|(i, (_, sc))| ((s[i].1 - target[i].1) / sc).powi(2)).sum::<f64>() / 8.0).sqrt();
    println!("target Voynich B: {}", fmt(&target));
    let seed = &blines[..40];
    let mut results = Vec::new();
    for back in [3, 8, 20, 40] { for pm in [0.5, 0.7, 0.9] { for pr in [0.0, 0.15, 0.3, 0.45] { for pf in [0.0, 0.03, 0.1] {
        let ws: Vec<String> = g.generate(N, back, pm, pr, pf, seed, &mut rng).concat().into_iter().take(N).collect();
        let s = stats(&ws, &mut rng);
        println!("back={back:2} p_mut={pm} p_run={pr} p_fresh={pf}  fit={:5.2}  {}", dist(&s), fmt(&s));
        results.push((dist(&s), (back, pm, pr, pf), s));
    }}}}
    results.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    println!("\nBEST 5 (fit on everything except word-order gap; lower = closer):");
    for (d, c, s) in &results[..5] { println!("  fit {d:.2} cfg {c:?} gap {:.3}  (Voynich B gap {:.3})", s[8].1, target[8].1); }
    let best: Vec<f64> = results.iter().filter(|r| r.0 < 2.0).map(|r| r.2[8].1).collect();
    println!("\nconfigs with fit < 2.0: {}; their gap range: {}", best.len(),
             if best.is_empty() { "none".into() } else { format!("{:.3} .. {:.3}", best.iter().cloned().fold(f64::INFINITY, f64::min), best.iter().cloned().fold(f64::NEG_INFINITY, f64::max)) });
    let full = |r: &(f64, (usize, f64, f64, f64), Vec<(&str, f64)>)| if r.2[8].1.is_nan() { 99.0 } else { ((r.0.powi(2) * 8.0 + ((r.2[8].1 - target[8].1) / 0.05).powi(2)) / 9.0).sqrt() };
    let top = results.iter().min_by(|a, b| full(a).partial_cmp(&full(b)).unwrap()).unwrap();
    println!("\nBEST when the word-order gap is also required: cfg {:?}  {}", top.1, fmt(&top.2));
}
