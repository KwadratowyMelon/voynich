//! Round 56: names whose place is certain. The zodiac pages show their sign, so unlike the plants of Round 54 nobody can
//! have named them wrongly. Is there one key that finds the right sign or month name on each of the 12 pages?
//! And the round diagrams with 12 or 28 labels: do the labels spell the 12 signs, the 12 months or the 28 mansions of the
//! moon in their order (any starting point, either direction)?
//!
//! Key and score as in Round 54 (solver::crib). Zodiac pages: a page may hold its name in any word, or in any label, in
//! full, cut short or as consonants; or spelled two letters a word by the words that open a ring of text (anywhere in the
//! text is out of reach: with that many places to choose from, wrong names fit as well as planted ones). The same search with the names
//! dealt to the wrong pages gives p. Diagrams: the best of all starting points and directions, against the same
//! names in shuffled orders. Each language has its own row, one name per page, so a page has no choice of name.
//! Power: the names are enciphered with a random key and planted on a share of the pages or labels.
//! Twins: two pages show Aries and two Taurus. Do they share words that no other zodiac page has? Needs no key.
//! Usage: starnames <data_dir> <twins | power | zodiac | order | orderpower>
use solver::{crib::*, dec::*, *};
use std::collections::{HashMap, HashSet};

/// from Aries (April) on; u for v, i for j and y. My own compilation of medieval spellings.
const LISTS: [(&str, &str); 8] = [
    ("signs, Latin", "aries taurus gemini cancer leo uirgo libra scorpio sagittarius capricornus aquarius pisces"),
    ("signs, Italian", "ariete tauro gemelli cancro leone uergine bilancia scorpione sagittario capricorno acquario pesci"),
    ("signs, French", "mouton torel iumeaus cancre lion uierge balance escorpion sagitaire capricorne uerseur poissons"),
    ("signs, German", "wider stier zwiling krebs lewe iuncfrawe wage scorpion schutze steinpock wasserman fisch"),
    ("months, Latin", "aprilis maius iunius iulius augustus september october nouember december ianuarius februarius martius"),
    ("months, Italian", "aprile maggio giugno luglio agosto settembre ottobre nouembre dicembre gennaio febbraio marzo"),
    ("months, French", "abril mai ioni iollet aust septembre octembre nouembre decembre ianuier feurier mars"),
    ("months, German", "aprille meie brachmonat heumonat augst herbstmonat weinmonat wintermonat cristmonat ianer hornung merz")];
/// the 28 mansions of the moon, Latin Picatrix style, from my own knowledge
const MANSIONS: &str = "alnath albotain azoraie aldebaran almices athaia aldirah annathra atarf algebha azobra acarfa alahue azimech argafra azubene alichil alcalb exaula nahaim elbelda caadaldeba caadebolach caadazod caadalhacbia almiquedam algarfalmuehar arrexhe";
/// zodiac pages and their place in the lists
const ZODIAC: [(&str, usize); 12] = [("f70v2", 11), ("f70v1", 0), ("f71r", 0), ("f71v", 1), ("f72r1", 1), ("f72r2", 2), ("f72r3", 3), ("f72v3", 4), ("f72v2", 5), ("f72v1", 6), ("f73r", 7), ("f73v", 8)];
/// diagrams: page, kind of line, first word of the first label, number of labels, what they are
const DIAGRAMS: [(&str, char, &str, usize, &str); 5] = [("f67r1", 'R', "otaldy", 12, "f67r1, 12 spokes"), ("f67r2", 'L', "ykshy", 12, "f67r2, 12 outside"), ("f67r2", 'L', "qotoear", 12, "f67r2, 12 moons"),
    ("f67v1", 'L', "damamm", 12, "f67v1, 12 round the sun"), ("f69v", 'R', "okeey", 28, "f69v, 28 spokes")];
#[derive(Clone, Copy, PartialEq)] enum Way { AnyFull, AnyCons, LabelFull, LabelShort, Two }
const WAYS: [(Way, &str); 5] = [(Way::AnyFull, "any word, in full"), (Way::AnyCons, "any word, consonants"), (Way::LabelFull, "a label, in full"), (Way::LabelShort, "a label, cut short"), (Way::Two, "2 letters/word, ring start")];

struct Signs { id: HashMap<String, u16>, names: Vec<String> }
impl Signs {
    fn get(&mut self, us: Vec<String>) -> Vec<u16> { us.into_iter().map(|u| { let n = self.id.len() as u16; let names = &mut self.names; *self.id.entry(u.clone()).or_insert_with(|| { names.push(u); n }) }).collect() }
}
/// one page: words as sign lists, with a flag for labels; `run` numbers the unbroken stretches of text
#[derive(Clone)] struct W { s: Vec<u16>, label: bool, run: usize }
fn spelled(n: &str, cons: bool) -> Vec<u8> { n.bytes().filter(|b| !cons || !b"aeiou".contains(b)).map(|b| b - b'a').collect() }
fn cribs(p: &[W], name: &str, way: Way) -> Vec<Pair> {
    let n = spelled(name, way == Way::AnyCons); let mut out: Vec<Pair> = Vec::new();
    if n.len() < 3 && way != Way::AnyCons { return out; }
    if way == Way::Two {
        for i in (0..p.len()).filter(|&i| i == 0 || p[i].run != p[i - 1].run) {
            let u: Vec<u16> = p[i..].iter().take_while(|w| w.run == p[i].run).flat_map(|w| w.s.iter().copied()).take(n.len()).collect();
            if u.len() == n.len() { out.push((u, n.clone())); }
        }
    } else {
        for w in p.iter().filter(|w| w.label || matches!(way, Way::AnyFull | Way::AnyCons)) {
            if way == Way::LabelShort { if w.s.len() >= 3 && w.s.len() < n.len() { out.push((w.s.clone(), n[..w.s.len()].to_vec())); } }
            else if w.s.len() == n.len() { out.push((w.s.clone(), n.clone())); }
        }
    }
    out.sort(); out.dedup(); out
}
fn page(pg: &Page, two: bool, sg: &mut Signs) -> Vec<W> {
    let suf = suffixes(); let (mut out, mut run) = (Vec::new(), 0);
    for l in &pg.lines { run += 1; for w in &l.words { match w { Some(w) => out.push(W { s: sg.get(if two { ps_units(w, &suf) } else { glyph_units(w) }), label: l.kind == 'L', run }), None => run += 1 } } }
    out
}
/// a random key: letter -> sign (glyph rule), or front and ending tables with one or two signs a letter
struct Cipher { front: Vec<u16>, back: Vec<u16>, two: bool }
impl Cipher {
    fn new(sg: &Signs, two: bool, rng: &mut Rng) -> Cipher {
        let pickf = |f: &dyn Fn(&str) -> bool| -> Vec<u16> { (0..sg.names.len()).filter(|&i| f(&sg.names[i])).map(|i| i as u16).collect() };
        let (mut front, mut back) = (pickf(&|u| !two || u.ends_with('-')), pickf(&|u| u.starts_with('-')));
        rng.shuffle(&mut front); rng.shuffle(&mut back); Cipher { front, back, two }
    }
    fn write(&self, n: &[u8], rng: &mut Rng) -> Vec<u16> {
        n.iter().enumerate().map(|(i, &l)| { let t = if self.two && i % 2 == 1 { &self.back } else { &self.front }; let k = l as usize + 26 * (self.two as usize & rng.below(2)); t[if k < t.len() { k } else { l as usize % t.len() }] }).collect()
    }
}
fn plant(ps: &[Vec<W>], names: &[&str], way: Way, sg: &Signs, share: f64, rng: &mut Rng) -> Vec<Vec<W>> {
    let c = Cipher::new(sg, way == Way::Two, rng);
    ps.iter().zip(ZODIAC).map(|(p, z)| { let mut p = p.clone(); if rng.unit() >= share { return p; }
        let n = spelled(names[z.1], way == Way::AnyCons); let mut e = c.write(&n, rng);
        if way == Way::Two { // consecutive words in place of old ones
            let k = (n.len() + 1) / 2; let i = loop { let i = rng.below(p.len() - k); if (i == 0 || p[i].run != p[i - 1].run) && p[i].run == p[i + k - 1].run { break i; } };
            for (j, x) in e.chunks(2).enumerate() { p[i + j].s = x.to_vec(); } return p;
        }
        if way == Way::LabelShort { e.truncate((4 + rng.below(3)).min(n.len() - 1).max(3)); }
        let at: Vec<usize> = (0..p.len()).filter(|&i| p[i].label || matches!(way, Way::AnyFull | Way::AnyCons)).collect();
        let i = *rng.choice(&at); p[i].s = e; p }).collect()
}
/// names dealt to pages: k = 0 the true way, else a shuffle that leaves the twins' pages with different names or not, as it falls
fn dealt(k: usize, rng: &mut Rng) -> Vec<usize> { let mut z: Vec<usize> = ZODIAC.iter().map(|x| x.1).collect(); if k > 0 { let t = z.clone(); while z == t { rng.shuffle(&mut z); } } z }
fn table(ps: &[Vec<W>], names: &[&str], way: Way) -> Vec<Vec<Vec<Pair>>> { ps.iter().map(|p| names.iter().map(|n| cribs(p, n, way)).collect()).collect() }
fn deal(tb: &[Vec<Vec<Pair>>], z: &[usize], nu: usize, rng: &mut Rng) -> (i32, Vec<u8>) { search(&tb.iter().zip(z).map(|(t, &k)| &t[k]).collect::<Vec<_>>(), nu, 2, 2500, rng) }
fn letters_of(v: &[u8]) -> String { v.iter().map(|&l| (l + b'a') as char).collect() }

fn zodiac(pages: &[Page], power: bool) {
    let mut sg = [Signs { id: HashMap::new(), names: Vec::new() }, Signs { id: HashMap::new(), names: Vec::new() }];
    let ps: Vec<Vec<Vec<W>>> = (0..2).map(|t| ZODIAC.iter().map(|z| page(pages.iter().find(|p| p.folio == z.0).unwrap(), t == 1, &mut sg[t])).collect()).collect();
    println!("12 zodiac pages, {} words, {} of them in labels", ps[0].iter().flatten().count(), ps[0].iter().flatten().filter(|w| w.label).count());
    if power {
        println!("power: share of 20 planted texts in which the true dealing beats 19 wrong ones (chance 5%); names planted on 50% / 75% / 100% of the pages");
        for li in [0, 6] { for (way, wn) in WAYS {
            let t = (way == Way::Two) as usize; let names: Vec<&str> = LISTS[li].1.split(' ').collect(); let nu = sg[t].names.len();
            print!("{:16} {wn:26}", LISTS[li].0);
            for share in [0.5, 0.75, 1.0] {
                let w = par(20, |r| { let mut rng = Rng(560 + 1000 * r as u64 + (share * 100.0) as u64);
                    let tb = table(&plant(&ps[t], &names, way, &sg[t], share, &mut rng), &names, way);
                    let real = deal(&tb, &dealt(0, &mut rng), nu, &mut rng).0;
                    (1..20).all(|k| { let z = dealt(k, &mut rng); deal(&tb, &z, nu, &mut rng).0 < real }) });
                print!("{:6.0}%", 5.0 * w.iter().filter(|x| **x).count() as f64);
            }
            println!();
        } }
        return;
    }
    println!("score of the best key, true dealing against 499 wrong ones");
    for (ln, l) in LISTS { for (way, wn) in WAYS {
        let t = (way == Way::Two) as usize; let names: Vec<&str> = l.split(' ').collect(); let nu = sg[t].names.len();
        let tb = table(&ps[t], &names, way);
        let r = par(500, |k| { let mut rng = Rng(56 + 31 * k as u64); let z = dealt(k, &mut rng); deal(&tb, &z, nu, &mut rng) });
        show(&format!("{ln:16} {wn:26}"), &r.iter().map(|x| x.0).collect::<Vec<_>>());
        if r[1..].iter().filter(|x| x.0 >= r[0].0).count() < 25 { for (i, z) in ZODIAC.iter().enumerate() {
            if let Some(b) = tb[i][z.1].iter().max_by_key(|x| page_score(std::slice::from_ref(x), &r[0].1)).filter(|x| page_score(std::slice::from_ref(x), &r[0].1) > 0) {
                println!("      {:6} {} = {} (read as {})", z.0, b.0.iter().map(|&u| sg[t].names[u as usize].as_str()).collect::<Vec<_>>().join("."), letters_of(&b.1), b.0.iter().map(|&u| match r[0].1[u as usize] { FREE => '?', l => (l + b'a') as char }).collect::<String>());
            } } }
    } }
}
fn show(name: &str, r: &[i32]) {
    let null: Vec<f64> = r[1..].iter().map(|&x| x as f64).collect(); let n = null.len() as f64; let m = null.iter().sum::<f64>() / n;
    let sd = (null.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0)).sqrt();
    println!("{name} score {:4} | wrong {m:6.1} ± {sd:4.1} | z {:+.2} p = {:.3}", r[0], (r[0] as f64 - m) / sd, (1.0 + null.iter().filter(|&&x| x >= r[0] as f64).count() as f64) / (n + 1.0));
}

/// one diagram: every label as candidate sign lists (first word, whole label run together)
fn label_words(pages: &[Page], d: &(&str, char, &str, usize, &str), sg: &mut Signs) -> Vec<Vec<Vec<u16>>> {
    let p = pages.iter().find(|p| p.folio == d.0).unwrap();
    let ls: Vec<&Line> = p.lines.iter().filter(|l| l.kind == d.1).skip_while(|l| l.words.first().cloned().flatten().as_deref() != Some(d.2)).take(d.3).collect();
    assert_eq!(ls.len(), d.3, "{}", d.4);
    ls.iter().map(|l| { let w: Vec<Vec<u16>> = l.words.iter().map_while(|w| w.as_ref()).map(|w| sg.get(glyph_units(w))).collect(); if w.is_empty() { return vec![]; } let mut v = vec![w[0].clone()]; if w.len() > 1 { v.push(w.concat()); } v }).collect()
}
/// best score over all starting points and both directions; names in the order given
fn aligned(ls: &[Vec<Vec<u16>>], names: &[Vec<u8>], nu: usize, rng: &mut Rng) -> (i32, String) {
    let n = ls.len(); let mut best = (-1, String::new());
    let tb: Vec<Vec<Vec<Pair>>> = ls.iter().map(|l| names.iter().map(|nm| l.iter().filter(|w| w.len() >= 3 && w.len() <= nm.len()).map(|w| (w.clone(), nm[..w.len()].to_vec())).collect()).collect()).collect();
    for dir in [1, n - 1] { for s in 0..n {
        let r = search(&(0..n).map(|i| &tb[i][(s + i * dir) % n]).collect::<Vec<_>>(), nu, 1, if n > 12 { 900 } else { 600 }, rng);
        if r.0 > best.0 { best = (r.0, format!("start {s}, {}", if dir == 1 { "forward" } else { "backward" })); }
    } }
    best
}
fn order(pages: &[Page], power: bool) {
    println!("{}", if power { "power: share of 20 planted diagrams in which the true order beats 19 shuffled ones; names planted on 50% / 100% of the labels" } else { "score of the best key over all starting points and directions, true order against 199 shuffled orders" });
    for d in &DIAGRAMS {
        let mut sg = Signs { id: HashMap::new(), names: Vec::new() }; let ls = label_words(pages, d, &mut sg); let (n, nu) = (d.3, sg.names.len());
        let lists: Vec<(&str, Vec<Vec<u8>>)> = if n == 28 { vec![("mansions", MANSIONS.split(' ').map(|x| spelled(x, false)).collect())] } else { LISTS.iter().map(|l| (l.0, l.1.split(' ').map(|x| spelled(x, false)).collect())).collect() };
        for (ln, names) in lists.iter().filter(|l| !power || ["signs, Latin", "months, French", "mansions"].contains(&l.0)) {
            let shuf = |k: usize, rng: &mut Rng| { let mut v = names.clone(); if k > 0 { rng.shuffle(&mut v); } v };
            if !power {
                let r = par(200, |k| { let mut rng = Rng(5600 + k as u64); let v = shuf(k, &mut rng); aligned(&ls, &v, nu, &mut rng) });
                show(&format!("{:26} {ln:16} {:20}", d.4, r[0].1), &r.iter().map(|x| x.0).collect::<Vec<_>>());
                continue;
            }
            print!("{:26} {ln:16}", d.4);
            for share in [0.5, 1.0] {
                let w = par(20, |r| { let mut rng = Rng(5650 + 100 * r as u64 + (share * 10.0) as u64);
                    // at least 26 signs, so that every letter gets its own
                    let mut all = Signs { id: HashMap::new(), names: sg.names.clone() }; while all.names.len() < 26 { all.names.push(format!("x{}", all.names.len())); }
                    let c = Cipher::new(&all, false, &mut rng); let s = rng.below(n);
                    let q: Vec<Vec<Vec<u16>>> = ls.iter().enumerate().map(|(i, l)| if rng.unit() < share { vec![c.write(&names[(s + i) % n], &mut rng)] } else { l.clone() }).collect();
                    let real = aligned(&q, names, all.names.len(), &mut rng).0;
                    (1..20).all(|k| { let v = shuf(k, &mut rng); aligned(&q, &v, all.names.len(), &mut rng).0 < real }) });
                print!("{:6.0}%", 5.0 * w.iter().filter(|x| **x).count() as f64);
            }
            println!();
        }
    }
}
fn twins(pages: &[Page]) {
    let ps: Vec<HashSet<String>> = ZODIAC.iter().map(|z| pages.iter().find(|p| p.folio == z.0).unwrap().lines.iter().flat_map(|l| l.words.iter().flatten().cloned()).collect()).collect();
    let on = counter(ps.iter().flatten());
    println!("word types on just two zodiac pages, by pair of pages (twins: the same sign)");
    let mut v = Vec::new();
    for i in 0..12 { for j in 0..i { let mut s: Vec<String> = ps[i].intersection(&ps[j]).filter(|w| on[w] == 2).cloned().collect(); s.sort();
        v.push((s.len() as f64 / (ps[i].len() * ps[j].len()) as f64 * 1e4, s, i, j)); } }
    let rest: Vec<f64> = v.iter().filter(|x| ZODIAC[x.2].1 != ZODIAC[x.3].1).map(|x| x.0).collect();
    let near: Vec<f64> = v.iter().filter(|x| x.2 - x.3 == 1 && ZODIAC[x.2].1 != ZODIAC[x.3].1).map(|x| x.0).collect();
    for x in v.iter().filter(|x| ZODIAC[x.2].1 == ZODIAC[x.3].1) {
        println!("  {} and {}: {} shared {:?}; per 10,000 type pairs {:.1}, other pairs {:.1} ({} of {} as high), neighbouring pages {:.1}", ZODIAC[x.3].0, ZODIAC[x.2].0, x.1.len(), x.1, x.0,
            rest.iter().sum::<f64>() / rest.len() as f64, rest.iter().filter(|&&y| y >= x.0).count(), rest.len(), near.iter().sum::<f64>() / near.len() as f64);
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let pages = parse_zl(&format!("{}/ZL3b-n.txt", a[1]));
    match a[2].as_str() { "twins" => twins(&pages), "power" => zodiac(&pages, true), "zodiac" => zodiac(&pages, false), "order" => order(&pages, false), "orderpower" => order(&pages, true), x => panic!("unknown mode {x}") }
}
