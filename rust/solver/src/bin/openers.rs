//! Round 53, the Grotefend test, cheap half: do Voynich's paragraphs open with a small set of words, as recipes do
//! (Recipe ..., Item ..., Ad ...)? Grotefend read Old Persian by guessing that a repeated opening was a royal formula.
//!
//! For every text: its paragraphs (or recipes), each a list of lines. Compared: the first words of paragraphs with the
//! first words of the other lines (Voynich's line starts have habits of their own), for texts whose lines are known.
//!  match = chance that two openers are the same word (%); near = same or one edit apart; pre2 / pre3 = same first two /
//!    three letters. "x" = that number divided by the same for other line starts; p = share of 2,000 relabelings of
//!    paragraph starts and other line starts that match at least as often.
//!  bare = Voynich only: the same after removing a gallows letter from the front (pchedal -> chedal), in case the
//!    gallows is an ornament like a painted initial.
//!  formula = the words most typical of a paragraph's first line: share of first lines that hold the word, against the
//!    share of other lines (recipes: accipe, recipe).
//! Texts: Voynich by section; two 14th-century Latin cookbooks (Gloning's text of Mulon's edition), as printed and
//! enciphered with the two-letters-per-word cipher; manuscripts of CATMuS and CREMMA whose scribes marked paragraphs
//! with a pilcrow at the start of a line (40 or more).
//! Usage: openers <data_dir>
use solver::{dec::letters, setup::*, *};
use std::collections::HashMap;

type Par = Vec<Vec<String>>; // lines of words
fn read(p: &str) -> String { String::from_utf8_lossy(&std::fs::read(p).unwrap_or_else(|e| panic!("{p}: {e}"))).into_owned() }
fn cut(s: &str, a: &str, b: &str) -> String { // remove every a...b
    let (mut o, mut r) = (String::new(), s);
    while let Some(i) = r.find(a) { o += &r[..i]; o.push(' '); match r[i..].find(b) { Some(j) => r = &r[i + j + b.len()..], None => { r = ""; } } }
    o + r
}
/// the numbered recipes ("12. -- text") of one cookbook page, as word lists
fn recipes(p: &str) -> Vec<Vec<String>> {
    let t = read(p);
    let s = t.find("parent-fieldname-text").expect("text div");
    let a = s + t[s..].find("<hr").unwrap(); let b = a + 4 + t[a + 4..].find("<hr").unwrap();
    // chapter headings go before the split, or they would hang on to the recipe above them
    let x = cut(&cut(&cut(&t[a..b], "<h2", "</h2>"), "<h3", "</h3>"), "<sup", "</sup>");
    let x = cut(&x, "<", ">").replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ").replace("&amp;", "&");
    let x = cut(&cut(&x, "<<", ">>"), "[", "]");
    let ps: Vec<&str> = x.split("--").collect();
    let num = |s: &str| { let s = s.trim_end(); s.ends_with('.') && s[..s.len() - 1].ends_with(|c: char| c.is_ascii_digit()) };
    let mut out = Vec::new();
    for i in 1..ps.len() {
        if num(ps[i - 1]) {
            let mut e = ps[i].to_string(); let mut j = i;
            while j + 1 < ps.len() && !num(ps[j]) { j += 1; e += " "; e += ps[j]; }
            out.push(e.to_lowercase().split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(String::from).collect());
        }
    }
    out
}
fn lines_of(e: &[String], lens: &[usize], at: &mut usize) -> Par { // Voynich line lengths
    let (mut o, mut i) = (Vec::new(), 0);
    while i < e.len() { let n = lens[*at % lens.len()]; *at += 1; o.push(e[i..(i + n).min(e.len())].to_vec()); i += n; }
    o
}
fn bare(w: &str) -> String {
    for g in ["cph", "cfh", "cth", "ckh"] { if let Some(r) = w.strip_prefix(g) { return format!("ch{r}"); } }
    let r = w.strip_prefix(['p', 'f', 't', 'k']).unwrap_or(w);
    if r.is_empty() { w.into() } else { r.into() }
}
/// chance (%) that two of the words agree: [same, same or one edit, first 2 letters, first 3 letters]
fn agree(ws: &[&String], near: bool) -> [f64; 4] {
    let n = ws.len() as f64;
    let pairs = |k: Option<usize>| 100.0 * counter(ws.iter().map(|w| k.map_or(w.to_string(), |k| w.chars().take(k).collect()))).values().map(|&c| (c * (c - 1)) as f64).sum::<f64>() / (n * (n - 1.0));
    let ne = if near {
        let c: Vec<(&String, usize)> = counter(ws.iter().copied()).into_iter().collect();
        let mut s = 0.0;
        for i in 0..c.len() { s += (c[i].1 * (c[i].1 - 1)) as f64; for j in 0..i { if lev(c[i].0, c[j].0) <= 1 { s += 2.0 * (c[i].1 * c[j].1) as f64; } } }
        100.0 * s / (n * (n - 1.0))
    } else { 0.0 };
    [pairs(None), ne, pairs(Some(2)), pairs(Some(3))]
}
fn report(name: &str, ps: &[Par], voynich: bool, rng: &mut Rng) {
    let ps: Vec<&Par> = ps.iter().filter(|p| p.first().is_some_and(|l| !l.is_empty())).collect();
    let run = |tag: &str, f: &dyn Fn(&str) -> String, rng: &mut Rng| {
        let op: Vec<String> = ps.iter().map(|p| f(&p[0][0])).collect();
        let ot: Vec<String> = ps.iter().flat_map(|p| p[1..].iter()).filter_map(|l| l.first()).map(|w| f(w)).collect();
        let (a, b) = (agree(&op.iter().collect::<Vec<_>>(), true), agree(&ot.iter().collect::<Vec<_>>(), true));
        let mut all: Vec<&String> = op.iter().chain(&ot).collect(); let mut hits = [0usize; 4];
        for _ in 0..2000 { rng.shuffle(&mut all); let x = agree(&all[..op.len()], false); for q in [0, 2, 3] { hits[q] += (x[q] >= a[q]) as usize; } }
        let mc = most_common(&op); let n = op.len() as f64;
        print!("{:52}", format!("{name}{tag}"));
        print!(" {:4} openers, {:3.0}% distinct |", op.len(), 100.0 * mc.len() as f64 / n);
        for (q, l) in ["match", "near", "pre2", "pre3"].iter().enumerate() {
            print!(" {l} {:5.2} x{:<4.1}{}", a[q], a[q] / b[q].max(1e-9), if q == 1 { String::new() } else { format!(" p {:.3}", hits[q] as f64 / 2000.0) });
        }
        println!("\n{:52} top: {}", "", mc.iter().take(8).map(|(w, c)| format!("{w} {:.0}%", 100.0 * *c as f64 / n)).collect::<Vec<_>>().join(", "));
    };
    run("", &|w| w.to_string(), rng);
    if voynich { run(" (bare)", &bare, rng); }
    let firsts: Vec<&Vec<String>> = ps.iter().map(|p| &p[0]).collect();
    let others: Vec<&Vec<String>> = ps.iter().flat_map(|p| p[1..].iter()).collect();
    let share = |ls: &[&Vec<String>]| { let mut c: HashMap<String, f64> = HashMap::new(); for l in ls { let mut s: Vec<&String> = l.iter().collect(); s.sort(); s.dedup(); for w in s { *c.entry(w.clone()).or_insert(0.0) += 100.0 / ls.len() as f64; } } c };
    let (f, o) = (share(&firsts), share(&others));
    let mut d: Vec<(f64, &String)> = f.iter().map(|(w, x)| (x - o.get(w).unwrap_or(&0.0), w)).collect();
    d.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(b.1)));
    println!("{:52} formula: {}", "", d.iter().take(6).map(|(_, w)| format!("{w} {:.0}% ({:.0}%)", f[*w], o.get(*w).unwrap_or(&0.0))).collect::<Vec<_>>().join(", "));
}
fn pilcrow(ls: &[Vec<String>]) -> Vec<Par> { // lines in the order given; a pilcrow opens a paragraph. The rows are not in reading order, so every other line only serves as "other line starts"
    let mut heads: Vec<Par> = Vec::new(); let mut rest: Par = Vec::new();
    for l in ls {
        if l[0].starts_with(['¶', '⁋']) {
            let mut l = l.clone(); let w = l[0].trim_start_matches(['¶', '⁋', ' ']).to_string();
            if w.is_empty() { l.remove(0); } else { l[0] = w; }
            if !l.is_empty() { heads.push(vec![l]); }
        } else { rest.push(l.clone()); }
    }
    if let Some(h) = heads.first_mut() { h.extend(rest); }
    heads
}
fn toks(s: &str) -> Vec<String> { s.to_lowercase().split(|c: char| c.is_whitespace() || ".:;,?!/·‧".contains(c)).filter(|w| w.chars().any(|c| c.is_alphabetic() || "¶⁋⁊".contains(c))).map(String::from).collect() }

fn main() {
    let d = std::env::args().nth(1).expect("usage: openers <data_dir>");
    let mut rng = Rng(5300);
    let pages = parse_zl(&format!("{d}/ZL3b-n.txt"));
    let voy = |f: &dyn Fn(&Page) -> bool| -> Vec<Par> {
        let mut out: Vec<Par> = Vec::new();
        for p in pages.iter().filter(|p| f(p)) {
            let mut open = false;
            for l in p.lines.iter().filter(|l| l.kind == 'P') {
                if l.pos == '@' { out.push(Vec::new()); open = true; }
                if !open { continue; }
                // an unreadable first word can't be compared: such a paragraph is dropped below, such a line is skipped
                let first_ok = l.words.first().is_some_and(|w| w.is_some());
                if l.pos == '@' && !first_ok { out.pop(); open = false; continue; }
                if first_ok { out.last_mut().unwrap().push(l.words.iter().flatten().cloned().collect()); }
            }
        }
        out
    };
    let is = |k: char, c: char| move |p: &Page| p.v.get(&k) == Some(&c);
    println!("== Voynich");
    report("stars section (Quire 20)", &voy(&is('Q', 'T')), true, &mut rng);
    report("biological section", &voy(&is('I', 'B')), true, &mut rng);
    report("herbal pages, Currier A", &voy(&|p| p.v.get(&'I') == Some(&'H') && p.v.get(&'L') == Some(&'A')), true, &mut rng);
    report("herbal pages, Currier B", &voy(&|p| p.v.get(&'I') == Some(&'H') && p.v.get(&'L') == Some(&'B')), true, &mut rng);
    report("pharmaceutical section", &voy(&is('I', 'P')), true, &mut rng);
    println!("\n== Latin cookbooks, 14th century");
    let lens: Vec<usize> = pages.iter().filter(|p| p.v.get(&'I') == Some(&'S')).flat_map(|p| p.lines.iter()).filter(|l| l.kind == 'P').map(|l| l.words.len()).filter(|&n| n > 0).collect();
    let (lib, tra) = (recipes(&format!("{d}/dl_la_liber/mul2-lib.htm")), recipes(&format!("{d}/dl_la_tract/mul1-tra.htm")));
    let both: Vec<Vec<String>> = lib.iter().chain(&tra).cloned().collect();
    let lay = |es: &[Vec<String>]| -> Vec<Par> { let mut at = 0; es.iter().map(|e| lines_of(e, &lens, &mut at)).collect() };
    report("Liber de coquina", &lay(&lib), false, &mut rng);
    report("Tractatus de modo preparandi", &lay(&tra), false, &mut rng);
    report("both", &lay(&both), false, &mut rng);
    // enciphered: every recipe starts on a fresh cipher word, so an odd last letter is dropped
    for (bk, es) in [("both", &both), ("Liber", &lib), ("Tractatus", &tra)] { for hom in [false, true] {
        let es: Vec<String> = es.iter().map(|e| { let mut s = letters(e); if s.len() % 2 == 1 { s.pop(); } s }).collect();
        let n: usize = es.iter().map(|e| e.len() / 2).sum();
        let mut c = verbose2(&es.iter().cloned().chain(["aa".to_string()]).collect::<Vec<_>>(), n + 1, hom, &mut rng).into_iter();
        let enc: Vec<Vec<String>> = es.iter().map(|e| (0..e.len() / 2).map(|_| c.next().unwrap()).collect()).collect();
        report(&format!("{bk}, two-letter cipher{}", if hom { ", several symbols per letter" } else { "" }), &lay(&enc), false, &mut rng);
    } }
    println!("\n== manuscripts whose scribes marked paragraphs with a pilcrow");
    let mut by: Vec<(String, Vec<Vec<String>>)> = Vec::new(); let mut ix: HashMap<String, usize> = HashMap::new();
    for x in read(&format!("{d}/catmus_lines.tsv")).lines().skip(1) {
        let f: Vec<&str> = x.split('\t').collect();
        if f.len() < 11 || f[7] != "MainZone" || f[6] != "prose" { continue; }
        let l = toks(f[10]); if l.is_empty() { continue; }
        let k = format!("{} ({}, {}th c., {})", f[2], f[3], f[4], f[5]);
        let i = *ix.entry(k.clone()).or_insert_with(|| { by.push((k, Vec::new())); by.len() - 1 });
        by[i].1.push(l);
    }
    let mut dirs: Vec<_> = std::fs::read_dir(format!("{d}/cremma")).unwrap().flatten().filter(|e| e.path().is_dir()).collect();
    dirs.sort_by_key(|e| e.file_name());
    for e in dirs {
        let mut fs: Vec<_> = std::fs::read_dir(e.path()).unwrap().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x == "txt")).collect(); fs.sort();
        by.push((format!("CREMMA {} (Latin)", e.file_name().to_string_lossy()), fs.iter().flat_map(|f| read(&f.to_string_lossy()).lines().map(toks).filter(|l| !l.is_empty()).collect::<Vec<_>>()).collect()));
    }
    for (k, ls) in &by { let ps = pilcrow(ls); if ps.len() >= 40 { report(k, &ps, false, &mut rng); } }
}
