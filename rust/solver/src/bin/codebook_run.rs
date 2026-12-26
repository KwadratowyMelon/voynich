//! Port of analysis/codebook.py (driver): word-level codebook (nomenclator) test with the four checks built in.
//! Every Voynich word stands for one plaintext WORD; a table Voynich word -> plaintext word is fitted on TRAIN
//! pages with a word-bigram model and scored on TEST pages. Known codebooks built from real text come first.
//! Usage: codebook_run <data_dir> [k/n] [lang,lang,...|-] [seed] [table size=300]   (with a language list: Round 23, see other_langs;
//! "-" = the default jobs; seed > 0 reruns them with other solver seeds, for the run-to-run spread)
use solver::{cb::*, dec::*, setup::*, *};
use std::collections::{HashMap, HashSet};

const M: usize = 300;

fn codebook_cipher(plain: &[String], hom: bool, vb: &Pages, gr: &[String], rng: &mut Rng) -> Vec<String> {
    let mut forms: Vec<String> = vb.iter().flatten().cloned().collect::<HashSet<_>>().into_iter().collect(); forms.sort(); rng.shuffle(&mut forms);
    let mut seen = HashSet::new();
    let mut pool = forms.into_iter().chain(gr.iter().cloned()).filter(|w| seen.insert(w.clone()));
    let mut book: HashMap<String, Vec<String>> = HashMap::new();
    for (r, (w, _)) in most_common(plain).into_iter().enumerate() {
        let k = if hom && r < 30 { 3 } else if hom && r < 100 { 2 } else { 1 };
        book.insert(w, (0..k).map(|_| pool.next().unwrap()).collect());
    }
    plain.iter().map(|w| { let v = &book[w]; v[rng.below(v.len())].clone() }).collect()
}

fn run(name: &str, pages: &Pages, lm_name: &str, wl: &WordLm, plain: Option<&Pages>, rng: &mut Rng) {
    let (train, test) = train_test(pages);
    let m = wl.p.len() - 1; let kc = m; // table size: as many cipher words as plaintext words
    let cv: Vec<String> = most_common(&train.concat()).into_iter().take(kc).map(|x| x.0).collect();
    let ci: HashMap<&String, usize> = cv.iter().enumerate().map(|(i, w)| (w, i)).collect();
    let enc = |p: &Pages| p.iter().flatten().map(|w| *ci.get(w).unwrap_or(&kc)).collect::<Vec<usize>>();
    let (key, _) = solve(&enc(&train), &wl.lm, &wl.p, kc, m, 150, 6, 1.0, None, rng);
    let p: Vec<usize> = enc(&test).into_iter().map(|c| key[c]).collect();
    let shuf: Pages = test.iter().map(|pg| { let mut s = pg.clone(); rng.shuffle(&mut s); s }).collect();
    let ps: Vec<usize> = enc(&shuf).into_iter().map(|c| key[c]).collect();
    let h = h_bigram(&p, wl);
    let mut line = format!("{name:30}{lm_name:9}| TEST bits/word {h:.2}  word-order gain {:+.3}", h_bigram(&ps, wl) - h);
    if let Some(pl) = plain {
        let (_, pt) = train_test(pl);
        let truth: Vec<usize> = pt.iter().flatten().map(|w| *wl.ix.get(w).unwrap_or(&m)).collect();
        let ts: Vec<usize> = pt.iter().flat_map(|pg| { let mut s = pg.clone(); rng.shuffle(&mut s); s }).map(|w| *wl.ix.get(&w).unwrap_or(&m)).collect();
        let known: Vec<usize> = (0..truth.len()).filter(|&i| truth[i] < m).collect();
        let acc = known.iter().filter(|&&i| p[i] == truth[i]).count() as f64 / known.len() as f64;
        line += &format!("  | true text: {:.2}, gain {:+.3} | words decoded right: {:.0}%", h_bigram(&truth, wl), h_bigram(&ts, wl) - h_bigram(&truth, wl), 100.0 * acc);
    }
    println!("{line}");
    println!("{:30}test sample: {}", "", p.iter().take(28).map(|&i| if i < m { wl.vocab[i].as_str() } else { "·" }).collect::<Vec<_>>().join(" "));
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (part, nparts) = part_arg(a.get(2));
    let dt = Data::load(&a[1]);
    if let Some(ls) = a.get(3).filter(|s| *s != "-") { return other_langs(&a[1], &dt, ls, part, nparts); }
    let seed: u64 = a.get(4).map_or(0, |x| x.parse().unwrap());
    let (lat_n, ita_n, ger_n) = (norm(&dt.lat), norm(&dt.ita), norm(&dt.ger));
    let (hl, ci_) = (lat_n.len() / 2, (ita_n.len() as f64 * 0.7) as usize);
    let m: usize = a.get(5).map_or(M, |x| x.parse().unwrap()); // table size (TODO "larger codebooks")
    let lms: HashMap<&str, WordLm> = [("Latin", word_lm(&lat_n, m)), ("Italian", word_lm(&ita_n, m)), ("German", word_lm(&ger_n, m)),
        ("Lat-1st", word_lm(&lat_n[..hl], m)), ("Ita-70%", word_lm(&ita_n[..ci_], m))].into_iter().collect();
    let ita_plain: Vec<String> = ita_n[ci_..].iter().take(dt.n_tok).cloned().collect();
    let lat_plain: Vec<String> = lat_n[hl..].to_vec();
    let mut grng = Rng(11);
    let neg_sc = paginate(&dt.nonsense_lines(&mut grng).concat()[..dt.n_tok]);
    let neg_gr = paginate(&grille_gen(&dt.blines.concat(), dt.n_tok, &mut grng));
    let b_words = dt.blines.concat();
    let (vb, va) = (&dt.vb, &dt.va);
    let mut jobs: Vec<(&str, Box<dyn Fn(&mut Rng) -> (Pages, &'static str, Option<Pages>) + '_>)> = vec![
        ("KNOWN Italian codebook", Box::new(|r: &mut Rng| { let g = grille_gen(&b_words, 40000, r); (paginate(&codebook_cipher(&ita_plain, false, &dt.vb, &g, r)), "Ita-70%", Some(paginate(&ita_plain))) })),
        ("KNOWN Italian homophonic book", Box::new(|r: &mut Rng| { let g = grille_gen(&b_words, 40000, r); (paginate(&codebook_cipher(&ita_plain, true, &dt.vb, &g, r)), "Ita-70%", Some(paginate(&ita_plain))) })),
        ("KNOWN Latin codebook", Box::new(|r: &mut Rng| { let g = grille_gen(&b_words, 40000, r); (paginate(&codebook_cipher(&lat_plain, false, &dt.vb, &g, r)), "Lat-1st", Some(paginate(&lat_plain))) })),
        ("NONSENSE self-citation", Box::new(|_: &mut Rng| (neg_sc.clone(), "Italian", None))),
        ("NONSENSE grille", Box::new(|_: &mut Rng| (neg_gr.clone(), "Italian", None)))];
    for lm in ["Latin", "Italian", "German"] { jobs.push(("VOYNICH B", Box::new(move |_: &mut Rng| (vb.clone(), lm, None)))); }
    for lm in ["Latin", "Italian"] { jobs.push(("VOYNICH A", Box::new(move |_: &mut Rng| (va.clone(), lm, None)))); }
    for (i, (name, make)) in jobs.iter().enumerate() {
        if i % nparts != part { continue; }
        let mut r = Rng(1000 + i as u64 + 7919 * seed);
        let (pg, lm, plain) = make(&mut r);
        run(name, &pg, lm, &lms[lm], plain.as_ref(), &mut r);
    }
}

/// Round 23: per language a known codebook (plaintext = second half, word model = first half), then
/// self-citation nonsense and Voynich B against the word model of the whole text.
fn other_langs(d: &str, dt: &Data, langs: &str, part: usize, nparts: usize) {
    let b_words = dt.blines.concat();
    let neg_sc = paginate(&dt.nonsense_lines(&mut Rng(11)).concat()[..dt.n_tok]);
    let mut i = 0;
    for l in langs.split(',') {
        let w = norm(&gutenberg_words(&format!("{d}/{l}_all.txt")));
        let h = w.len() / 2;
        let (full, first) = (word_lm(&w, M), word_lm(&w[..h], M));
        let plain: Vec<String> = w[h..].iter().take(dt.n_tok).cloned().collect();
        for job in 0..3 {
            if i % nparts == part {
                let mut r = Rng(1000 + i as u64);
                match job {
                    0 => { let g = grille_gen(&b_words, 40000, &mut r); let c = paginate(&codebook_cipher(&plain, false, &dt.vb, &g, &mut r));
                           run("KNOWN codebook", &c, l, &first, Some(&paginate(&plain)), &mut r) }
                    1 => run("NONSENSE self-citation", &neg_sc, l, &full, None, &mut r),
                    _ => run("VOYNICH B", &dt.vb, l, &full, None, &mut r),
                }
            }
            i += 1;
        }
    }
}
