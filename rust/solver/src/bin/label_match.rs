//! Port of analysis/label_match.py: label test on plants drawn twice (Stolfi, note 091): does a pharma plant label
//! reappear in the text of the herbal page that shows the same plant? Usage: label_match <data_dir>
use solver::*;
use std::collections::{HashMap, HashSet};

fn main() {
    let d = std::env::args().nth(1).expect("usage: label_match <data_dir>");
    let mut rng = Rng(3);
    let pages = parse_zl(&format!("{d}/ZL3b-n.txt"));
    let by: HashMap<&str, &Page> = pages.iter().map(|p| (p.folio.as_str(), p)).collect();
    let text: HashMap<&str, Vec<String>> = by.iter().map(|(f, p)| (*f, page_words(p))).collect();
    let labels = |f: &str| -> HashSet<String> { by[f].lines.iter().filter(|l| l.kind == 'L').flat_map(|l| l.words.iter().flatten().cloned()).collect() };
    let herbal: Vec<&str> = pages.iter().filter(|p| p.v.get(&'I') == Some(&'H') && !text[p.folio.as_str()].is_empty()).map(|p| p.folio.as_str()).collect();
    let pairs: [(&str, &[&str]); 9] = [("f1v", &["f102r1"]), ("f18v", &["f102r2"]), ("f19r", &["f102v1"]), ("f23r", &["f102r2"]), ("f37v", &["f102r1"]),
        ("f32v", &["f102r2"]), ("f47v", &["f102r2"]), ("f48r", &["f89v1", "f89v2"]), ("f48v", &["f89v1", "f89v2"])];
    let whole = |p: &str| -> &[&str] { if p.starts_with("f102") { &["f102r1", "f102r2", "f102v1", "f102v2"] } else { &["f89r1", "f89r2", "f89v1", "f89v2"] } };
    let hits = |labs: &HashSet<String>, f: &str, fuzzy: bool| labs.iter().filter(|w| text[f].iter().any(|x| *w == x || (fuzzy && w.len() >= 4 && x.len() >= 4 && lev(w, x) == 1))).count();
    for scope in ["panel", "whole folio"] { for fuzzy in [false, true] {
        let mut real = 0; let mut sets = Vec::new();
        for (h, panels) in &pairs {
            let ps = if scope == "whole folio" { whole(panels[0]) } else { *panels };
            let labs: HashSet<String> = ps.iter().filter(|p| by.contains_key(*p)).flat_map(|p| labels(p)).collect();
            real += hits(&labs, h, fuzzy); sets.push(labs);
        }
        let table: Vec<HashMap<&str, usize>> = sets.iter().map(|labs| herbal.iter().map(|f| (*f, hits(labs, f, fuzzy))).collect()).collect();
        let null: Vec<usize> = (0..5000).map(|_| table.iter().map(|t| t[rng.choice(&herbal)]).sum()).collect();
        println!("{scope:12} {:16}: matched herbal pages contain {real:2} label words; random herbal pages {:.1} on average; p(random >= matched) = {:.2}  [{} labels tested]",
                 if fuzzy { "exact or 1 edit" } else { "exact" }, null.iter().sum::<usize>() as f64 / 5000.0, null.iter().filter(|&&x| x >= real).count() as f64 / 5000.0,
                 sets.iter().map(|s| s.len()).sum::<usize>());
    }}
}
