//! Port of analysis/syllabic.py: syllabic test with the four checks built in. Each Voynich unit stands for one
//! spoken syllable; a table unit -> syllable is fitted on TRAIN pages with a syllable-bigram model (word boundary
//! pinned), and decoded TEST words are scored: share of real words and word-order gain under the word-bigram model.
//! Unit rules: [chunks] = the word grammar's three zones, [pre+suf] = the prefix+suffix split.
//! Usage: syllabic <data_dir> [k/n] [lang,lang,...|-] [first_job] [seed]   ("-" = the default jobs; seed > 0 reruns them
//! with other solver seeds, keys saved under a seed-tagged name) (with a language list: Round 23, see other_langs; Latin-script languages and Greek,
//! since syllables are cut at the vowels a e i o u y; Greek too, with its own vowel letters). A sixth argument "open" cuts open syllables (CV.CV: the whole
//! consonant cluster between vowels starts the next syllable) instead of VC.CV (TODO "other unit cuts").
//! An argument gen=<file> (words, one line per row) replaces the jobs with Voynich B's five jobs run on that text, to see
//! whether a meaningless generator with Voynich's spelling grammar reaches Voynich's real-word share (TODO). The text is
//! cut into 278-word pages, or with "vpages" (Round 41) into Voynich B's own page lengths.
//! An argument "breakdown" reloads each job's saved key (no solving) and splits the real-word share: words with a unit
//! outside the key's commonest 299 (they decode to '*', never real), and the real share of the rest by units per word.
use solver::{cb::*, dec::*, setup::*, *};
use std::collections::{HashMap, HashSet};

const M: usize = 300;
const KC: usize = 300;
/// Greek is transliterated one letter to one (prep_langs): its vowels α ε η ι ο υ ω are a e h i o u w, and y is ψ
static GREEK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn vowel(c: char) -> bool { if GREEK.load(std::sync::atomic::Ordering::Relaxed) { "aehiouw".contains(c) } else { "aeiouy".contains(c) } }
static OPEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// "breakdown": reload each job's saved key instead of solving, and split the real-word share by what limits it
static BREAK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// onset consonants + vowel group; a consonant cluster between vowels gives its last consonant to the next syllable
/// (ch gh ph th stay together); word-final consonants close the last syllable
fn syllables(w: &str) -> Vec<String> {
    let c: Vec<char> = w.chars().collect();
    let (mut parts, mut i) = (Vec::new(), 0);
    while i < c.len() {
        let mut j = i; while j < c.len() && !vowel(c[j]) { j += 1; }
        if j == c.len() { parts.push(c[i..].iter().collect::<String>()); break; }
        while j < c.len() && vowel(c[j]) { j += 1; }
        parts.push(c[i..j].iter().collect::<String>()); i = j;
    }
    if parts.len() > 1 && !parts.last().unwrap().chars().any(vowel) { let t = parts.pop().unwrap(); parts.last_mut().unwrap().push_str(&t); }
    if OPEN.load(std::sync::atomic::Ordering::Relaxed) { return parts; }
    for i in 1..parts.len() {
        let on = parts[i].chars().take_while(|&x| !vowel(x)).count();
        let keep = if on >= 2 && ["ch", "gh", "ph", "th"].contains(&&parts[i][on - 2..on]) { 2 } else { 1 };
        if on > keep { let mv = parts[i][..on - keep].to_string(); parts[i - 1].push_str(&mv); parts[i] = parts[i][on - keep..].to_string(); }
    }
    parts
}
fn syl_stream(words: &[String]) -> Vec<String> { words.iter().flat_map(|w| { let mut s = syllables(w); s.push("#".into()); s }).collect() }
fn syl_lm(words: &[String]) -> WordLm {
    let st = syl_stream(words);
    let mut vocab = vec!["#".to_string()];
    vocab.extend(most_common(&st).into_iter().take(M).map(|x| x.0).filter(|s| s != "#").take(M - 1));
    let ix: HashMap<&String, usize> = vocab.iter().enumerate().map(|(i, s)| (s, i)).collect();
    let ids: Vec<usize> = st.iter().map(|s| *ix.get(s).unwrap_or(&M)).collect();
    bigram_lm(&ids, M, vocab)
}
const ZONES: [&[usize]; 3] = [&[0, 1, 2], &[3, 4, 5, 6], &[7, 8, 9]];
fn chunk_units(w: &str) -> Vec<String> {
    match slot_match(w) {
        None => vec![w.to_string()],
        Some(g) => { let u: Vec<String> = ZONES.iter().map(|z| z.iter().map(|&i| g[i]).collect::<String>()).filter(|s| !s.is_empty()).collect(); if u.is_empty() { vec![w.to_string()] } else { u } }
    }
}
fn cipher_stream(pages: &Pages, unit: UnitFn) -> Vec<String> { pages.iter().flatten().flat_map(|w| { let mut u = unit(w); u.push("#".into()); u }).collect() }
fn syllabary_cipher(plain: &[String], hom: bool, rng: &mut Rng) -> Vec<String> {
    let all: Vec<String> = plain.iter().flat_map(|w| syllables(w)).collect();
    let (mut book, mut n): (HashMap<String, Vec<String>>, usize) = (HashMap::new(), 0);
    for (r, (s, _)) in most_common(&all).into_iter().enumerate() {
        let k = if hom && r < 20 { 3 } else if hom && r < 60 { 2 } else { 1 };
        book.insert(s, (0..k).map(|j| format!("u{}", n + j)).collect()); n += k;
    }
    plain.iter().map(|w| syllables(w).iter().map(|s| { let v = &book[s]; v[rng.below(v.len())].clone() }).collect::<Vec<_>>().join(".")).collect()
}

struct Lang { syl: WordLm, word: WordLm, dict: HashSet<String> }

fn run_syl(name: &str, pages: &Pages, unit: UnitFn, lm_name: &str, lg: &Lang, plain: Option<&Pages>, rng: &mut Rng) {
    let (train, test) = train_test(pages);
    let tr = cipher_stream(&train, unit);
    let mut cv = vec!["#".to_string()]; cv.extend(most_common(&tr).into_iter().take(KC).map(|x| x.0).filter(|u| u != "#").take(KC - 1));
    let ci: HashMap<&String, usize> = cv.iter().enumerate().map(|(i, u)| (u, i)).collect();
    let enc = |p: &Pages| cipher_stream(p, unit).iter().map(|u| *ci.get(u).unwrap_or(&KC)).collect::<Vec<usize>>();
    let tag: String = format!("{name}_{lm_name}").chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
    let kpath = format!("results/keys/syl_{tag}.txt");
    let brk = BREAK.load(std::sync::atomic::Ordering::Relaxed);
    let key = if brk { load_key(&kpath) } else {
        let (key, _) = solve(&enc(&train), &lg.syl.lm, &lg.syl.p, KC, M, 150, 6, 1.0, Some((0, 0)), rng);
        std::fs::create_dir_all("results/keys").unwrap();
        save_key(&kpath, &key); key
    };
    let words_of = |q: &[usize]| { let (mut out, mut cur) = (Vec::new(), String::new()); for &i in q { if i == 0 { out.push(std::mem::take(&mut cur)); } else { cur += if i < M { &lg.syl.vocab[i] } else { "*" }; } } out };
    let score = |words: &[String], shuffled: &[String]| {
        let ids = |ws: &[String]| ws.iter().map(|w| *lg.word.ix.get(w).unwrap_or(&M)).collect::<Vec<usize>>();
        let h = h_bigram(&ids(words), &lg.word);
        (h, h_bigram(&ids(shuffled), &lg.word) - h, words.iter().filter(|w| lg.dict.contains(*w)).count() as f64 / words.len() as f64)
    };
    let p: Vec<usize> = enc(&test).into_iter().map(|c| key[c]).collect();
    let shuf: Pages = test.iter().map(|pg| { let mut s = pg.clone(); rng.shuffle(&mut s); s }).collect();
    let ps: Vec<usize> = enc(&shuf).into_iter().map(|c| key[c]).collect();
    let dec = words_of(&p);
    let (_, gain, hit) = score(&dec, &words_of(&ps));
    let nw: usize = train.iter().map(|p| p.len()).sum();
    let mut line = format!("{name:36}{lm_name:9}units/word {:.2} types {:5} | TEST decoded words: real words {:.0}%  word-order gain {gain:+.3} bits/word",
                           tr.len() as f64 / nw as f64 - 1.0, tr.iter().collect::<HashSet<_>>().len() - 1, 100.0 * hit);
    if let Some(pl) = plain {
        let (_, tp) = train_test(pl);
        let tw: Vec<String> = tp.concat();
        let truth: Vec<usize> = syl_stream(&tw).iter().map(|s| *lg.syl.ix.get(s).unwrap_or(&M)).collect();
        let ts: Vec<String> = tp.iter().flat_map(|pg| { let mut s = pg.clone(); rng.shuffle(&mut s); s }).collect();
        let (_, tgain, thit) = score(&tw, &ts);
        let known: Vec<usize> = (0..truth.len()).filter(|&i| truth[i] < M && truth[i] != 0).collect();
        let sr = known.iter().filter(|&&i| p[i] == truth[i]).count() as f64 / known.len() as f64;
        let wr = dec.iter().zip(&tw).filter(|(a, b)| a == b).count() as f64 / dec.len().min(tw.len()) as f64;
        line += &format!(" | true text: real {:.0}%, gain {tgain:+.3} | syllables right {:.0}%, words right {:.0}%", 100.0 * thit, 100.0 * sr, 100.0 * wr);
    }
    println!("{line}");
    if brk {
        // per test word: units, whether a unit fell outside the key's 299 commonest (decodes to '*'), real word or not
        let tw: Vec<&String> = test.iter().flatten().collect();
        assert_eq!(tw.len(), dec.len());
        let rows: Vec<(usize, bool, bool)> = tw.iter().zip(&dec).map(|(w, d)| (unit(w).len(), d.contains('*'), lg.dict.contains(d))).collect();
        let pct = |a: usize, b: usize| if b == 0 { f64::NAN } else { 100.0 * a as f64 / b as f64 };
        let n = rows.len();
        let star = rows.iter().filter(|r| r.1).count();
        let clean: Vec<&(usize, bool, bool)> = rows.iter().filter(|r| !r.1).collect();
        let mut s = format!("{:36}BREAKDOWN words {n}: unmapped unit {:.0}% | real among the rest {:.0}%", "", pct(star, n), pct(clean.iter().filter(|r| r.2).count(), clean.len()));
        for (lo, hi) in [(1, 1), (2, 2), (3, 99)] {
            let b: Vec<_> = clean.iter().filter(|r| r.0 >= lo && r.0 <= hi).collect();
            s += &format!(" | {}{} units: {:.0}% of words, {:.0}% real", lo, if hi > lo { "+" } else { "" }, pct(b.len(), n), pct(b.iter().filter(|r| r.2).count(), b.len()));
        }
        println!("{s}");
        return;
    }
    println!("{:36}test sample: {}", "", dec.iter().take(30).cloned().collect::<Vec<_>>().join(" "));
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (part, nparts) = part_arg(a.get(2));
    assert_eq!(syllables("perche"), ["per", "che"]); assert_eq!(syllables("questo"), ["ques", "to"]); assert_eq!(syllables("quod"), ["quod"]);
    if a.iter().any(|x| x == "breakdown") { BREAK.store(true, std::sync::atomic::Ordering::Relaxed); }
    if a.get(6).is_some_and(|x| x == "open") {
        OPEN.store(true, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(syllables("perche"), ["pe", "rche"]); assert_eq!(syllables("questo"), ["que", "sto"]); assert_eq!(syllables("quod"), ["quod"]);
    }
    let dt = Data::load(&a[1]);
    if let Some(ls) = a.get(3).filter(|s| *s != "-") { return other_langs(&a[1], &dt, ls, part, nparts, a.get(4).map_or(0, |x| x.parse().unwrap())); }
    let seed: u64 = a.get(5).map_or(0, |x| x.parse().unwrap());
    let (lat_n, ita_n, ger_n) = (norm(&dt.lat), norm(&dt.ita), norm(&dt.ger));
    let (hl, ci_) = (lat_n.len() / 2, (ita_n.len() as f64 * 0.7) as usize);
    let lang = |w: &[String]| Lang { syl: syl_lm(w), word: word_lm(w, M), dict: w.iter().cloned().collect() };
    let lms: HashMap<&str, Lang> = [("Latin", lang(&lat_n)), ("Italian", lang(&ita_n)), ("German", lang(&ger_n)),
        ("Lat-1st", lang(&lat_n[..hl])), ("Ita-70%", lang(&ita_n[..ci_]))].into_iter().collect();
    let ita_plain: Vec<String> = ita_n[ci_..].iter().take(dt.n_tok).cloned().collect();
    let lat_plain: Vec<String> = lat_n[hl..].iter().take(dt.n_tok).cloned().collect();
    if part == 0 {
        for (l, ws) in [("Latin", &lat_n), ("Italian", &ita_n), ("German", &ger_n)] {
            let st = syl_stream(ws);
            println!("{l:8} syllables/word {:.2}, syllable types {}", st.len() as f64 / ws.len() as f64 - 1.0, st.iter().collect::<HashSet<_>>().len() - 1);
        }
    }
    let mut grng = Rng(11);
    let neg_sc = paginate(&dt.nonsense_lines(&mut grng).concat()[..dt.n_tok]);
    let neg_gr = paginate(&grille_gen(&dt.blines.concat(), dt.n_tok, &mut grng));
    let suf = suffixes();
    let chk = |w: &str| chunk_units(w); let ps = |w: &str| ps_units(w, &suf); let lab = |w: &str| w.split('.').map(String::from).collect::<Vec<_>>();
    let mut rng = Rng(5);
    let syl_ita = paginate(&syllabary_cipher(&ita_plain, false, &mut rng));
    let syl_ita_h = paginate(&syllabary_cipher(&ita_plain, true, &mut rng));
    let syl_lat = paginate(&syllabary_cipher(&lat_plain, false, &mut rng));
    let (pi, pl) = (paginate(&ita_plain), paginate(&lat_plain));
    let mut jobs: Vec<(&str, &Pages, UnitFn, &str, Option<&Pages>)> = vec![
        ("KNOWN Italian syllabary", &syl_ita, &lab, "Ita-70%", Some(&pi)), ("KNOWN Italian homophonic syllabary", &syl_ita_h, &lab, "Ita-70%", Some(&pi)),
        ("KNOWN Latin syllabary", &syl_lat, &lab, "Lat-1st", Some(&pl)),
        ("NONSENSE self-citation [chunks]", &neg_sc, &chk, "Italian", None), ("NONSENSE grille [chunks]", &neg_gr, &chk, "Italian", None),
        ("NONSENSE self-citation [pre+suf]", &neg_sc, &ps, "Italian", None)];
    for lm in ["Latin", "German"] { jobs.push(("NONSENSE self-citation [chunks]", &neg_sc, &chk, lm, None)); }
    jobs.push(("NONSENSE grille [chunks]", &neg_gr, &chk, "Latin", None)); jobs.push(("NONSENSE self-citation [pre+suf]", &neg_sc, &ps, "Latin", None));
    for lm in ["Latin", "Italian", "German"] { jobs.push(("VOYNICH B [chunks]", &dt.vb, &chk, lm, None)); }
    for lm in ["Latin", "Italian"] { jobs.push(("VOYNICH A [chunks]", &dt.va, &chk, lm, None)); }
    for lm in ["Latin", "Italian"] { jobs.push(("VOYNICH B [pre+suf]", &dt.vb, &ps, lm, None)); }
    let gen_pages;
    if let Some(g) = a.iter().find_map(|x| x.strip_prefix("gen=")) {
        let ws: Vec<String> = std::fs::read_to_string(g).unwrap().split_whitespace().map(String::from).collect();
        // Round 41: "vpages" cuts the text into Voynich B's own page lengths instead of 278-word pages
        gen_pages = if a.iter().any(|x| x == "vpages") {
            let mut it = ws.iter().take(dt.n_tok).cloned();
            dt.vb.iter().map(|p| it.by_ref().take(p.len()).collect::<Vec<_>>()).filter(|p| !p.is_empty()).collect()
        } else { paginate(&ws[..ws.len().min(dt.n_tok)]) };
        let stem = std::path::Path::new(g).file_stem().unwrap().to_str().unwrap();
        let stem = if a.iter().any(|x| x == "vpages") { format!("{stem}@vpages") } else { stem.to_string() };
        let (n1, n2): (&'static str, &'static str) = (format!("GEN {stem} [chunks]").leak(), format!("GEN {stem} [pre+suf]").leak());
        jobs = ["Latin", "Italian", "German"].map(|lm| (n1, &gen_pages, &chk as UnitFn, lm, None)).to_vec();
        for lm in ["Latin", "Italian"] { jobs.push((n2, &gen_pages, &ps, lm, None)); }
    }
    for (i, (name, pg, unit, lm, plain)) in jobs.iter().enumerate() {
        let name = if seed > 0 { format!("{name} s{seed}") } else { name.to_string() };
        let name = if OPEN.load(std::sync::atomic::Ordering::Relaxed) { format!("{name} open") } else { name };
        if i % nparts == part { run_syl(&name, pg, *unit, lm, &lms[lm], *plain, &mut Rng(1000 + i as u64 + 7919 * seed)); }
    }
}

/// Round 23: per language a known syllabary (plaintext = second half, models = first half), then self-citation
/// nonsense and Voynich B ([chunks] and [pre+suf]) against the models of the whole text; a second pass adds nonsense
/// under [pre+suf]. Jobs before index `from` are skipped.
fn other_langs(d: &str, dt: &Data, langs: &str, part: usize, nparts: usize, from: usize) {
    let neg_sc = paginate(&dt.nonsense_lines(&mut Rng(11)).concat()[..dt.n_tok]);
    let suf = suffixes();
    let chk = |w: &str| chunk_units(w); let ps = |w: &str| ps_units(w, &suf); let lab = |w: &str| w.split('.').map(String::from).collect::<Vec<_>>();
    let lang = |w: &[String]| Lang { syl: syl_lm(w), word: word_lm(w, M), dict: w.iter().cloned().collect() };
    let mut i = 0;
    let greek = |l: &str| GREEK.store(l == "greek", std::sync::atomic::Ordering::Relaxed);
    for l in langs.split(',') {
        greek(l);
        let w = norm(&gutenberg_words(&format!("{d}/{l}_all.txt")));
        let h = w.len() / 2;
        let (full, first) = (lang(&w), lang(&w[..h]));
        let plain: Vec<String> = w[h..].iter().take(dt.n_tok).cloned().collect();
        let st = syl_stream(&w);
        if part == 0 { println!("{l:8} syllables/word {:.2}, syllable types {}", st.len() as f64 / w.len() as f64 - 1.0, st.iter().collect::<HashSet<_>>().len() - 1); }
        let (known, pp) = (paginate(&syllabary_cipher(&plain, false, &mut Rng(5))), paginate(&plain));
        let jobs: [(&str, &Pages, UnitFn, &Lang, Option<&Pages>); 4] = [("KNOWN syllabary", &known, &lab, &first, Some(&pp)),
            ("NONSENSE self-citation [chunks]", &neg_sc, &chk, &full, None), ("VOYNICH B [chunks]", &dt.vb, &chk, &full, None),
            ("VOYNICH B [pre+suf]", &dt.vb, &ps, &full, None)];
        for (name, pg, unit, lg, plain) in jobs {
            if i >= from && i % nparts == part { run_syl(name, pg, unit, l, lg, plain, &mut Rng(1000 + i as u64)); }
            i += 1;
        }
    }
    for l in langs.split(',') {
        if i >= from && i % nparts == part {
            greek(l);
            let full = lang(&norm(&gutenberg_words(&format!("{d}/{l}_all.txt"))));
            run_syl("NONSENSE self-citation [pre+suf]", &neg_sc, &ps, l, &full, None, &mut Rng(1000 + i as u64));
        }
        i += 1;
    }
}
