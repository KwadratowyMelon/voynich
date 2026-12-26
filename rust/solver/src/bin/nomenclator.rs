//! Round 31: nomenclator (TODO "codebooks mixed with spelled-out words"). The commonest K plaintext words are written
//! as code words, every other word is spelled out with a glyph substitution. The code words cannot be read without the
//! book, but the spelled-out words can: drop the K commonest cipher words and fit a glyph key to the rest, scored as in
//! Round 4 on unseen pages, against a letter model of the language's words outside its own K commonest.
//! Known-answer tests: Latin and Italian nomenclators whose code words are Voynich B's K commonest words.
//! Round 37: the spelled-out words may instead be written with one glyph pair per letter ("pairs", the Round 28 pair
//! table), or with one of several glyph pairs per letter ("hompairs": 60 pair forms shared out by letter frequency, a
//! verbose homophonic alphabet; "hompairsN" for about N forms). Those are attacked with the Round 28 pair cut on the
//! words left after the drop.
//! Usage: nomenclator <data_dir> [k/n] [K=300] [glyph|pairs|hompairs[N]] [restarts=8] [seed=0]
use solver::{dec::*, edges::GLYPH26, setup::*, *};
use std::collections::{HashMap, HashSet};

fn top(words: &[String], k: usize) -> HashSet<String> { most_common(words).into_iter().take(k).map(|x| x.0).collect() }

fn pair_units(w: &str) -> Vec<String> { glyph_units(w).chunks(2).map(|c| c.concat()).collect() }

fn nomenclator(plain: &[String], book_from: &[String], codes: &[String], k: usize, n: usize, mode: &str, rng: &mut Rng) -> Vec<String> {
    let book: HashMap<String, String> = most_common(book_from).into_iter().take(k).map(|x| x.0).zip(codes.iter().cloned()).collect();
    let spelled: Vec<String> = plain.iter().filter(|w| !book.contains_key(*w)).cloned().collect();
    let order = freq_order(&letters(&spelled));
    // the forms of each letter: one glyph (Round 31), one glyph pair, or several glyph pairs
    let forms: HashMap<char, Vec<String>> = if mode == "glyph" {
        order.iter().cloned().zip(GLYPH26.iter().map(|g| vec![g.to_string()])).collect()
    } else {
        let mut combos: Vec<String> = GLYPH26.iter().flat_map(|a| GLYPH26.iter().map(move |b| format!("{a}{b}")))
            .filter(|p| glyph_units(p).len() == 2).collect();
        rng.shuffle(&mut combos);
        let counts = counter(letters(&spelled).chars());
        let total: usize = counts.values().sum();
        // "hompairsN": about N forms in all (default 60)
        let n_forms: usize = mode.strip_prefix("hompairs").map_or(0, |x| if x.is_empty() { 60 } else { x.parse().unwrap() });
        let extra = n_forms.saturating_sub(order.len());
        let mut it = combos.into_iter();
        order.iter().map(|c| (*c, (0..1 + extra * counts[c] / total).map(|_| it.next().unwrap()).collect())).collect()
    };
    let mut bad = 0;
    let out: Vec<String> = plain.iter().take(n).map(|w| book.get(w).cloned().unwrap_or_else(|| {
        let ps: Vec<String> = w.chars().map(|c| { let f = &forms[&c]; f[rng.below(f.len())].clone() }).collect();
        let s = ps.concat();
        if mode != "glyph" && pair_units(&s) != ps { bad += 1; }
        s
    })).collect();
    if mode != "glyph" {
        println!("{mode}: {} letter forms; {bad} spelled words do not split back into their letters' pairs", forms.values().map(|f| f.len()).sum::<usize>());
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (part, nparts) = part_arg(a.get(2));
    let k: usize = a.get(3).map_or(300, |x| x.parse().unwrap());
    let mode = a.get(4).map_or("glyph", |x| x.as_str());
    let restarts: usize = a.get(5).map_or(8, |x| x.parse().unwrap());
    let seed: u64 = a.get(6).map_or(0, |x| x.parse().unwrap());
    let mut rng = Rng(37);
    let dt = Data::load(&a[1]);
    let norm = |w: &[String]| -> Vec<String> { w.iter().map(|x| letters(&[x])).filter(|x| !x.is_empty()).collect() };
    let (lat, ita, ger) = (norm(&dt.lat), norm(&dt.ita), norm(&dt.ger));
    let vb_words: Vec<String> = dt.vb.iter().flatten().cloned().collect();
    let codes: Vec<String> = most_common(&vb_words).into_iter().take(k).map(|x| x.0).collect();
    // letter model of a language's words outside its own k commonest
    let rare_lm = |w: &[String]| { let t = top(w, k); lm_entry(&w.iter().filter(|x| !t.contains(*x)).cloned().collect::<Vec<_>>()) };
    let drop_top = |ws: &[String]| -> Pages { let t = top(ws, k); paginate(&ws.iter().filter(|x| !t.contains(*x)).cloned().collect::<Vec<_>>()) };
    let (hl, hi) = (lat.len() / 2, (ita.len() as f64 * 0.7) as usize);
    let c_lat = nomenclator(&lat[hl..], &lat[..hl], &codes, k, dt.n_tok, mode, &mut rng);
    let c_ita = nomenclator(&ita[hi..], &ita[..hi], &codes, k, dt.n_tok, mode, &mut rng);
    let neg: Vec<String> = dt.nonsense_lines(&mut Rng(11)).concat()[..dt.n_tok].to_vec();
    let va_words: Vec<String> = dt.va.iter().flatten().cloned().collect();
    let pages: Vec<(&str, Pages)> = vec![("CONTROL Latin nomenclator", drop_top(&c_lat)), ("CONTROL Italian nomenclator", drop_top(&c_ita)),
        ("NONSENSE self-citation", drop_top(&neg)), ("VOYNICH B", drop_top(&vb_words)), ("VOYNICH A", drop_top(&va_words))];
    if part == 0 {
        for (name, p) in &pages {
            let n: usize = p.iter().map(|x| x.len()).sum();
            println!("{name:28} spelled-out words kept: {n}, {} pages", p.len());
        }
    }
    let lms: HashMap<&str, Lm> = [("Lat-1st", rare_lm(&lat[..hl])), ("Ita-70%", rare_lm(&ita[..hi])), ("Latin", rare_lm(&lat)),
        ("Italian", rare_lm(&ita)), ("German", rare_lm(&ger))].into_iter().collect();
    let pg = |name: &str| &pages.iter().find(|x| x.0 == name).unwrap().1;
    let mut jobs: Vec<(&str, &str)> = vec![("CONTROL Latin nomenclator", "Lat-1st"), ("CONTROL Italian nomenclator", "Ita-70%"),
        ("NONSENSE self-citation", "Latin"), ("NONSENSE self-citation", "Italian")];
    for lm in ["Latin", "Italian", "German"] { jobs.push(("VOYNICH B", lm)); }
    for lm in ["Latin", "Italian"] { jobs.push(("VOYNICH A", lm)); }
    jobs.push(("NONSENSE self-citation", "German")); // added after the first run: the baseline for Voynich B's German dictionary hits
    for (i, (name, lm)) in jobs.iter().enumerate() {
        if i % nparts != part { continue; }
        let mut r = Rng(1000 + i as u64 + 7919 * seed);
        if mode == "glyph" { run(name, pg(name), lm, &lms[lm], Model::Glyph, 60000, restarts, &mut r); }
        else { run_f(name, pg(name), lm, &lms[lm], &pair_units, "glyph pairs", 60000, restarts, &mut r); }
    }
}
