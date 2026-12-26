//! Port of analysis/decipher.py: fixed-key decipherment attempt with the four checks built in
//! (fixed key, unseen test pages, one language per run, unit rule fixed in advance).
//! Positive controls (known Latin/Italian ciphers) show the solver can break a cipher of this kind.
//! Usage: decipher <data_dir> [k/n] [lang,lang,...] [first_job] [tstart=50]   (runs jobs i with i % n == k; tstart: Round 44)
//! With a language list (Round 23) it runs the same attack against <data_dir>/<lang>_all.txt instead (see other_langs).
use solver::{dec::*, setup::*, *};

fn main() {
    let mut a: Vec<String> = std::env::args().collect();
    tstart_arg(&mut a); // Round 44
    let (part, nparts) = part_arg(a.get(2));
    let dt = Data::load(&a[1]);
    if let Some(ls) = a.get(3) { return other_langs(&a[1], &dt, ls, part, nparts, a.get(4).map_or(0, |x| x.parse().unwrap())); }
    let (vb, va, n_tok) = (&dt.vb, &dt.va, dt.n_tok);
    let mut rng = Rng(5);
    let top_b: Vec<String> = most_common(&vb.concat()).into_iter().take(60).map(|x| x.0).collect();
    let pos_lat = paginate(&verbose2(dt.lat2(), n_tok, false, &mut rng));
    let pos_ita = paginate(&verbose2(dt.ita2(), n_tok, false, &mut rng));
    let homo_ita = paginate(&verbose2(dt.ita2(), n_tok, true, &mut rng));
    let homo_lat = paginate(&verbose2(dt.lat2(), n_tok, true, &mut rng));
    let word_ita = paginate(&word_cipher(dt.ita2(), n_tok, &top_b, &mut rng));
    let word_lat = paginate(&word_cipher(dt.lat2(), n_tok, &top_b, &mut rng));
    let glyph_lat = paginate(&glyph_cipher(dt.lat2(), n_tok, &mut rng));
    // negative controls: meaningless but Voynich-like text through the identical pipeline
    let mut grng = Rng(11);
    let neg_sc = paginate(&dt.nonsense_lines(&mut grng).concat()[..n_tok]);
    let neg_gr = paginate(&grille_gen(&dt.blines.concat(), n_tok, &mut grng));
    let (iters, restarts) = (60000, 8);
    use Model::*;
    let mut jobs: Vec<(&str, &Pages, &str, Model)> = vec![
        ("CONTROL Latin 2-letter", &pos_lat, "Lat-1st", PrefixSuffix), ("CONTROL Italian 2-letter", &pos_ita, "Ita-70%", PrefixSuffix),
        ("CONTROL Latin homophonic", &homo_lat, "Lat-1st", PrefixSuffix), ("CONTROL Italian homophonic", &homo_ita, "Ita-70%", PrefixSuffix),
        ("CONTROL Latin word-homoph", &word_lat, "Lat-1st", Word), ("CONTROL Italian word-homoph", &word_ita, "Ita-70%", Word),
        ("CONTROL Latin glyph-subst", &glyph_lat, "Lat-1st", Glyph)];
    for m in [Glyph, PrefixSuffix, Word] { jobs.push(("NONSENSE self-citation", &neg_sc, "Latin", m)); }
    jobs.push(("NONSENSE grille", &neg_gr, "Latin", PrefixSuffix));
    for lm in ["Latin", "Italian", "German"] { for m in [Glyph, PrefixSuffix, Word] { jobs.push(("VOYNICH B", vb, lm, m)); } }
    for lm in ["Latin", "Italian"] { for m in [Glyph, PrefixSuffix, Word] { jobs.push(("VOYNICH A", va, lm, m)); } }
    println!("{:28}{:8}{:14}{:>6} | bits/char under the LM (lower = more language-like); gains = how much worse the SAME key scores once order is shuffled", "text", "LM", "units", "types");
    for (i, (name, pg, lm, m)) in jobs.iter().enumerate() {
        if i % nparts == part { run(name, pg, lm, &dt.lms[lm], *m, iters, restarts, &mut Rng(1000 + i as u64)); }
    }
}

/// Round 23: per language a glyph-substitution and a 2-letter homophonic control (plaintext = the second half of the
/// text, letter model = the first half), then Voynich B under three unit rules and self-citation nonsense under two,
/// both against the model of the whole text. A second pass adds a plain 2-letter and a word-homophonic control and
/// nonsense under the word unit rule. Jobs before index `from` are skipped (to add the second pass to a finished run).
fn other_langs(d: &str, dt: &Data, langs: &str, part: usize, nparts: usize, from: usize) {
    use Model::*;
    let neg_sc = paginate(&dt.nonsense_lines(&mut Rng(11)).concat()[..dt.n_tok]);
    let top_b: Vec<String> = most_common(&dt.vb.concat()).into_iter().take(60).map(|x| x.0).collect();
    let data: Vec<(&str, Vec<String>, Lm, Lm)> = langs.split(',').map(|l| {
        // latin, italian, german: the same word lists as Rounds 4-16; other languages from <lang>_all.txt
        let w = match l { "latin" => dt.lat.clone(), "italian" => dt.ita.clone(), "german" => dt.ger.clone(), _ => gutenberg_words(&format!("{d}/{l}_all.txt")) };
        let (full, first) = (lm_entry(&w), lm_entry(&w[..w.len() / 2]));
        (l, w, full, first)
    }).collect();
    let mut i = 0;
    for pass in 0..2 {
        for (l, w, full, first) in &data {
            let (plain, mut rng) = (&w[w.len() / 2..], Rng(5));
            let jobs: Vec<(&str, Pages, &Lm, Model)> = if pass == 0 {
                let glyph = paginate(&glyph_cipher(plain, dt.n_tok, &mut rng));
                let homo = paginate(&verbose2(plain, dt.n_tok, true, &mut rng));
                vec![("CONTROL glyph-subst", glyph, first, Glyph), ("CONTROL homophonic", homo, first, PrefixSuffix),
                    ("NONSENSE self-citation", neg_sc.clone(), full, Glyph), ("NONSENSE self-citation", neg_sc.clone(), full, PrefixSuffix),
                    ("VOYNICH B", dt.vb.clone(), full, Glyph), ("VOYNICH B", dt.vb.clone(), full, PrefixSuffix), ("VOYNICH B", dt.vb.clone(), full, Word)]
            } else {
                vec![("CONTROL 2-letter", paginate(&verbose2(plain, dt.n_tok, false, &mut rng)), first, PrefixSuffix),
                    ("CONTROL word-homoph", paginate(&word_cipher(plain, dt.n_tok, &top_b, &mut rng)), first, Word),
                    ("NONSENSE self-citation", neg_sc.clone(), full, Word)]
            };
            for (name, pg, lm, m) in jobs {
                if i >= from && i % nparts == part { run(name, &pg, l, lm, m, 60000, 8, &mut Rng(1000 + i as u64)); }
                i += 1;
            }
        }
    }
}
