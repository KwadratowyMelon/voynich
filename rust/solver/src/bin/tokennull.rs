//! Round 42: can nulls placed token by token, sharing their glyphs with real letters, bring a language down to Voynich's
//! h2? (Whole null glyph types were Rounds 10, 34 and 38.) Before each letter a null is inserted with probability p:
//! "random" = a letter drawn from the text's own letter counts, "doubled" = a copy of the letter itself, "own type" =
//! one extra symbol used for nothing else (the type-null case, for comparison). Prints h2 in bits as in the main table:
//! the next character given the current one, over the words joined by spaces.
//! Usage: tokennull <data_dir>
use solver::{dec::*, setup::*, *};
use std::collections::HashMap;

#[derive(Clone, Copy)]
enum Null { Random, Doubled, Own }
fn with_nulls(ws: &[String], p: f64, kind: Null, pool: &[char], rng: &mut Rng) -> Vec<String> {
    let mut out = Vec::with_capacity(ws.len());
    for w in ws {
        let mut s = String::new();
        for c in w.chars() {
            if rng.unit() < p { s.push(match kind { Null::Random => *rng.choice(pool), Null::Doubled => c, Null::Own => '\u{2205}' }); }
            s.push(c);
        }
        out.push(s);
    }
    out
}
fn main() {
    let d = std::env::args().nth(1).unwrap();
    let dt = Data::load(&d);
    let n = dt.n_tok;
    let mut texts: Vec<(String, Vec<String>)> = vec![("Latin".into(), dt.lat.clone()), ("Italian".into(), dt.ita.clone()), ("German".into(), dt.ger.clone())];
    for l in ["medlat", "czech", "catalan", "occitan", "greek", "hebrew", "arabic"] {
        texts.push((l.into(), gutenberg_words(&format!("{d}/{l}_all.txt"))));
    }
    for t in texts.iter_mut() { t.1.truncate(n); }
    let ps = [0.05, 0.1, 0.2, 0.3, 0.5];
    print!("{:10}{:>7} |", "text", "plain");
    for k in ["random", "doubled", "own type"] { for p in ps { print!("{:>7}", format!("{}{:.0}", &k[..1], 100.0 * p)); } print!(" |"); }
    println!("   (h2 in bits; r/d/o = random/doubled/own-type nulls at that % per letter)");
    let mut rng = Rng(42);
    for (name, ws) in &texts {
        let pool: Vec<char> = ws.iter().flat_map(|w| w.chars()).collect();
        print!("{name:10}{:7.3} |", char_entropies(ws).2);
        for kind in [Null::Random, Null::Doubled, Null::Own] {
            for p in ps { print!("{:7.3}", char_entropies(&with_nulls(ws, p, kind, &pool, &mut rng)).2); }
            print!(" |");
        }
        println!();
    }
    // Voynich B as transcribed (EVA letters) and with its multi-stroke glyphs (ch, sh, cth, iin, ee ...) as one symbol each
    let vb = dt.vb.concat();
    let mut ids: HashMap<String, char> = HashMap::new();
    let merged: Vec<String> = vb.iter().map(|w| glyph_units(w).into_iter().map(|u| {
        let k = ids.len() as u32;
        *ids.entry(u).or_insert_with(|| char::from_u32(0x100 + k).unwrap())
    }).collect()).collect();
    println!("Voynich B {:7.3}   (EVA letters)", char_entropies(&vb).2);
    println!("Voynich B {:7.3}   (multi-stroke glyphs merged, {} symbols)", char_entropies(&merged).2, ids.len());
}
