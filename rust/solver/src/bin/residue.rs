//! Port of analysis/residue.py: does the word-junction habit explain the decipherment residue? Runs the letter
//! solver on a junction-generator text (written by rust/junction as <prefix>_junction.txt) and on Voynich B,
//! Latin LM, glyph and prefix+suffix rules, seeds 101-103. Usage: residue <data_dir> <text,...> [k/n] [lang]
//! A text is a prefix (reads <prefix>_junction.txt) or a .txt file; several may be given, comma-separated, and Voynich B
//! runs once after them. With [lang] the letter model is <data_dir>/<lang>_all.txt instead of Caesar (Round 36).
use solver::{dec::*, setup::*, *};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (part, nparts) = part_arg(a.get(3));
    let dt = Data::load(&a[1]);
    let gens: Vec<(String, Pages)> = a[2].split(',').map(|t| {
        let (name, path) = if t.ends_with(".txt") {
            (format!("GENERATOR {}", std::path::Path::new(t).file_stem().unwrap().to_string_lossy()), t.to_string())
        } else { ("GENERATOR junction".to_string(), format!("{t}_junction.txt")) };
        let words: Vec<String> = std::fs::read_to_string(&path).expect(&path).split_whitespace().map(String::from).take(dt.n_tok).collect();
        (name, paginate(&words))
    }).collect();
    let (lm_name, lm) = match a.get(4) {
        Some(l) => (l.as_str(), lm_entry(&gutenberg_words(&format!("{}/{l}_all.txt", a[1])))),
        None => ("Latin", lm_entry(&dt.lat)),
    };
    use Model::*;
    let mut jobs: Vec<(&str, &Pages, Model, u64)> = Vec::new();
    for (name, gen) in &gens { for m in [Glyph, PrefixSuffix] { for s in 101..=103 { jobs.push((name, gen, m, s)); } } }
    for m in [Glyph, PrefixSuffix] { for s in 101..=103 { jobs.push(("VOYNICH B", &dt.vb, m, s)); } }
    for (i, (name, pg, m, seed)) in jobs.iter().enumerate() {
        if i % nparts == part { run(&format!("{name} seed {seed}"), pg, lm_name, &lm, *m, 60000, 8, &mut Rng(*seed)); }
    }
}
