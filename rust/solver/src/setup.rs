//! Shared setup of the decipherment tests (port of decipher.py's data section): texts, letter models,
//! Voynich pages, test ciphers.
use crate::{dec::*, gen::*, *};
use std::collections::HashMap;

pub const PRE: [&str; 42] = ["qo", "o", "ch", "sh", "qok", "ok", "ot", "d", "s", "y", "cth", "ckh", "qot", "l", "r", "k", "t", "p", "chk", "f", "cph", "yk", "yt", "sch", "lch", "dch",
    "qokch", "okch", "otch", "qotch", "ych", "tch", "qoch", "olk", "olch", "sk", "st", "sp", "dk", "yp", "op", "of"];
pub const SUFS: [&str; 40] = ["edy", "dy", "aiin", "ar", "ol", "y", "eey", "al", "or", "ain", "eedy", "ey", "iin", "am", "eody", "ody", "chy", "air", "es", "om", "an", "eo", "ir", "eol", "aiiin", "d",
    "in", "s", "l", "r", "m", "o", "eeedy", "oly", "aly", "ary", "ory", "oiin", "eeey", "eeol"];

/// letter -> units; with hom the 4 commonest letters get 3 units, the next 6 get 2 (Naibbe-like dice choice)
pub fn homophone_table(freq: &[char], pool: &[String], hom: bool) -> HashMap<char, Vec<String>> {
    let mut extra = pool[26..].iter();
    freq.iter().enumerate().map(|(k, &c)| {
        let n = if hom && k < 4 { 3 } else if hom && k < 10 { 2 } else { 1 };
        let mut v = vec![pool[k].clone()];
        for _ in 1..n { v.push(extra.next().unwrap().clone()); }
        (c, v)
    }).collect()
}
pub fn freq_order(lt: &str) -> Vec<char> { most_common(&lt.chars().collect::<Vec<_>>()).into_iter().map(|x| x.0).collect() }
pub fn owned(v: &[&str]) -> Vec<String> { v.iter().map(|s| s.to_string()).collect() }

/// every cipher word = 2 plaintext letters (prefix unit + suffix unit), kept only in forms the unit rule splits back
pub fn verbose2(plain: &[String], n: usize, hom: bool, rng: &mut Rng) -> Vec<String> {
    let lt: Vec<char> = letters(plain).chars().collect();
    let freq = freq_order(&letters(plain));
    let (p, s) = (homophone_table(&freq, &owned(&PRE), hom), homophone_table(&freq, &owned(&SUFS), hom));
    let suf = suffixes();
    (0..(lt.len() - 1).min(2 * n)).step_by(2).map(|i| {
        let combos: Vec<(&String, &String)> = p[&lt[i]].iter().flat_map(|a| s[&lt[i + 1]].iter().map(move |b| (a, b)))
            .filter(|(a, b)| ps_units(&format!("{a}{b}"), &suf) == vec![format!("{a}-"), format!("-{b}")]).collect();
        let (a, b) = if combos.is_empty() { (&p[&lt[i]][0], &s[&lt[i + 1]][0]) } else { combos[rng.below(combos.len())] };
        format!("{a}{b}")
    }).collect()
}
/// `words` with null words dropped in: before each word, copies of random other words for as long as a coin with
/// probability `share` says so. That makes `share` of all n words nulls. (Rounds 48 and 51 passed p / (1 - p) here and
/// called the result p, so their "10, 20, 30, 40%" are 11, 25, 43 and 67%.)
pub fn with_nulls(words: &[String], share: f64, n: usize, rng: &mut Rng) -> Vec<String> {
    let (mut out, mut nulls) = (Vec::with_capacity(n), 0);
    for w in words {
        while out.len() < n && rng.unit() < share { out.push(words[rng.below(words.len())].clone()); nulls += 1; }
        if out.len() >= n { break; }
        out.push(w.clone());
    }
    assert!((nulls as f64 / out.len() as f64 - share).abs() < 0.02, "{nulls} nulls in {} words, wanted {share}", out.len());
    out
}
/// Naibbe-style cipher (Rounds 6, 35, 43, 45, 58): the plaintext cut at random into 1- and 2-letter pieces, the share
/// `one` of them one letter (0.4 in every round but Round 58's check of other shares); a 1-letter piece is a whole word (homophones), a 2-letter piece a start (letter 1) + ending (letter 2).
/// the cipher of the letters from `start` on, until n words. With `shuffled` (Round 45) the start, ending and whole-word
/// lists are shuffled first, so that each call makes a new table set. With `ambiguous` (Round 58) the whole-word letters
/// may also be a start + ending of the tables, so that their form doesn't tell them apart. Also returns the index of
/// the next unused letter. Moved here from naibbe.rs in Round 58.
pub fn naibbe_from(lt: &[char], start: usize, n: usize, vb: &Pages, shuffled: bool, ambiguous: bool, one: f64, rng: &mut Rng) -> (Vec<String>, HashMap<String, usize>, usize) {
    let freq = freq_order(&lt.iter().collect::<String>());
    let (mut pre, mut sufs) = (owned(&PRE), owned(&SUFS));
    if shuffled { rng.shuffle(&mut pre); rng.shuffle(&mut sufs); }
    let (p, s) = (homophone_table(&freq, &pre, true), homophone_table(&freq, &sufs, true));
    let combos: std::collections::HashSet<String> = p.values().flatten().flat_map(|a| s.values().flatten().map(move |b| format!("{a}{b}"))).collect();
    let mut pool: Vec<String> = most_common(&vb.concat()).into_iter().map(|x| x.0).filter(|w| ambiguous || !combos.contains(w)).take(60).collect();
    if shuffled { rng.shuffle(&mut pool); }
    let u = homophone_table(&freq, &pool, true);
    let li = |c: &char| (*c as u8 - b'a') as usize;
    let mut truth: HashMap<String, usize> = HashMap::new();
    for (c, v) in &u { for w in v { truth.insert(format!("={w}"), li(c)); } }
    for (c, v) in &p { for w in v { truth.insert(format!("{w}-"), li(c)); } }
    for (c, v) in &s { for w in v { truth.insert(format!("-{w}"), li(c)); } }
    let suf = suffixes();
    let (mut out, mut i) = (Vec::new(), start);
    while out.len() < n && i + 1 < lt.len() {
        if rng.unit() < one { let v = &u[&lt[i]]; out.push(v[rng.below(v.len())].clone()); i += 1; }
        else {
            let (a, b) = (lt[i], lt[i + 1]);
            let ok: Vec<(&String, &String)> = p[&a].iter().flat_map(|x| s[&b].iter().map(move |y| (x, y)))
                .filter(|(x, y)| ps_units(&format!("{x}{y}"), &suf) == vec![format!("{x}-"), format!("-{y}")]).collect();
            let (x, y) = if ok.is_empty() { (&p[&a][0], &s[&b][0]) } else { ok[rng.below(ok.len())] };
            out.push(format!("{x}{y}")); i += 2;
        }
    }
    (out, truth, i)
}

/// every cipher word = 1 plaintext letter, homophonic (3/2/1 Voynich words per letter)
pub fn word_cipher(plain: &[String], n: usize, voy: &[String], rng: &mut Rng) -> Vec<String> {
    let lt: String = letters(plain).chars().take(n).collect();
    let t = homophone_table(&freq_order(&lt), voy, true);
    lt.chars().map(|c| { let v = &t[&c]; v[rng.below(v.len())].clone() }).collect()
}
/// Latin letters written one-for-one as Voynich glyph groups, random word breaks
pub fn glyph_cipher(plain: &[String], n: usize, rng: &mut Rng) -> Vec<String> {
    let units = ["ckh", "cth", "cph", "cfh", "ch", "sh", "iiin", "iin", "in", "ee", "a", "o", "d", "y", "k", "t", "p", "f", "l", "r", "s", "q", "m", "g", "x", "v"];
    let lt: Vec<char> = letters(plain).chars().collect();
    let mp: HashMap<char, &str> = freq_order(&letters(plain)).into_iter().zip(units).collect();
    let (mut toks, mut i) = (Vec::new(), 0);
    while i < lt.len() && toks.len() < n {
        let k = 2 + rng.below(4);
        toks.push(lt[i..(i + k).min(lt.len())].iter().map(|c| mp[c]).collect::<String>()); i += k;
    }
    toks
}


pub struct Data {
    pub lat: Vec<String>, pub ita: Vec<String>, pub ger: Vec<String>, pub half_l: usize, pub cut_i: usize,
    pub lms: HashMap<&'static str, Lm>, pub pages: Vec<Page>, pub vb: Pages, pub va: Pages, pub n_tok: usize,
    pub blines: Vec<Vec<String>>, pub gen: Gen,
}
impl Data {
    pub fn load(d: &str) -> Data {
        let lat = gutenberg_words(&format!("{d}/pg218.txt"));
        let ita = gutenberg_words(&format!("{d}/pg1012.txt"));
        let ger = gutenberg_words(&format!("{d}/pg2229.txt"));
        let (half_l, cut_i) = (lat.len() / 2, (ita.len() as f64 * 0.7) as usize);
        let lms: HashMap<&str, Lm> = [("Latin", lm_entry(&lat)), ("Italian", lm_entry(&ita)), ("German", lm_entry(&ger)),
            ("Lat-1st", lm_entry(&lat[..half_l])), ("Ita-70%", lm_entry(&ita[..cut_i]))].into_iter().collect();
        let pages = parse_zl(&format!("{d}/ZL3b-n.txt"));
        let lang = |c: char| -> Pages { pages.iter().filter(|p| p.v.get(&'L') == Some(&c)).map(page_words).filter(|p| !p.is_empty()).collect() };
        let (vb, va) = (lang('B'), lang('A'));
        let n_tok = vb.iter().map(|p| p.len()).sum();
        let blines = b_lines(&pages);
        let gen = Gen::new(&blines);
        Data { lat, ita, ger, half_l, cut_i, lms, pages, vb, va, n_tok, blines, gen }
    }
    pub fn lat2(&self) -> &[String] { &self.lat[self.half_l..] }
    pub fn ita2(&self) -> &[String] { &self.ita[self.cut_i..] }
    /// self-citation nonsense as decipher.py makes it: lines of generator.generate(N_TOK, 8, .7, .15, .03)
    pub fn nonsense_lines(&self, rng: &mut Rng) -> Vec<Vec<String>> { self.gen.generate(self.n_tok, 8, 0.7, 0.15, 0.03, &self.blines[..40], rng) }
}
/// "k/n" argument -> (k, n)
pub fn part_arg(a: Option<&String>) -> (usize, usize) {
    a.map_or((0, 1), |s| { let v: Vec<usize> = s.split('/').map(|x| x.parse().unwrap()).collect(); (v[0], v[1]) })
}
