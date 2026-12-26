//! Port of analysis/spread.py: run-to-run spread of the letter solver: same text, same train/test split,
//! different search seeds. Voynich B as Latin (glyph, prefix+suffix) x 5 seeds; self-citation nonsense x 3 seeds.
//! Usage: spread <data_dir> [k/n]
use solver::{dec::*, setup::*, *};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (part, nparts) = part_arg(a.get(2));
    let dt = Data::load(&a[1]);
    let neg_sc = paginate(&dt.nonsense_lines(&mut Rng(11)).concat()[..dt.n_tok]);
    use Model::*;
    let mut jobs: Vec<(&str, &Pages, Model, u64)> = Vec::new();
    for m in [Glyph, PrefixSuffix] { for s in 101..=105 { jobs.push(("VOYNICH B", &dt.vb, m, s)); } }
    for m in [Glyph, PrefixSuffix] { for s in 101..=103 { jobs.push(("NONSENSE self-citation", &neg_sc, m, s)); } }
    for (i, (name, pg, m, seed)) in jobs.iter().enumerate() {
        if i % nparts == part { run(&format!("{name} seed {seed}"), pg, "Latin", &dt.lms["Latin"], *m, 60000, 8, &mut Rng(*seed)); }
    }
}
