//! Round 45 prep: how Voynich's running text splits by section ($I illustration type), quire ($Q) and hand ($H), per
//! Currier language: pages and words in each, to see which section-wise tests have enough text.
//! Usage: sections <data_dir>
use solver::*;
use std::collections::BTreeMap;

fn main() {
    let d = std::env::args().nth(1).unwrap();
    let pages = parse_zl(&format!("{d}/ZL3b-n.txt"));
    for lang in ['B', 'A'] {
        for var in ['I', 'Q', 'H'] {
            let mut by: BTreeMap<char, (usize, usize)> = BTreeMap::new();
            for p in pages.iter().filter(|p| p.v.get(&'L') == Some(&lang)) {
                let n = page_words(p).len();
                if n == 0 { continue; }
                let e = by.entry(*p.v.get(&var).unwrap_or(&'?')).or_default();
                e.0 += 1; e.1 += n;
            }
            let s: Vec<String> = by.iter().map(|(k, (np, nw))| format!("{k}: {np} pages {nw} words")).collect();
            println!("Currier {lang}, by ${var}: {}", s.join(" | "));
        }
    }
}
