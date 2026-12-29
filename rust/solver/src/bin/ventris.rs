//! Round 54, the Ventris test: plant names as cribs. Ventris checked his Linear B grid by finding town names in it.
//! Here: herbal pages where two early identifiers (Theodore Petersen and Ethel Voynich, in two cases others) name the
//! same plant. If the page starts with the plant's name in a letter cipher, one key must spell many names at once.
//!
//! Key = every cipher sign stands for one letter (several signs may share a letter). A page scores (letters right) minus
//! 2 x (letters wrong) for its best name and word, never below 0. The search looks for the key with the highest total.
//! The same search is run with the names dealt out to the wrong pages: p = share of those deals that score as high.
//! Where the name is looked for: the page's first word, any word of its first line, or the start of its running text
//! (spaces ignored); as written, or bare = without the gallows letter in front. How it is spelled: in full, cut short, or
//! consonants only. Signs: EVA glyphs, or the two-letters-per-word rule (word = front part + ending).
//! Power: the names are enciphered with a random key and planted on a share of the pages; the test must notice.
//! Second set: the same test on pages with one identification only, as an independent check.
//! Twins: pages with the same plant (scabious, thistle, knotgrass, bindweed): do they share a rare word? Needs no key.
//! Usage: ventris <data_dir> [real | single | power | twins | names]
use solver::{dec::*, *};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};

/// folio and the plant's medieval Latin and Italian names (u for v, i for j and y). Identifications: the table at
/// voynich.nu/extra/herb_oldid.html (R. Zandbergen) and the notes in ZL3b-n.txt; the names are my own compilation.
const PLANTS: [(&str, &str); 41] = [
    ("f1v", "solatrum solatro morella maurella strignum uualupina"), ("f2r", "centaurea centauria cianus fiordaliso baptisecula"),
    ("f2v", "nenufar nenufaro nimphea ninfea colocasia"), ("f4r", "ipericon iperico hipericon perforata fugademonum"),
    ("f4v", "uolubilis uolubile conuoluulus scamonea uilucchio uiticella"), ("f5r", "paris herbaparis"),
    ("f6v", "ricinus ricino catapucia catapuzia palmachristi cherua mirasole"), ("f7v", "persicaria poligonia poligonum corrigiola centinodia"),
    ("f8r", "atriplex atriplice atrepice crisolocanna"), ("f9v", "uiola uiole iacea uiolatricolor herbatrinitatis mammola"),
    ("f10v", "elleborus elleboro elleborum helleborus elleborusniger"), ("f13r", "tussilago ungulacaballina farfara farfarella bechion"),
    ("f17v", "tamus tamaro brionia uitisnigra uitenera uiticella"), ("f18r", "calendula kalendula calta sponsasolis solsequium solsequia fiorrancio eliotropia"),
    ("f20v", "barbahircina barbahirci barbadibecco tragopogon"), ("f23r", "ueronica anagallis berula"),
    ("f24r", "lichnis been beenalbum nigellastrum gittaione saponaria"), ("f25r", "urtica ortica urticamortua parietaria"),
    ("f25v", "plantago plantagine piantagine arnoglossa lanceola lanceolata quinqueneruia"), ("f29r", "lappa lappamaior bardana lappola lappainuersa"),
    ("f30r", "trifolium trifoglio menianthes trifoliumaquaticum"), ("f31r", "iusquiamus iusquiamo giusquiamo cassilago simphoniaca"),
    ("f32r", "menta mentha mentastrum mentastro sisimbrium"), ("f33v", "scabiosa scabbiosa uedouina morsusdiaboli"),
    ("f34r", "scabiosa scabbiosa uedouina morsusdiaboli"), ("f35v", "quercus quercia uuaquercina robur rouere glans ghianda"),
    ("f36r", "geranium pescolumbinus acusmuscata rostrumciconie herbaroberti gratiadei"), ("f39r", "crocus croco zafferano zaffarano hermodactilus ermodattilo"),
    ("f41r", "carduus cardus cardo cardone cardobenedetto spinaalba camaleonta"), ("f43v", "bistorta poligonia poligonum serpentaria colubrina"),
    ("f44r", "elleborus elleboro ueratrum elleborusalbus elleborobianco"), ("f45v", "camedreos camedrios querculaminor querciola calamandrea"),
    ("f46r", "asclepias uincetoxicum uincitoxicum hirundinaria"), ("f49r", "scamonea uolubilis conuoluulus uiticella brionia tamus"),
    ("f49v", "lunaria lunariamaior herbalunaria"), ("f51v", "linguabouis linguabouina buglossa buglosa echion licopsis"),
    ("f53r", "enula enulacampana inula ella elenium elenio"), ("f54r", "carduus cardus cardo cardone cardobenedetto spinaalba camaleonta"),
    ("f56r", "borago borrago borragine borrana burago"), ("f65v", "camomilla camamilla camomila chamomilla antemis"),
    ("f95v2", "actea cristoforiana")];
/// second set: pages where only one of the two named a plant, or they disagree (both names are then tried)
const SINGLE: [(&str, &str); 48] = [
    ("f3r", "diptamnus dictamnus dittamo diptamo"), ("f5v", "parietaria uitriola geranium"), ("f6r", "aristologia aristolochia asclepias"),
    ("f7r", "nenufar nimphea ninfea peonia pionia"), ("f9r", "celidonia chelidonia consolidaregalis"), ("f10r", "scabiosa scabbiosa"),
    ("f11v", "cardiaca marrubium"), ("f13v", "crassula semperuiua sempreuiuo barbaiouis"), ("f14r", "sagittaria sagitta"), ("f14v", "osmunda lunaria felce filix"),
    ("f15r", "carduus cardus cardo"), ("f15v", "paris herbaparis lilium giglio"), ("f16r", "canapus canabis cannabis canapa aconitum"), ("f16v", "iringus iringo eringium"),
    ("f20r", "politricum politrico uuaursina"), ("f21r", "poligonia uerbena timum herniaria"), ("f21v", "saluia saxifraga crassula"), ("f22v", "crassula semperuiua"),
    ("f26r", "gnafalium"), ("f26v", "uerbena uerminaca senecio"), ("f27r", "asarum asaro"), ("f28r", "arum aron iarus gichero lapatium rumex"),
    ("f30v", "borago borragine miliumsolis granumsolis"), ("f31v", "spondilium brancaursina"), ("f32v", "rapunculus raperonzolo malua"),
    ("f33r", "mandragora mandragola"), ("f34v", "libanotis iringus"), ("f35r", "cardiaca satirion"), ("f36v", "canapus canabis cannabis canapa"),
    ("f37r", "ualeriana sambucus ebulus ebulo"), ("f38r", "aster asarum"), ("f38v", "cicorea lactuca lattuga cinara"), ("f39v", "primulaueris herbaparalisis primula"),
    ("f40r", "primulaueris herbaparalisis primula"), ("f40v", "carduus cardo cinara"), ("f41v", "daucus dauco capillusueneris tanacetum filix felce"),
    ("f42r", "iarus aron ranunculus"), ("f45r", "liquiritia glicirriza regolizia"), ("f46v", "borago anchusa buglossa"), ("f47v", "doronicum aconitum anchusa"),
    ("f48r", "iusquiamus iusquiamo giusquiamo"), ("f48v", "gariofilata garofanata"), ("f51r", "mandragora mandragola"), ("f52v", "acantus brancaursina"),
    ("f56v", "aristologia aristolochia"), ("f65r", "ruta filipendula geranium"), ("f90r1", "papauer papauero"), ("f95v1", "absinthium absintium assenzio artemisia")];
const TWINS: [(&str, &str, &str); 4] = [("f33v", "f34r", "scabious"), ("f41r", "f54r", "thistle"), ("f7v", "f43v", "knotgrass"), ("f4v", "f49r", "bindweed")];

type Pair = (Vec<u16>, Vec<u8>); // cipher signs, letters they must stand for
#[derive(Clone, Copy, PartialEq)] enum Scope { First, Line, Stream }
#[derive(Clone, Copy, PartialEq)] enum Spell { Full, Short, Cons }
#[derive(Clone, Copy)] struct Cell { two: bool, bare: bool, scope: Scope, spell: Spell }
/// the opening of a page as sign numbers: words of the first line, and the running text of the first paragraph
#[derive(Clone)] struct Opening { line: Vec<Vec<u16>>, stream: Vec<u16> }

fn cells() -> Vec<Cell> {
    let mut v = Vec::new();
    for bare in [false, true] { for scope in [Scope::First, Scope::Stream] { for spell in [Spell::Full, Spell::Cons] { v.push(Cell { two: false, bare, scope, spell }); } } }
    for bare in [false, true] { v.push(Cell { two: false, bare, scope: Scope::First, spell: Spell::Short }); }
    for spell in [Spell::Full, Spell::Cons] { v.push(Cell { two: false, bare: false, scope: Scope::Line, spell }); }
    for bare in [false, true] { for spell in [Spell::Full, Spell::Cons] { v.push(Cell { two: true, bare, scope: Scope::Stream, spell }); } }
    v
}
fn name(c: &Cell) -> String {
    format!("{} | {}{} | {}", if c.two { "2 letters/word" } else { "glyph = letter" }, match c.scope { Scope::First => "first word", Scope::Line => "any word, line 1", Scope::Stream => "running start" },
        if c.bare { ", bare" } else { "" }, match c.spell { Spell::Full => "in full", Spell::Short => "cut short", Spell::Cons => "consonants" })
}
fn bare(w: &str) -> String {
    for g in ["cph", "cfh", "cth", "ckh"] { if let Some(r) = w.strip_prefix(g) { return format!("ch{r}"); } }
    let r = w.strip_prefix(['p', 'f', 't', 'k']).unwrap_or(w);
    if r.is_empty() { w.into() } else { r.into() }
}
fn spelled(n: &str, s: Spell) -> Vec<u8> { n.bytes().filter(|b| s != Spell::Cons || !b"aeiou".contains(b)).map(|b| b - b'a').collect() }
fn pairs(o: &Opening, names: &str, c: &Cell) -> Vec<Pair> {
    let mut out: Vec<Pair> = Vec::new();
    for n in names.split(' ').map(|n| spelled(n, c.spell)).filter(|n| n.len() >= 3) {
        match c.scope {
            Scope::Stream => if o.stream.len() >= n.len() { out.push((o.stream[..n.len()].to_vec(), n)); },
            _ => for w in o.line.iter().take(if c.scope == Scope::First { 1 } else { usize::MAX }) {
                if c.spell == Spell::Short { if w.len() >= 3 && w.len() < n.len() { out.push((w.clone(), n[..w.len()].to_vec())); } }
                else if w.len() == n.len() { out.push((w.clone(), n.clone())); }
            },
        }
    }
    out.sort(); out.dedup(); out
}
const FREE: u8 = 255;
fn page_score(ps: &[Pair], key: &[u8]) -> i32 {
    ps.iter().map(|(u, l)| { let m = u.iter().zip(l).filter(|(u, l)| key[**u as usize] == **l).count() as i32; m - 2 * (l.len() as i32 - m) }).max().unwrap_or(0).max(0)
}
/// best key found for a dealing of names to pages: annealing whose moves change one sign or force one whole crib
fn search(ps: &[&Vec<Pair>], nu: usize, rng: &mut Rng) -> (i32, Vec<u8>) {
    let all: Vec<(usize, usize)> = ps.iter().enumerate().flat_map(|(i, p)| (0..p.len()).map(move |j| (i, j))).collect();
    if all.is_empty() { return (0, vec![FREE; nu]); }
    let (mut best, mut bk) = (0, vec![FREE; nu]);
    for _ in 0..RESTARTS {
        let mut key = vec![FREE; nu]; let mut s = 0;
        for step in 0..STEPS {
            let t = 4.0 * (0.1f64 / 4.0).powf(step as f64 / STEPS as f64);
            let (i, j) = all[rng.below(all.len())]; let (u, l) = &ps[i][j];
            let mut nk = key.clone();
            if rng.unit() < 0.5 { for (a, b) in u.iter().zip(l) { nk[*a as usize] = *b; } } else { let k = rng.below(u.len()); nk[u[k] as usize] = l[k]; }
            if nk == key { continue; }
            let n: i32 = ps.iter().map(|p| page_score(p, &nk)).sum();
            if n >= s || rng.unit() < ((n - s) as f64 / t).exp() { key = nk; s = n; if s > best { best = s; bk = key.clone(); } }
        }
    }
    (best, bk)
}
const RESTARTS: usize = 3;
const STEPS: usize = 3000;

struct Texts { op: [Vec<Option<Opening>>; 4], nu: [usize; 2], units: [Vec<String>; 2] } // op[two*2 + bare]
type Set = [(&'static str, &'static str)];
fn load(pages: &[Page], set: &Set) -> Texts {
    let suf = suffixes(); let mut t = Texts { op: Default::default(), nu: [0; 2], units: Default::default() };
    for two in 0..2 {
        let mut id: HashMap<String, u16> = HashMap::new();
        for b in 0..2 {
            for (f, _) in set {
                let p = pages.iter().find(|p| p.folio == *f).unwrap_or_else(|| panic!("no page {f}"));
                let ls: Vec<&Line> = p.lines.iter().filter(|l| l.kind == 'P').skip_while(|l| l.pos != '@').collect();
                let end = ls.iter().skip(1).position(|l| l.pos == '@').map_or(ls.len(), |k| k + 1);
                let mut un = |w: &str| -> Vec<u16> { (if two == 1 { ps_units(w, &suf) } else { glyph_units(w) }).into_iter().map(|u| { let n = id.len() as u16; let units = &mut t.units[two]; *id.entry(u.clone()).or_insert_with(|| { units.push(u); n }) }).collect() };
                let first = ls.first().and_then(|l| l.words.first().cloned().flatten());
                let o = first.map(|w0| {
                    let w0 = if b == 1 { bare(&w0) } else { w0 };
                    let mut line = vec![un(&w0)]; line.extend(ls[0].words[1..].iter().flatten().map(|w| un(w)));
                    let mut stream = un(&w0); let mut open = true;
                    for w in ls[..end].iter().flat_map(|l| l.words.iter()).skip(1) { match w { Some(w) if open => stream.extend(un(w)), _ => open = false } }
                    Opening { line, stream }
                });
                t.op[two * 2 + b].push(o);
            }
        }
        t.nu[two] = id.len();
    }
    t
}
/// table[page][names] of cribs
fn table(op: &[Option<Opening>], c: &Cell, set: &Set) -> Vec<Vec<Vec<Pair>>> {
    op.iter().flatten().map(|o| op.iter().zip(set).filter(|x| x.0.is_some()).map(|(_, p)| pairs(o, p.1, c)).collect()).collect()
}
fn deal(tb: &[Vec<Vec<Pair>>], perm: &[usize], nu: usize, rng: &mut Rng) -> (i32, Vec<u8>) { search(&tb.iter().zip(perm).map(|(t, &k)| &t[k]).collect::<Vec<_>>(), nu, rng) }
/// plant enciphered names on a share of the pages
fn plant(op: &[Option<Opening>], c: &Cell, set: &Set, nu: usize, units: &[String], share: f64, rng: &mut Rng) -> Vec<Option<Opening>> {
    // sign tables: letter -> sign (glyph rule), or front and ending tables with one or two signs a letter
    let mut front: Vec<u16> = (0..nu as u16).filter(|&u| !c.two || units[u as usize].ends_with('-')).collect(); rng.shuffle(&mut front);
    let mut back: Vec<u16> = (0..nu as u16).filter(|&u| units[u as usize].starts_with('-')).collect(); rng.shuffle(&mut back);
    let sign = |t: &[u16], l: usize, rng: &mut Rng| { let k = l + 26 * (c.two as usize & rng.below(2)); t[if k < t.len() { k } else { l % t.len() }] };
    op.iter().zip(set).map(|(o, p)| o.clone().map(|mut o| {
        if rng.unit() >= share { return o; }
        let ns: Vec<Vec<u8>> = p.1.split(' ').map(|n| spelled(n, c.spell)).filter(|n| n.len() >= 3).collect();
        let n = rng.choice(&ns).clone();
        let mut e: Vec<u16> = n.iter().enumerate().map(|(i, &l)| sign(if c.two && i % 2 == 1 { &back } else { &front }, l as usize, rng)).collect();
        match c.scope {
            Scope::Stream => { e.extend(&o.stream); o.stream = e; }
            Scope::First => { if c.spell == Spell::Short { e.truncate((4 + rng.below(3)).min(n.len() - 1)); } o.line[0] = e; }
            Scope::Line => { let k = rng.below(o.line.len()); o.line[k] = e; }
        }
        o
    })).collect()
}
/// run jobs 0..n on three threads, results in order
fn par<T: Send, F: Fn(usize) -> T + Sync>(n: usize, f: F) -> Vec<T> {
    let next = AtomicUsize::new(0); let out = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| for _ in 0..3 { s.spawn(|| loop { let i = next.fetch_add(1, Ordering::Relaxed); if i >= n { break; } let r = f(i); out.lock().unwrap().push((i, r)); }); });
    let mut v = out.into_inner().unwrap(); v.sort_by_key(|x| x.0); v.into_iter().map(|x| x.1).collect()
}
fn perm(n: usize, k: usize, rng: &mut Rng) -> Vec<usize> { let mut p: Vec<usize> = (0..n).collect(); if k > 0 { rng.shuffle(&mut p); } p }

fn main() {
    let a: Vec<String> = std::env::args().collect(); let d = &a[1]; let mode = a.get(2).map_or("all", |s| s.as_str());
    let pages = parse_zl(&format!("{d}/ZL3b-n.txt"));
    let t = load(&pages, &PLANTS);
    println!("{} pages with an agreed plant; {} have a readable first word", PLANTS.len(), t.op[0].iter().flatten().count());
    if mode == "all" || mode == "power" {
        println!("\npower: share of 20 planted texts in which the true dealing beats 19 wrong ones (chance 5%)");
        println!("{:52}{:>8}{:>8}{:>8}{:>8}", "names planted on this share of the pages:", "5%", "10%", "15%", "25%");
        for c in cells() {
            let (op, two) = (&t.op[c.two as usize * 2 + c.bare as usize], c.two as usize);
            print!("{:52}", name(&c));
            for share in [0.05, 0.1, 0.15, 0.25] {
                let w = par(20, |r| { let mut rng = Rng(77 + 1000 * r as u64 + (share * 100.0) as u64);
                    let tb = table(&plant(op, &c, &PLANTS, t.nu[two], &t.units[two], share, &mut rng), &c, &PLANTS);
                    let real = deal(&tb, &perm(tb.len(), 0, &mut rng), t.nu[two], &mut rng).0;
                    (1..20).all(|k| { let p = perm(tb.len(), k, &mut rng); deal(&tb, &p, t.nu[two], &mut rng).0 < real }) });
                print!("{:7.0}%", 5.0 * w.iter().filter(|x| **x).count() as f64);
            }
            println!();
        }
    }
    if mode == "all" || mode == "real" {
        let keys = real("agreed plants", &t, &PLANTS);
        println!("\nThe keys of the rows with p <= 0.05, unchanged, on the second set of pages:");
        let t2 = load(&pages, &SINGLE); let mut rng = Rng(4);
        for (c, k) in keys {
            let tb = table(&t2.op[c.two as usize * 2 + c.bare as usize], &c, &SINGLE);
            let key: Vec<u8> = t2.units[c.two as usize].iter().map(|u| t.units[c.two as usize].iter().position(|x| x == u).map_or(FREE, |i| k[i])).collect();
            let s = |p: &[usize]| tb.iter().zip(p).map(|(x, &j)| page_score(&x[j], &key)).sum::<i32>();
            let real = s(&perm(tb.len(), 0, &mut rng)); let null: Vec<i32> = (0..999).map(|_| s(&perm(tb.len(), 1, &mut rng))).collect();
            println!("{:52} score {real} | wrong dealings {:.1} on average, {:.0}% score as high", name(&c), null.iter().sum::<i32>() as f64 / 999.0, null.iter().filter(|&&x| x >= real).count() as f64 / 9.99);
        }
    }
    if mode == "all" || mode == "single" { real("second set: one identification, or two that disagree", &load(&pages, &SINGLE), &SINGLE); }
    if mode == "all" || mode == "twins" { twins(&pages); }
    if mode == "all" || mode == "names" { names(d); }
}
fn real(title: &str, t: &Texts, set: &Set) -> Vec<(Cell, Vec<u8>)> {
    let mut keys = Vec::new();
    println!("\nVoynich, {title} ({} pages): score of the best key, true dealing against 999 wrong ones", t.op[0].iter().flatten().count());
    for c in cells() {
        let (op, two) = (&t.op[c.two as usize * 2 + c.bare as usize], c.two as usize);
        let tb = table(op, &c, set); let n = tb.len();
        let r = par(1000, |k| { let mut rng = Rng(5 + 31 * k as u64); let p = perm(n, k, &mut rng); deal(&tb, &p, t.nu[two], &mut rng) });
        let real = r[0].0; let null: Vec<f64> = r[1..].iter().map(|x| x.0 as f64).collect();
        let m = null.iter().sum::<f64>() / 999.0; let sd = (null.iter().map(|x| (x - m).powi(2)).sum::<f64>() / 998.0).sqrt();
        let p = (1 + null.iter().filter(|&&x| x >= real as f64).count()) as f64 / 1000.0;
        // does a longer search find more? (ten more runs of the true dealing)
        let long = par(10, |k| deal(&tb, &perm(n, 0, &mut Rng(0)), t.nu[two], &mut Rng(900 + k as u64)).0).into_iter().max().unwrap();
        let key = &r[0].1; let pages: Vec<usize> = (0..n).filter(|&i| page_score(&tb[i][i], key) > 0).collect();
        println!("{:52} score {real:4} (10 more searches: {long}) on {:2} pages | wrong dealings {m:6.1} ± {sd:4.1} | z {:+.2} p = {p:.3}", name(&c), pages.len(), (real as f64 - m) / sd);
        if p <= 0.05 {
            keys.push((c, key.clone()));
            let fol: Vec<&str> = op.iter().zip(set).filter(|x| x.0.is_some()).map(|x| x.1.0).collect();
            for i in pages {
                let b = tb[i][i].iter().max_by_key(|x| page_score(std::slice::from_ref(x), key)).unwrap();
                println!("      {:6} {} = {}", fol[i], b.0.iter().map(|&u| t.units[two][u as usize].as_str()).collect::<Vec<_>>().join("."), b.1.iter().map(|&l| (l + b'a') as char).collect::<String>());
            }
        }
    }
    keys
}
/// how many of the plant names occur in the medieval books on hand (words, or two or three words run together)
fn names(d: &str) {
    let fold = |s: &str| -> String { letters(&[s.to_lowercase()]).replace('v', "u").replace(['j', 'y'], "i") };
    let mut seen: HashSet<String> = HashSet::new();
    let raw = std::fs::read(format!("{d}/catmus_lines.tsv")).unwrap();
    let mut all: HashSet<String> = PLANTS.iter().chain(&SINGLE).flat_map(|p| p.1.split(' ')).map(String::from).collect();
    let n = all.len();
    for l in String::from_utf8_lossy(&raw).lines() {
        let w: Vec<String> = l.rsplit('\t').next().unwrap().split_whitespace().map(fold).filter(|w| !w.is_empty()).collect();
        for k in 1..=3 { for x in w.windows(k) { let x = x.concat(); if all.remove(&x) { seen.insert(x); } } }
    }
    let mut seen: Vec<String> = seen.into_iter().collect(); seen.sort();
    println!("\nnames: {} of the {n} spellings occur in CATMuS's medieval books: {}", seen.len(), seen.join(" "));
}
fn twins(pages: &[Page]) {
    println!("\ntwins: words that two pages share, counting only words found on 5 or fewer herbal pages");
    let h: Vec<(&Page, HashSet<String>)> = pages.iter().filter(|p| p.v.get(&'I') == Some(&'H')).map(|p| (p, page_words(p).into_iter().collect())).filter(|x: &(&Page, HashSet<String>)| !x.1.is_empty()).collect();
    let on = counter(h.iter().flat_map(|x| x.1.iter()));
    let sh = |a: &HashSet<String>, b: &HashSet<String>| -> Vec<String> { let mut v: Vec<String> = a.intersection(b).filter(|w| on[w] <= 5).cloned().collect(); v.sort(); v };
    let lang = |p: &Page| p.v.get(&'L').copied().unwrap_or('?');
    for (a, b, n) in TWINS {
        let (x, y) = (h.iter().find(|p| p.0.folio == a).unwrap(), h.iter().find(|p| p.0.folio == b).unwrap());
        let s = sh(&x.1, &y.1); let (la, lb) = (lang(x.0), lang(y.0));
        // other pairs of the same two dialects, scaled to the same number of word types
        let size = (x.1.len() * y.1.len()) as f64; let mut c = Vec::new();
        for i in 0..h.len() { for j in 0..h.len() { if i != j && (lang(h[i].0), lang(h[j].0)) == (la, lb) { c.push(sh(&h[i].1, &h[j].1).len() as f64 * size / (h[i].1.len() * h[j].1.len()) as f64); } } }
        println!("  {n:10} {a} ({la}) and {b} ({lb}): {} shared {s:?}; other pairs {:.2} on average, {:.0}% share as many", s.len(), c.iter().sum::<f64>() / c.len() as f64, 100.0 * c.iter().filter(|&&v| v >= s.len() as f64).count() as f64 / c.len() as f64);
    }
}
