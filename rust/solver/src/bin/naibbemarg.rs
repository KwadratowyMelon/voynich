//! Round 58 (TODO "a complete model for the designs whose test ciphers never broke"): the Naibbe-style mixture of
//! Rounds 6, 35, 43 and 45, scored with a complete model as in Round 57. Every cipher word may be read two ways:
//!   one letter: the whole word is a sign (the TOP commonest word types can be, and any repeated word that doesn't split);
//!   two letters: its start and its ending are signs, cut by the rule of Round 4.
//! The score sums over both readings of every word (forward algorithm; the 4-gram context runs across words), with
//! prior one() for one letter and each sign's share of its letter as in Round 57, in bits per word above "every word drawn
//! from its own frequency". Rounds 6 to 45 had to decide the readings before solving, by a fixed rule; here a one-letter
//! word may even look exactly like a two-letter one.
//! Test ciphers (setup::naibbe_from): 1-3 forms a letter in each place, 40% one-letter words (share= changes that). "plain": one-letter words
//! are common Voynich words that are no start + ending of the tables (Round 43); "ambiguous": they may be.
//! Controls: self-citation nonsense, and the two meaningless texts of Round 55 whose word order is closest to Voynich B's.
//! Modes:  one     one table set for the whole text; trained on 5,000 words of the even pages, tested on the odd ones
//!         groups=I / groups=H   a new table set for each section / each scribe of Voynich B (Round 45), each solved alone
//!         pages   a new table set for every page; each page solved alone and scored on itself
//!         checks  Voynich B against the four meaningless texts of Round 52 that reach its link between words two apart
//! Usage: naibbemarg <data_dir> truth <mode>
//!        naibbemarg <data_dir> solve <mode> [k/n] [restarts=20] [steps=40000] [t0=50] [seed=580] [one=0.4] [share=0.4]
//!        [only=<text in the job name>]   (one= is the share of one-letter words the model assumes, share= the test ciphers')
use solver::{dec::*, marg::*, setup::*, *};
use std::collections::{HashMap, HashSet};

static ONE: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
/// the share of one-letter words the model assumes
fn one() -> f64 { *ONE.get().unwrap_or(&0.4) }
const TOP: usize = 200;
const NO: u16 = u16::MAX;
/// each word's signs: [whole word, start, ending], NO where that reading isn't open; its own frequency; its page;
/// counts per sign
struct Text { w: Vec<[u16; 3]>, inv: Vec<f64>, pg: Vec<usize>, cnt: Vec<f64>, class: Vec<u8> }

/// signs of the training words in first-seen order: starts and endings seen twice or more; as whole words the TOP
/// commonest word types seen twice or more, and every repeated word that doesn't split
fn vocab(train: &[String]) -> HashMap<String, usize> {
    let suf = suffixes(); let f = counter(train.iter());
    let mut top: Vec<(&String, usize)> = f.iter().map(|(w, &c)| (*w, c)).filter(|x| x.1 >= 2).collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    let top: HashSet<&String> = top.iter().take(TOP).map(|x| x.0).collect();
    let parts = counter(train.iter().flat_map(|w| { let u = ps_units(w, &suf); if u.len() == 2 { u } else { vec![] } }));
    let mut v: HashMap<String, usize> = HashMap::new();
    for w in train {
        let u = ps_units(w, &suf);
        if top.contains(w) || (u.len() == 1 && f[w] >= 2) { let n = v.len(); v.entry(format!("={w}")).or_insert(n); }
        if u.len() == 2 { for x in u { if parts[&x] >= 2 { let n = v.len(); v.entry(x).or_insert(n); } } }
    }
    v
}
fn text(words: &[(usize, String)], vi: &HashMap<String, usize>, freq: &HashMap<&String, usize>, total: usize) -> Text {
    let suf = suffixes(); let mut t = Text { w: vec![], inv: vec![], pg: vec![], cnt: vec![0.0; vi.len()], class: vec![0; vi.len()] };
    for (u, &i) in vi { t.class[i] = if u.starts_with('=') { 2 } else if u.ends_with('-') { 0 } else { 1 }; }
    let g = |s: &str| vi.get(s).map_or(NO, |&i| i as u16);
    for (pg, w) in words {
        let u = ps_units(w, &suf); let one = g(&format!("={w}"));
        let (a, b) = if u.len() == 2 { (g(&u[0]), g(&u[1])) } else { (NO, NO) }; let two = a != NO && b != NO;
        if one == NO && !two { continue; }
        if one != NO { t.cnt[one as usize] += 1.0; }
        if two { t.cnt[a as usize] += 1.0; t.cnt[b as usize] += 1.0; }
        t.w.push([one, if two { a } else { NO }, if two { b } else { NO }]); t.inv.push(total as f64 / freq[w] as f64); t.pg.push(*pg);
    }
    t
}
/// the letters of each word under its two readings (0 = one letter, 1 = two letters)
fn lets(t: &Text, key: &[u8]) -> Vec<[[usize; 2]; 2]> {
    let l = |s: u16| if s == NO { 4 } else { key[s as usize] as usize }; t.w.iter().map(|w| [[l(w[0]), 0], [l(w[1]), l(w[2])]]).collect()
}
/// the last three letters before word i, when words i-1, i-2, i-3 were read as bits 0, 1, 2 of s say (1 = two letters)
fn ctx(lt: &[[[usize; 2]; 2]], i: usize, s: usize) -> [usize; 3] {
    let (mut c, mut k) = ([4; 3], 3);
    for back in 1..=3 { if k == 0 || i < back { break; } let w = &lt[i - back];
        if (s >> (back - 1)) & 1 == 1 { c[k - 1] = w[1][1]; k -= 1; if k > 0 { c[k - 1] = w[1][0]; k -= 1; } } else { c[k - 1] = w[0][0]; k -= 1; } }
    c
}
/// P(reading r of word i | the context c), prior and sign shares included
fn step(t: &Text, m: &Lm4, em: &[f64], lt: &[[[usize; 2]; 2]], i: usize, c: [usize; 3], r: usize) -> f64 {
    let w = t.w[i]; let x = &lt[i][r];
    if r == 0 { if w[0] == NO { return 0.0; } one() * em[w[0] as usize] * t.inv[i] * m.p[at(c[1], c[2], x[0])][c[0]] as f64 }
    else { if w[1] == NO { return 0.0; } (1.0 - one()) * em[w[1] as usize] * em[w[2] as usize] * t.inv[i] * (m.p[at(c[1], c[2], x[0])][c[0]] as f64 * m.p[at(c[2], x[0], x[1])][c[1]] as f64) }
}
/// log2 P(text | key) - log2 P(text | every word from its own frequency): forward algorithm over the readings
fn score(t: &Text, m: &Lm4, key: &[u8], em: &[f64]) -> f64 {
    let lt = lets(t, key); let (mut f, mut scale) = ([0f64; 8], 0.0); f[0] = 1.0;
    for i in 0..t.w.len() {
        let mut g = [0f64; 8];
        for s in 0..8 { if f[s] == 0.0 { continue; } let c = ctx(&lt, i, s); for r in 0..2 { g[((s << 1) & 7) | r] += f[s] * step(t, m, em, &lt, i, c, r); } }
        f = g;
        if i % 16 == 15 { let z: f64 = f.iter().sum(); if z == 0.0 { return -1e18; } for x in &mut f { *x /= z; } scale += z.log2(); }
    }
    scale + f.iter().sum::<f64>().log2()
}
/// the likeliest reading of every word (Viterbi over the same states), as the letters it gives
fn decode(t: &Text, m: &Lm4, key: &[u8], em: &[f64]) -> String {
    let lt = lets(t, key); let n = t.w.len(); let mut v = [f64::NEG_INFINITY; 8]; v[0] = 0.0; let mut back = vec![[0u8; 8]; n];
    for i in 0..n {
        let mut g = [f64::NEG_INFINITY; 8];
        for s in 0..8 { if v[s] == f64::NEG_INFINITY { continue; } let c = ctx(&lt, i, s);
            for r in 0..2 { let p = step(t, m, em, &lt, i, c, r); if p == 0.0 { continue; } let x = v[s] + p.log2(); let ns = ((s << 1) & 7) | r; if x > g[ns] { g[ns] = x; back[i][ns] = s as u8; } } }
        v = g;
    }
    let mut s = (0..8).max_by(|&a, &b| v[a].total_cmp(&v[b])).unwrap(); let mut rd = vec![0usize; n];
    for i in (0..n).rev() { rd[i] = s & 1; s = back[i][s] as usize; }
    (0..n).flat_map(|i| if rd[i] == 0 { vec![lt[i][0][0]] } else { lt[i][1].to_vec() }).map(|l| (b'a' + l as u8) as char).collect()
}
fn total(t: &Text, m: &Lm4, key: &[u8]) -> f64 { score(t, m, key, &emission(&t.cnt, &t.class, key)) }

struct Job { name: String, pages: Pages, lm: &'static str, truth: Option<HashMap<String, usize>> }
/// the Naibbe-style cipher of `plain` cut to the sizes of `groups`, a new table set for each group (shuffled: as Round 45)
fn ciphers(plain: &[String], groups: &[Pages], vb: &Pages, shuffled: bool, ambiguous: bool, share: f64, rng: &mut Rng) -> Vec<(Pages, HashMap<String, usize>)> {
    let lt: Vec<char> = letters(plain).chars().collect(); let mut i = 0;
    groups.iter().map(|g| { let n = g.iter().map(|p| p.len()).sum(); let (w, tr, next) = naibbe_from(&lt, i, n, vb, shuffled, ambiguous, share, rng); i = next;
        let mut it = w.into_iter(); (g.iter().map(|p| it.by_ref().take(p.len()).collect()).collect(), tr) }).collect()
}
fn jobs(dt: &Data, mode: &str, share: f64) -> (Vec<Job>, bool) {
    let ger = &dt.ger[(dt.ger.len() as f64 * 0.7) as usize..];
    let langs: [(&str, &[String], &'static str); 3] = [("Latin", dt.lat2(), "Lat-1st"), ("Italian", dt.ita2(), "Ita-70%"), ("German", ger, "Ger-70%")];
    // the groups of Voynich B pages that get a table set each, with their names
    let groups: Vec<(String, Pages)> = match mode {
        "one" | "checks" => vec![("".into(), dt.vb.clone())],
        "pages" => dt.vb.iter().enumerate().filter(|(_, p)| p.len() >= 250).take(12).map(|(i, p)| (format!(" page {i}"), vec![p.clone()])).collect(),
        g => { let gv = g.strip_prefix("groups=").unwrap().chars().next().unwrap(); let mut v: Vec<(char, Pages)> = Vec::new();
            for p in dt.pages.iter().filter(|p| p.v.get(&'L') == Some(&'B')) { let w = page_words(p); if w.is_empty() { continue; } let c = *p.v.get(&gv).unwrap_or(&'?');
                match v.iter_mut().find(|x| x.0 == c) { Some(x) => x.1.push(w), None => v.push((c, vec![w])) } }
            v.into_iter().filter(|g| g.1.iter().map(|p| p.len()).sum::<usize>() >= 3000).map(|(c, p)| (format!(" ${gv}={c}"), p)).collect() }
    };
    let gp: Vec<Pages> = groups.iter().map(|g| g.1.clone()).collect(); let mut js = Vec::new();
    // meaningless texts cut to the same pages while their words last
    let cut = |file: &str, label: &str, lms: &[&'static str], js: &mut Vec<Job>| {
        let ws: Vec<String> = std::fs::read_to_string(format!("{}/{file}.txt", dt_dir())).unwrap().split_whitespace().map(String::from).collect(); let mut k = 0;
        for (name, g) in &groups { let pages: Pages = g.iter().filter_map(|p| { if k + p.len() > ws.len() { return None; } let v = ws[k..k + p.len()].to_vec(); k += p.len(); Some(v) }).collect();
            if pages.is_empty() { continue; }
            for &lm in lms { js.push(Job { name: format!("{label}, as {lm}{name}"), pages: pages.clone(), lm, truth: None }); } }
    };
    if mode == "checks" {
        for g in ["3_spelling_K16_2", "3_spelling_K16_13", "5_spelling_K32_strong_10", "5_spelling_K32_strong_14"] { cut(&format!("gen_more/{g}"), &format!("two-apart nonsense {g}"), &["Latin", "Italian"], &mut js); }
        for lm in ["Latin", "Italian", "German"] { js.push(Job { name: format!("VOYNICH B, as {lm}"), pages: dt.vb.clone(), lm, truth: None }); }
        return (js, false);
    }
    for (li, (lang, plain, lm)) in langs.iter().enumerate() { for amb in [false, true] {
        if mode != "one" && !amb { continue; }
        let cs = ciphers(plain, &gp, &dt.vb, mode != "one", amb, share, &mut Rng(58 + 10 * li as u64 + amb as u64));
        let sh = if (share - 0.4).abs() > 1e-9 { format!(", {:.0}% one-letter", 100.0 * share) } else { String::new() };
        for ((name, _), (pages, tr)) in groups.iter().zip(cs) { js.push(Job { name: format!("{lang} {}{name}{sh}", if amb { "ambiguous" } else { "plain" }), pages, lm, truth: Some(tr) }); }
    } }
    let sc = dt.nonsense_lines(&mut Rng(11)).concat(); let mut k = 0;
    for (name, g) in &groups { let pages: Pages = g.iter().map(|p| { let v = sc[k..k + p.len()].to_vec(); k += p.len(); v }).collect();
        for lm in ["Latin", "Italian", "German"] { js.push(Job { name: format!("nonsense, as {lm}{name}"), pages: pages.clone(), lm, truth: None }); } }
    // Round 55's two meaningless texts closest to Voynich B on word order (gap, pairs, first/last glyphs), chosen before
    // this round's runs
    for gj in ["A_K8_36", "A_K8_20"] { cut(&format!("gen_joint/{gj}"), &format!("word-order nonsense {gj}"), &["Latin", "Italian", "German"], &mut js); }
    for (name, g) in &groups { for lm in ["Latin", "Italian", "German"] { js.push(Job { name: format!("VOYNICH B, as {lm}{name}"), pages: g.clone(), lm, truth: None }); } }
    if mode == "one" { for lm in ["Latin", "Italian", "German"] { js.push(Job { name: format!("VOYNICH A, as {lm}"), pages: dt.va.clone(), lm, truth: None }); } }
    (js, mode == "pages")
}
/// training and test text (a page alone: the same text twice), at most 5,000 words each, and the training signs
fn split(j: &Job, inside: bool) -> (Text, Text, HashMap<String, usize>) {
    let flat = |p: Pages| -> Vec<(usize, String)> { p.into_iter().enumerate().flat_map(|(i, pg)| pg.into_iter().map(move |w| (i, w))).take(5000).collect() };
    let (tr, te) = if inside { (flat(j.pages.clone()), flat(j.pages.clone())) } else { let (a, b) = train_test(&j.pages); (flat(a), flat(b)) };
    let trw: Vec<String> = tr.iter().map(|x| x.1.clone()).collect(); let tew: Vec<String> = te.iter().map(|x| x.1.clone()).collect();
    let vi = vocab(&trw); let f = if inside { counter(trw.iter()) } else { counter(trw.iter().chain(&tew)) }; let n = if inside { trw.len() } else { trw.len() + tew.len() };
    (text(&tr, &vi, &f, n), text(&te, &vi, &f, n), vi)
}
/// the true key: the cipher's own letters, and for signs its tables don't have, the letters that score best with them
fn true_key(t: &Text, m: &Lm4, vi: &HashMap<String, usize>, tm: &HashMap<String, usize>) -> (Vec<u8>, Vec<bool>) {
    let mut k = vec![4u8; vi.len()]; let mut free = vec![true; vi.len()];
    for (u, &i) in vi { if let Some(&l) = tm.get(u) { k[i] = l as u8; free[i] = false; } }
    let s = total(t, m, &k); (polish(&t.class, &free, (s, k), &|k| total(t, m, k)).1, free)
}
fn dt_dir() -> String { std::env::args().nth(1).unwrap() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let mut dt = Data::load(&a[1]);
    let g = lm_entry(&dt.ger[..(dt.ger.len() as f64 * 0.7) as usize]); dt.lms.insert("Ger-70%", g);
    let arg = |k: &str, d: usize| a.iter().find_map(|x| x.strip_prefix(k)).map_or(d, |x| x.parse().unwrap());
    let argf = |k: &str, d: f64| a.iter().find_map(|x| x.strip_prefix(k)).map_or(d, |x| x.parse().unwrap()); ONE.set(argf("one=", 0.4)).unwrap();
    let only = a.iter().find_map(|x| x.strip_prefix("only=")); let (js, inside) = jobs(&dt, &a[3], argf("share=", 0.4));
    let js: Vec<&Job> = js.iter().filter(|j| only.map_or(true, |o| j.name.contains(o))).collect();
    if a[2] == "truth" {
        println!("bits per word above 'every word from its own frequency' ({}): the true key, half its signs shuffled, frequency-matched keys (best of 20)", if inside { "each page scored on itself" } else { "training pages" });
        for j in js.iter().filter(|j| j.truth.is_some()) {
            let (t, _, vi) = split(j, inside); let lm = &dt.lms[j.lm]; let m = Lm4::new(lm); let mut rng = Rng(58); let n = t.w.len() as f64;
            let (k, free) = true_key(&t, &m, &vi, j.truth.as_ref().unwrap());
            let mut h = k.clone(); for cl in 0..3 { let s: Vec<usize> = (0..k.len()).filter(|&i| t.class[i] == cl && !free[i] && rng.unit() < 0.5).collect(); let mut l: Vec<u8> = s.iter().map(|&i| k[i]).collect(); rng.shuffle(&mut l); for (i, l) in s.iter().zip(l) { h[*i] = l; } }
            let r = (0..20).map(|_| total(&t, &m, &start(&t.cnt, &t.class, &lm.p1, &mut rng))).fold(f64::MIN, f64::max);
            println!("{:34} {:5} words {:4} signs ({:3} not in the tables) {:+.3}  {:+.3}  {:+.3}", j.name, t.w.len(), k.len(), free.iter().filter(|x| **x).count(), total(&t, &m, &k) / n, total(&t, &m, &h) / n, r / n);
        }
        return;
    }
    let (part, nparts) = part_arg(a.get(4).filter(|x| x.contains('/'))); let (restarts, steps) = (arg("restarts=", 20), arg("steps=", 40000));
    for (q, j) in js.iter().enumerate() {
        if q % nparts != part { continue; }
        let (t, te, vi) = split(j, inside); let lm = &dt.lms[j.lm]; let m = Lm4::new(lm); let n = t.w.len() as f64;
        let tk = j.truth.as_ref().map(|tm| true_key(&t, &m, &vi, tm));
        let share = |key: &[u8]| tk.as_ref().map(|(k, free)| { let c = |f: &dyn Fn(usize) -> bool| (0..k.len()).filter(|&i| !free[i] && f(i)).map(|i| t.cnt[i]).sum::<f64>(); c(&|i| k[i] == key[i]) / c(&|_| true) });
        let mut runs: Vec<(f64, Vec<u8>)> = (0..restarts).map(|r| { let mut rng = Rng(arg("seed=", 580) as u64 + r as u64); let k = start(&t.cnt, &t.class, &lm.p1, &mut rng); anneal(&t.class, &lm.p1, k, steps, arg("t0=", 50) as f64, &mut rng, &|k| total(&t, &m, k)) }).collect();
        runs.sort_by(|a, b| b.0.total_cmp(&a.0));
        let hit = if tk.is_some() { format!(", {} of {restarts} near it before polishing", runs.iter().filter(|r| share(&r.1).unwrap() > 0.6).count()) } else { String::new() };
        runs[0] = polish(&t.class, &vec![true; t.cnt.len()], runs[0].clone(), &|k| total(&t, &m, k)); let key = &runs[0].1; let em = emission(&t.cnt, &t.class, key);
        // word order: the score in order against the mean of 10 shuffles within each page, on unseen pages (a page
        // alone: on itself)
        let real = score(&te, &m, key, &em); let mut rng = Rng(5877); let nt = te.w.len();
        let sh: f64 = (0..10).map(|_| { let mut o: Vec<usize> = (0..nt).collect(); let mut s = 0;
            while s < nt { let e = (s..nt).find(|&e| te.pg[e] != te.pg[s]).unwrap_or(nt); rng.shuffle(&mut o[s..e]); s = e; }
            score(&Text { w: o.iter().map(|&i| te.w[i]).collect(), inv: o.iter().map(|&i| te.inv[i]).collect(), pg: vec![], cnt: vec![], class: vec![] }, &m, key, &em) }).sum::<f64>() / 10.0;
        let right = tk.as_ref().map_or(String::new(), |(k, _)| format!(" | signs right {:3.0}%, true key {:+.3}", 100.0 * share(key).unwrap(), total(&t, &m, k) / n));
        // the decoded text: dictionary words of the language (Rounds 4-51) against the same letters shuffled
        let dec = decode(&te, &m, key, &em); let mut sl: Vec<char> = dec.chars().collect(); rng.shuffle(&mut sl); let sl: String = sl.into_iter().collect();
        let hits = |s: &str| lm.dict.iter().map(|w| s.matches(w.as_str()).count()).sum::<usize>(); let (h, hu) = (hits(&dec), hits(&sl));
        println!("{:34} {:5} words {:3} signs | best {:+.3} (next runs {}{hit}) | {} {:+.3}, word order {:+.3} | dictionary words per 1000 letters {:.1} (x{:.2} shuffled){right}", j.name, t.w.len(), key.len(), runs[0].0 / n,
            runs[1..].iter().take(4).map(|r| format!("{:+.3}", r.0 / n)).collect::<Vec<_>>().join(" "), if inside { "same page" } else { "unseen pages" }, real / nt as f64, (real - sh) / nt as f64,
            1000.0 * h as f64 / dec.len() as f64, (h + 1) as f64 / (hu + 1) as f64);
        println!("{:34} decoded: {}", "", dec.chars().take(130).collect::<String>());
    }
}
