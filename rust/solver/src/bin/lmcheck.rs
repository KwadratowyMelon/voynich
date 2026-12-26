//! prints letter-model fingerprints so they can be compared with decipher.py's (used by check_ports.py)
use solver::{dec::*, *};
fn main() {
    let d = std::env::args().nth(1).unwrap();
    for f in ["pg218", "pg1012", "pg2229"] {
        let w = gutenberg_words(&format!("{d}/{f}.txt"));
        let e = lm_entry(&w);
        println!("{f} words {} letters {} sumL {:.6} p1e {:.8} dict {}", w.len(), letters(&w).len(), e.l.iter().sum::<f64>(), e.p1[4], e.dict[..5].join(","));
    }
}
