//! Port of the decipher.py driver: letter language models, fixed unit rules, train/test scoring.
use crate::letters::{solve, S, K};
use crate::*;
use std::collections::HashMap;

pub const LAMBDA: f64 = 1.0;
pub const ILS: usize = 30;
pub const TSTART: f64 = 50.0;
/// Round 44: the start temperature `run_f` hands the letter solver: TSTART unless a tool's "tstart=" argument set
/// another (Round 43 broke the Naibbe-style test cipher only with a cooler start)
pub static TSTART_RUN: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
/// takes a "tstart=<x>" argument out of the argument list, if there is one, and sets TSTART_RUN from it
pub fn tstart_arg(a: &mut Vec<String>) {
    if let Some(i) = a.iter().position(|x| x.starts_with("tstart=")) { TSTART_RUN.set(a.remove(i)[7..].parse().unwrap()).unwrap(); }
}
pub const AB: &[u8; 26] = b"abcdefghijklmnopqrstuvwxyz";

/// NFKD-fold a character to a-z (accents dropped), or nothing
pub fn fold(c: char) -> Option<char> {
    if c.is_ascii_lowercase() { return Some(c); }
    let base = match c {
        'à'..='å' | 'ā' | 'ă' | 'ą' => 'a', 'ç' | 'ć' | 'č' => 'c', 'è'..='ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
        'ì'..='ï' | 'ī' | 'į' => 'i', 'ñ' | 'ń' | 'ň' => 'n', 'ò'..='ö' | 'ō' | 'ő' => 'o', 'ù'..='ü' | 'ū' | 'ů' | 'ű' => 'u',
        'ý' | 'ÿ' => 'y', 'ś' | 'š' => 's', 'ź' | 'ż' | 'ž' => 'z', 'ř' => 'r', 'ď' => 'd', 'ť' => 't', 'ľ' | 'ĺ' => 'l', 'ğ' => 'g',
        _ => return None,
    };
    Some(base)
}
/// letters a-z of the words, accents removed, concatenated
pub fn letters<S2: AsRef<str>>(words: &[S2]) -> String { words.iter().flat_map(|w| w.as_ref().chars().filter_map(fold)).collect() }

/// interpolated 4-gram letter model: log2 P(x4 | x1..x3) over 26^4 cells, and the letter frequencies
pub fn build_lm(text: &str) -> (Vec<f64>, Vec<f64>) {
    let c: Vec<usize> = text.bytes().map(|b| (b - b'a') as usize).collect();
    let cnt: Vec<Vec<f64>> = (1..=4).map(|k| {
        let mut v = vec![0.0; K.pow(k as u32)];
        for w in c.windows(k) { v[w.iter().fold(0, |a, &x| a * K + x)] += 1.0; }
        v
    }).collect();
    let s0: f64 = cnt[0].iter().map(|x| x + 0.5).sum();
    let p1: Vec<f64> = cnt[0].iter().map(|x| (x + 0.5) / s0).collect();
    let total: f64 = cnt[0].iter().sum();
    let cond = |k: usize, i: usize| { // P(last | previous k-1) for k-gram index i
        let ctx = if k > 1 { cnt[k - 2][i / K] } else { total };
        if ctx > 0.0 { cnt[k - 1][i] / ctx } else { 0.0 }
    };
    let l = (0..K.pow(4)).map(|i| {
        let p = p1[i % K] * 0.05 + cond(2, i % (K * K)) * 0.15 + cond(3, i % (K * K * K)) * 0.30 + cond(4, i) * 0.50;
        (p + 1e-9).log2()
    }).collect();
    (l, p1)
}

pub const GLYPHS: [&str; 10] = ["ckh", "cth", "cph", "cfh", "ch", "sh", "iiin", "iin", "in", "ee"];
pub fn glyph_units(w: &str) -> Vec<String> {
    let mut out = Vec::new(); let mut i = 0;
    while i < w.len() {
        let g = GLYPHS.iter().find(|g| w[i..].starts_with(*g)).map_or(&w[i..i + 1], |g| *g);
        out.push(g.to_string()); i += g.len();
    }
    out
}
const SUF0: [&str; 40] = ["aiiin", "aiin", "ain", "iin", "in", "eedy", "edy", "eody", "ody", "dy", "eey", "ey", "y", "ol", "al", "or", "ar",
    "am", "om", "an", "ir", "air", "es", "eol", "eo", "chy", "o", "s", "l", "r", "d", "m", "eeedy", "oly", "aly", "ary", "ory", "oiin", "eeey", "eeol"];
/// suffixes, longest first (stable, like Python's sorted(key=len, reverse=True))
pub fn suffixes() -> Vec<&'static str> { let mut s = SUF0.to_vec(); s.sort_by(|a, b| b.len().cmp(&a.len())); s }
pub fn ps_units(w: &str, suf: &[&str]) -> Vec<String> {
    match suf.iter().find(|s| w.ends_with(*s) && w.len() > s.len()) {
        Some(s) => vec![format!("{}-", &w[..w.len() - s.len()]), format!("-{s}")],
        None => vec![w.to_string()],
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Model { Glyph, Word, PrefixSuffix, TagGlyph, TagPS, UntagGlyph, UntagPS }
/// position classes: middle, line-first, line-last, paragraph-first; tagged tokens are "class|word"
pub const CLASSES: [char; 4] = ['m', '^', '$', 'F'];
pub fn split_tag(w: &str) -> (&str, &str) { w.split_once('|').unwrap() }
impl Model {
    pub fn name(self) -> &'static str {
        match self { Model::Glyph => "glyph", Model::Word => "word", Model::PrefixSuffix => "prefix+suffix",
            Model::TagGlyph => "glyph@line", Model::TagPS => "pre+suf@line", Model::UntagGlyph => "glyph,no tags", Model::UntagPS => "pre+suf,no tag" }
    }
    pub fn units(self, w: &str, suf: &[&str]) -> Vec<String> {
        let tagged = |base: &dyn Fn(&str) -> Vec<String>| {
            let (c, b) = split_tag(w);
            if c == "m" { base(b) } else { base(b).into_iter().map(|u| format!("{u}@{c}")).collect() }
        };
        match self {
            Model::Glyph => glyph_units(w), Model::Word => vec![w.to_string()], Model::PrefixSuffix => ps_units(w, suf),
            Model::TagGlyph => tagged(&|b| glyph_units(b)), Model::TagPS => tagged(&|b| ps_units(b, suf)),
            Model::UntagGlyph => glyph_units(split_tag(w).1), Model::UntagPS => ps_units(split_tag(w).1, suf),
        }
    }
}

pub struct Lm { pub l: Vec<f64>, pub p1: Vec<f64>, pub dict: Vec<String> }
pub fn lm_entry(words: &[String]) -> Lm {
    let (l, p1) = build_lm(&letters(words));
    let ws: Vec<String> = words.iter().map(|w| letters(&[w])).filter(|w| w.len() >= 5).collect();
    Lm { l, p1, dict: most_common(&ws).into_iter().take(400).map(|x| x.0).collect() }
}

pub type Pages = Vec<Vec<String>>;
pub fn paginate(tokens: &[String]) -> Pages { tokens.chunks(278).map(|c| c.to_vec()).collect() }
pub fn train_test(pages: &Pages) -> (Pages, Pages) {
    (pages.iter().step_by(2).cloned().collect(), pages.iter().skip(1).step_by(2).cloned().collect())
}

/// unit vocabulary of the train pages (types seen at least twice), in first-seen order
pub fn vocab(train: &Pages, model: Model, suf: &[&str]) -> HashMap<String, usize> { vocab_f(train, &|w| model.units(w, suf)) }
pub type UnitFn<'a> = &'a dyn Fn(&str) -> Vec<String>;
pub fn vocab_f(train: &Pages, uf: UnitFn) -> HashMap<String, usize> {
    let us: Vec<String> = train.iter().flatten().flat_map(|w| uf(w)).collect();
    let mut keep: Vec<(String, usize)> = most_common(&us);
    let first: HashMap<&String, usize> = us.iter().enumerate().rev().map(|(i, u)| (u, i)).collect();
    keep.retain(|x| x.1 >= 2);
    keep.sort_by_key(|x| first[&x.0]);
    keep.into_iter().enumerate().map(|(i, (u, _))| (u, i)).collect()
}
pub fn encode(pages: &Pages, model: Model, suf: &[&str], vi: &HashMap<String, usize>) -> Vec<usize> { encode_f(pages, &|w| model.units(w, suf), vi) }
pub fn encode_f(pages: &Pages, uf: UnitFn, vi: &HashMap<String, usize>) -> Vec<usize> {
    pages.iter().flatten().flat_map(|w| uf(w)).filter_map(|u| vi.get(&u).copied()).collect()
}
pub fn bits_per_char(p: &[usize], l: &[f64]) -> f64 {
    -(3..p.len()).map(|e| l[((p[e - 3] * K + p[e - 2]) * K + p[e - 1]) * K + p[e]]).sum::<f64>() / (p.len() - 3) as f64
}

pub struct Eval { pub h: f64, pub gain_word: f64, pub gain_unit: f64, pub dict_ratio: f64, pub dict_per_k: f64, pub sample: String, pub dict_top: String }
fn count_nonoverlap(t: &str, w: &str) -> usize { t.matches(w).count() }
pub fn evaluate(key: &[usize], vi: &HashMap<String, usize>, pages: &Pages, model: Model, suf: &[&str], lm: &Lm, rng: &mut Rng) -> Eval {
    evaluate_f(key, vi, pages, &|w| model.units(w, suf), lm, rng)
}
pub fn evaluate_f(key: &[usize], vi: &HashMap<String, usize>, pages: &Pages, uf: UnitFn, lm: &Lm, rng: &mut Rng) -> Eval {
    let stream = |pg: &Pages| encode_f(pg, uf, vi).into_iter().map(|u| key[u]).collect::<Vec<usize>>();
    let p = stream(pages);
    let shuffled: Pages = pages.iter().map(|pg| { let mut s = pg.clone(); rng.shuffle(&mut s); s }).collect();
    let pw = stream(&shuffled);
    let mut pu = p.clone(); rng.shuffle(&mut pu);
    let txt: String = p.iter().map(|&i| AB[i] as char).collect();
    let txt_u: String = pu.iter().map(|&i| AB[i] as char).collect();
    let hits: usize = lm.dict.iter().map(|w| count_nonoverlap(&txt, w)).sum();
    let hits_u: usize = lm.dict.iter().map(|w| count_nonoverlap(&txt_u, w)).sum();
    let h = bits_per_char(&p, &lm.l);
    // which dictionary words make the hits: one frequent cipher word spelling one dictionary word can carry the count
    let mut by: Vec<(usize, &String)> = lm.dict.iter().map(|w| (count_nonoverlap(&txt, w), w)).filter(|x| x.0 > 0).collect();
    by.sort_by(|a, b| b.cmp(a));
    let dict_top = by.iter().take(3).map(|(c, w)| format!("{w} {}%", 100 * c / hits.max(1))).collect::<Vec<_>>().join(", ");
    Eval { h, gain_word: bits_per_char(&pw, &lm.l) - h, gain_unit: bits_per_char(&pu, &lm.l) - h,
           dict_ratio: (hits + 1) as f64 / (hits_u + 1) as f64, dict_per_k: 1000.0 * hits as f64 / txt.len() as f64,
           sample: txt.chars().take(160).collect(), dict_top }
}

/// solve a key on train pages with the letter solver, score it on train and test pages, print the result lines
pub struct Run { pub ev: Eval, pub key: Vec<usize>, pub vi: HashMap<String, usize> }
pub fn run(name: &str, pages: &Pages, lm_name: &str, lm: &Lm, model: Model, iters: usize, restarts: usize, rng: &mut Rng) -> Run {
    let suf = suffixes();
    run_f(name, pages, lm_name, lm, &|w| model.units(w, &suf), model.name(), iters, restarts, rng)
}
/// the same with any unit rule
pub fn run_f(name: &str, pages: &Pages, lm_name: &str, lm: &Lm, uf: UnitFn, cut: &str, iters: usize, restarts: usize, rng: &mut Rng) -> Run {
    let (train, test) = train_test(pages);
    let vi = vocab_f(&train, uf);
    let u = encode_f(&train, uf, &vi);
    let s = S { l: &lm.l, p1: &lm.p1, n: u.len(), lambda: LAMBDA };
    let (key, _) = solve(&u, &s, iters, restarts, ILS, *TSTART_RUN.get().unwrap_or(&TSTART), rng);
    let tr = evaluate_f(&key, &vi, &train, uf, lm, rng);
    let ev = evaluate_f(&key, &vi, &test, uf, lm, rng);
    println!("{:28}{:8}{:14}{:6} | train H {:.2} | TEST H {:.2}  gain(word order) {:+.3}  gain(all order) {:+.3}  dict hits/1000ch {:5.1} (x{:.2} vs shuffled){}",
             name, lm_name, cut, vi.len(), tr.h, ev.h, ev.gain_word, ev.gain_unit, ev.dict_per_k, ev.dict_ratio,
             TSTART_RUN.get().map_or(String::new(), |t| format!(" | tstart {t}")));
    println!("{:28}test sample: {}", "", ev.sample);
    println!("{:28}dict hits from: {}", "", ev.dict_top);
    Run { ev, key, vi }
}
/// bits/char of the test pages under a fixed key (units not in the vocabulary skipped)
pub fn h_pages(key: &[usize], vi: &HashMap<String, usize>, pages: &Pages, model: Model, lm: &Lm) -> f64 {
    let p: Vec<usize> = encode(pages, model, &suffixes(), vi).into_iter().map(|u| key[u]).collect();
    bits_per_char(&p, &lm.l)
}
/// null for tagged text: shuffle words only among slots of the same position class
pub fn class_shuffle(pg: &[String], rng: &mut Rng) -> Vec<String> {
    let mut out = pg.to_vec();
    for c in CLASSES {
        let idx: Vec<usize> = (0..pg.len()).filter(|&i| split_tag(&pg[i]).0.starts_with(c)).collect();
        let mut perm = idx.clone(); rng.shuffle(&mut perm);
        for (i, j) in idx.iter().zip(perm) { out[*i] = pg[j].clone(); }
    }
    out
}
/// tagged pages from a layout of (paragraph-start?, words) lines
pub fn line_classes(par_start: bool, n: usize) -> Vec<char> {
    let mut cl = vec!['m'; n];
    if n > 0 { cl[n - 1] = '$'; cl[0] = if par_start { 'F' } else { '^' }; }
    cl
}
pub type Layout = Vec<Vec<(bool, Vec<String>)>>;
pub fn tag_pages(layout: &Layout) -> Pages {
    layout.iter().map(|pg| pg.iter().flat_map(|(ps, ws)| line_classes(*ps, ws.len()).into_iter().zip(ws).map(|(c, w)| format!("{c}|{w}"))).collect()).collect()
}
pub fn voy_layout(pages: &[Page], lang: char) -> Layout {
    pages.iter().filter(|p| p.v.get(&'L') == Some(&lang))
        .map(|p| p.lines.iter().filter(|l| l.kind == 'P' && l.words.iter().any(|w| w.is_some()))
            .map(|l| (l.pos == '@', l.words.iter().flatten().cloned().collect())).collect::<Vec<_>>())
        .filter(|pg: &Vec<(bool, Vec<String>)>| !pg.is_empty()).collect()
}
/// write a key as text (one letter index per unit id) for later tests to reload
pub fn save_key(path: &str, key: &[usize]) { std::fs::write(path, key.iter().map(|k| k.to_string()).collect::<Vec<_>>().join("\n")).unwrap(); }
pub fn load_key(path: &str) -> Vec<usize> { std::fs::read_to_string(path).unwrap().lines().map(|l| l.parse().unwrap()).collect() }
