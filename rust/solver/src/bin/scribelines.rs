//! Round 47 (counting only): do real medieval Latin scribes treat the line end the way the Voynich scribes do
//! (Round 24: only the last word adapts to the room left, and a fixed line-end ending convention)? Compares Voynich B
//! and A with CREMMA Medieval LAT (HTR-United, CC BY 4.0): Latin manuscripts transcribed line by line with their
//! abbreviations kept. Every text goes through the same filter: lines of 4+ words whose width is at least 0.6 of
//! the page's median (drops headings, glosses and paragraph ends; for Voynich also paragraph-last lines).
//! Usage: scribelines <data_dir> <cremma_dir>   (cremma_dir holds one folder per manuscript, one .txt per page)
use solver::{dec::*, setup::*, *};
use std::collections::HashMap;

type Pages = Vec<Vec<Vec<String>>>;
type Row<'a> = (f64, &'a String, &'a String, Vec<&'a String>);
fn is_mark(c: char) -> bool { matches!(c as u32, 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F) }
/// letters as written, without combining marks and the line-break sign
fn blen(w: &str) -> usize { w.chars().filter(|&c| !is_mark(c) && c != '¬').count() }
/// a word written with an abbreviation: a combining mark, or a sign that is not a plain letter
fn abbr(w: &str) -> bool { w.chars().any(|c| is_mark(c) || !(c.is_ascii_alphabetic() || "ſæœęßÆŒ¬".contains(c))) }
fn width(l: &[String]) -> f64 { l.iter().map(|w| blen(w)).sum::<usize>() as f64 + l.len() as f64 - 1.0 }
fn mean(x: &[f64]) -> f64 { if x.is_empty() { f64::NAN } else { x.iter().sum::<f64>() / x.len() as f64 } }
fn share(ws: &[&String], f: &dyn Fn(&str) -> bool) -> f64 { 100.0 * ws.iter().filter(|w| f(w)).count() as f64 / ws.len() as f64 }
fn ending(w: &str) -> String { let c: Vec<char> = w.chars().filter(|&c| c != '¬').collect(); c[c.len().saturating_sub(2)..].iter().collect() }

fn cremma_page(path: &std::path::Path) -> Vec<Vec<String>> {
    std::fs::read_to_string(path).unwrap().lines().map(|l| {
        l.split(|c: char| c.is_whitespace() || ".:;,?!/·‧".contains(c)).filter(|w| !w.is_empty() && !w.chars().all(|c| c.is_ascii_digit() || "^&=*'+-".contains(c)))
            .map(String::from).collect::<Vec<_>>()
    }).filter(|l| !l.is_empty()).collect()
}
/// the common filter: lines of 4+ words at least 0.6 of the page's median width
fn keep(pages: Pages) -> Pages {
    pages.into_iter().map(|pg| {
        let mut w: Vec<f64> = pg.iter().map(|l| width(l)).collect();
        w.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let med = if w.is_empty() { 0.0 } else { w[w.len() / 2] };
        pg.into_iter().filter(|l| l.len() >= 4 && width(l) >= 0.6 * med).collect::<Vec<_>>()
    }).filter(|pg: &Vec<Vec<String>>| pg.len() >= 2).collect()
}
fn shuffle_pages(pages: &Pages, rng: &mut Rng) -> Pages {
    pages.iter().map(|pg| {
        let mut ws: Vec<String> = pg.concat(); rng.shuffle(&mut ws);
        let mut it = ws.into_iter();
        pg.iter().map(|l| (&mut it).take(l.len()).collect()).collect()
    }).collect()
}
fn var_within(pages: &Pages) -> f64 {
    let (mut ss, mut n) = (0.0, 0.0);
    for pg in pages { let w: Vec<f64> = pg.iter().map(|l| width(l)).collect(); let m = mean(&w); ss += w.iter().map(|x| (x - m).powi(2)).sum::<f64>(); n += w.len() as f64; }
    ss / n
}
fn jsd(a: &[String], b: &[String]) -> f64 {
    fn c(v: &[String]) -> HashMap<&str, f64> { let mut h: HashMap<&str, f64> = HashMap::new(); for x in v { *h.entry(x.as_str()).or_default() += 1.0 / v.len() as f64; } h }
    let (pa, pb) = (c(a), c(b));
    let mut d = 0.0;
    for k in pa.keys().chain(pb.keys().filter(|k| !pa.contains_key(*k))) {
        let (x, y) = (*pa.get(k).unwrap_or(&0.0), *pb.get(k).unwrap_or(&0.0)); let m = (x + y) / 2.0;
        if x > 0.0 { d += 0.5 * x * (x / m).log2(); } if y > 0.0 { d += 0.5 * y * (y / m).log2(); }
    }
    d
}
/// (JSD first-word endings vs mid-line, JSD last-word endings vs mid-line)
fn end_jsd(pages: &Pages) -> (f64, f64) {
    let (mut f, mut m, mut l) = (Vec::new(), Vec::new(), Vec::new());
    for ln in pages.iter().flatten() {
        f.push(ending(&ln[0])); l.push(ending(ln.last().unwrap()));
        for w in &ln[1..ln.len() - 1] { m.push(ending(w)); }
    }
    (jsd(&f, &m), jsd(&l, &m))
}

/// words split over the line break: how often the last word of a line joined to the first word of the next makes a
/// word the text uses elsewhere (with "¬" dropped, lower case), against joining it to the first word of a random line
/// of the same page. Pairs are consecutive lines of 2+ words; with `starts`, pairs whose second line opens a paragraph
/// are skipped. Returns (pairs, joins real %, joins null %).
fn split_rate(pages: &[Vec<(bool, Vec<String>)>], rng: &mut Rng) -> (usize, f64, f64) {
    let lc = |w: &str| w.chars().filter(|&c| c != '¬').collect::<String>().to_lowercase();
    let mut vocab: HashMap<String, usize> = HashMap::new();
    for pg in pages { for (_, l) in pg { for w in l { *vocab.entry(lc(w)).or_default() += 1; } } }
    let (mut n, mut real, mut null) = (0usize, 0usize, 0usize);
    for pg in pages {
        let ls: Vec<&(bool, Vec<String>)> = pg.iter().filter(|l| l.1.len() >= 2).collect();
        for i in 0..ls.len().saturating_sub(1) {
            if ls[i + 1].0 { continue; }
            let a = lc(ls[i].1.last().unwrap());
            n += 1;
            if vocab.contains_key(&format!("{a}{}", lc(&ls[i + 1].1[0]))) { real += 1; }
            let j = rng.below(ls.len());
            if vocab.contains_key(&format!("{a}{}", lc(&ls[j].1[0]))) { null += 1; }
        }
    }
    (n, 100.0 * real as f64 / n as f64, 100.0 * null as f64 / n as f64)
}

fn report(name: &str, pages: &Pages, rng: &mut Rng, cremma: bool) {
    let n_lines: usize = pages.iter().map(|p| p.len()).sum();
    let nulls: Vec<Pages> = (0..50).map(|_| shuffle_pages(pages, rng)).collect();
    let vn = mean(&nulls.iter().map(var_within).collect::<Vec<_>>());
    let (jf, jl) = end_jsd(pages);
    let jn: Vec<(f64, f64)> = nulls.iter().map(end_jsd).collect();
    let (jfn, jln) = (mean(&jn.iter().map(|x| x.0).collect::<Vec<_>>()), mean(&jn.iter().map(|x| x.1).collect::<Vec<_>>()));
    println!("\n== {name}: {} pages, {n_lines} lines", pages.len());
    println!("  line-width variance real / null {:.2}   ending distance from mid-line words (JSD; null): first word {jf:.3} ({jfn:.3}), last word {jl:.3} ({jln:.3})", var_within(pages) / vn);
    // thirds by the width of the words between first and last, relative to the page mean
    let mut rows: Vec<Row> = Vec::new();
    for pg in pages {
        let mw = mean(&pg.iter().map(|l| width(&l[1..l.len() - 1])).collect::<Vec<_>>());
        for l in pg { rows.push((width(&l[1..l.len() - 1]) - mw, &l[0], l.last().unwrap(), l[1..l.len() - 1].iter().collect())); }
    }
    rows.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let k = rows.len() / 3;
    let parts = [&rows[..k], &rows[k..2 * k], &rows[2 * k..]];
    let cell = |f: &dyn Fn(&[Row]) -> String| parts.iter().map(|r| f(r)).collect::<Vec<_>>().join(" / ");
    fn len<'a>(r: &[Row<'a>], which: usize) -> Vec<&'a String> {
        match which { 0 => r.iter().map(|x| x.1).collect(), 1 => r.iter().map(|x| x.2).collect(), _ => r.iter().flat_map(|x| x.3.clone()).collect() }
    }
    println!("  by room left (narrowest / middle / widest third of the words between first and last):");
    println!("    length    first {}   mid-line {}   last {}", cell(&|r| format!("{:.2}", mean(&len(r, 0).iter().map(|w| blen(w) as f64).collect::<Vec<_>>()))),
        cell(&|r| format!("{:.2}", mean(&len(r, 2).iter().map(|w| blen(w) as f64).collect::<Vec<_>>()))), cell(&|r| format!("{:.2}", mean(&len(r, 1).iter().map(|w| blen(w) as f64).collect::<Vec<_>>()))));
    if cremma {
        println!("    abbreviated  first {}   mid-line {}   last {}", cell(&|r| format!("{:.1}%", share(&len(r, 0), &abbr))), cell(&|r| format!("{:.1}%", share(&len(r, 2), &abbr))), cell(&|r| format!("{:.1}%", share(&len(r, 1), &abbr))));
        println!("    last word broken off (¬)  {}", cell(&|r| format!("{:.1}%", share(&len(r, 1), &|w| w.ends_with('¬')))));
    }
    // the endings most favoured at line end: share in last words vs mid-line words (last share >= 1%), in the emptiest third and in all lines
    for (lab, r) in [("emptiest third", parts[0]), ("all lines", &rows[..])] {
        let cnt = |ws: Vec<&String>| { let n = ws.len() as f64; let mut h: HashMap<String, f64> = HashMap::new(); for w in ws { *h.entry(ending(w)).or_default() += 100.0 / n; } h };
        let (lc, mc) = (cnt(len(r, 1)), cnt(len(r, 2)));
        let mut v: Vec<(String, f64, f64)> = lc.iter().filter(|x| *x.1 >= 1.0).map(|(e, &s)| (e.clone(), s, *mc.get(e).unwrap_or(&0.0))).collect();
        v.sort_by(|a, b| (b.1 / b.2.max(0.05)).partial_cmp(&(a.1 / a.2.max(0.05))).unwrap());
        println!("    line-end endings, {lab}: {}", v.iter().take(4).map(|(e, s, m)| format!("-{e} {s:.1}% vs {m:.1}% ({:.0}x)", s / m.max(0.05))).collect::<Vec<_>>().join(", "));
        let mut v2 = v.clone(); v2.sort_by(|a, b| (b.1 - b.2).partial_cmp(&(a.1 - a.2)).unwrap());
        println!("    line-end endings by excess, {lab}: {}", v2.iter().take(3).map(|(e, s, m)| format!("-{e} {s:.1}% vs {m:.1}% ({:+.1} points)", s - m)).collect::<Vec<_>>().join(", "));
    }
    // position profile, lines of 6+ words
    let ls: Vec<&Vec<String>> = pages.iter().flatten().filter(|l| l.len() >= 6).collect();
    let pos = |p: &dyn Fn(&Vec<String>) -> Vec<&String>| ls.iter().flat_map(|l| p(l)).collect::<Vec<&String>>();
    let sets: [(&str, Vec<&String>); 5] = [("first", pos(&|l| vec![&l[0]])), ("2nd", pos(&|l| vec![&l[1]])), ("middle", pos(&|l| l[2..l.len() - 2].iter().collect())),
        ("penult", pos(&|l| vec![&l[l.len() - 2]])), ("last", pos(&|l| vec![l.last().unwrap()]))];
    println!("  by position, {} lines of 6+ words: {}", ls.len(), sets.iter().map(|(n, ws)| if cremma { format!("{n} {:.2} / {:.1}%", mean(&ws.iter().map(|w| blen(w) as f64).collect::<Vec<_>>()), share(ws, &abbr)) }
        else { format!("{n} {:.2}", mean(&ws.iter().map(|w| blen(w) as f64).collect::<Vec<_>>())) }).collect::<Vec<_>>().join(" | "));
}

/// compact per-text numbers: (lines, width variance real/null, first word narrow->wide, last word narrow->wide,
/// abbreviated mid-line %, abbreviated last %, top line-end ending by excess (ending, last %, mid %), split joins real-null points)
fn metrics(pages: &Pages, rng: &mut Rng) -> (usize, f64, (f64, f64), (f64, f64), f64, f64, (String, f64, f64), f64) {
    let kept = keep(pages.clone());
    let n = kept.iter().map(|p| p.len()).sum::<usize>();
    let vr = var_within(&kept) / mean(&(0..20).map(|_| var_within(&shuffle_pages(&kept, rng))).collect::<Vec<_>>());
    let mut rows: Vec<(f64, usize, usize)> = Vec::new();
    let (mut mid, mut last): (Vec<&String>, Vec<&String>) = (Vec::new(), Vec::new());
    for p in &kept {
        let mw = mean(&p.iter().map(|l| width(&l[1..l.len() - 1])).collect::<Vec<_>>());
        for l in p { rows.push((width(&l[1..l.len() - 1]) - mw, blen(&l[0]), blen(l.last().unwrap()))); mid.extend(l[1..l.len() - 1].iter()); last.push(l.last().unwrap()); }
    }
    rows.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let k = rows.len() / 3;
    let m = |r: &[(f64, usize, usize)], f: &dyn Fn(&(f64, usize, usize)) -> f64| mean(&r.iter().map(f).collect::<Vec<_>>());
    let cnt = |ws: &[&String]| { let t = ws.len() as f64; let mut h: HashMap<String, f64> = HashMap::new(); for w in ws { *h.entry(ending(w)).or_default() += 100.0 / t; } h };
    let (lc, mc) = (cnt(&last), cnt(&mid));
    let top = lc.iter().map(|(e, &s)| (e.clone(), s, *mc.get(e).unwrap_or(&0.0))).max_by(|a, b| (a.1 - a.2).partial_cmp(&(b.1 - b.2)).unwrap()).unwrap_or((String::new(), 0.0, 0.0));
    let raw: Vec<Vec<(bool, Vec<String>)>> = pages.iter().map(|pg| pg.iter().map(|l| (false, l.clone())).collect()).collect();
    let (_, r, z) = split_rate(&raw, rng);
    (n, vr, (m(&rows[..k], &|x| x.1 as f64), m(&rows[2 * k..], &|x| x.1 as f64)), (m(&rows[..k], &|x| x.2 as f64), m(&rows[2 * k..], &|x| x.2 as f64)),
     share(&mid, &abbr), share(&last, &abbr), top, r - z)
}
fn metrics_row(name: &str, pages: &Pages, rng: &mut Rng, ordered: bool) {
    let (n, vr, f, l, am, al, top, sp) = metrics(pages, rng);
    println!("  {name:58} {n:6} | {vr:.2} | {:.2} -> {:.2} | {:.2} -> {:.2} | {am:4.1}% / {al:4.1}% | -{} {:.1}% vs {:.1}% ({:+.1}) | {}", f.0, f.1, l.0, l.1, top.0, top.1, top.2, top.1 - top.2, if ordered { format!("{sp:+5.1}") } else { "n/a".into() });
}
/// CATMuS rows in order: main-text default lines, tokenised as for CREMMA, grouped by manuscript (shelfmark) and cut
/// into pseudo-pages of 25 consecutive lines (the table has no page numbers). Returns (shelfmark, language, century,
/// genre, verse, pages). The rows are not in reading order within a manuscript (checked: consecutive rows do not
/// continue each other), so a pseudo-page is a random sample of one manuscript's lines and the split-word test is void.
fn catmus(path: &str) -> Vec<(String, String, String, String, String, Pages)> {
    let txt = std::fs::read_to_string(path).unwrap();
    let mut runs: Vec<(String, String, String, String, String, Vec<Vec<String>>)> = Vec::new();
    for line in txt.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 11 || f[7] != "MainZone" || !(f[8] == "DefaultLine" || f[8] == "default") { continue; }
        let ws: Vec<String> = f[10].split(|c: char| c.is_whitespace() || ".:;,?!/·‧".contains(c)).filter(|w| !w.is_empty() && !w.chars().all(|c| c.is_ascii_digit() || "^&=*'+-".contains(c))).map(String::from).collect();
        if ws.is_empty() { continue; }
        let key = format!("{}|{}", f[0], f[2]);
        match runs.last_mut() { Some(r) if r.0 == key => r.5.push(ws), _ => runs.push((key, f[3].into(), f[4].into(), f[5].into(), f[6].into(), vec![ws])) }
    }
    let mut by: Vec<(String, String, String, String, String, Pages)> = Vec::new();
    for (key, la, ce, ge, ve, ls) in runs {
        let sm = key.split_once('|').unwrap().1.to_string();
        let pages: Pages = ls.chunks(25).map(|c| c.to_vec()).collect();
        match by.iter_mut().find(|b| b.0 == sm) { Some(b) => b.5.extend(pages), None => by.push((sm, la, ce, ge, ve, pages)) }
    }
    by
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dt = Data::load(&a[1]);
    let mut ms: Vec<(String, Pages)> = Vec::new();
    let mut dirs: Vec<_> = std::fs::read_dir(&a[2]).unwrap().flatten().filter(|e| e.path().is_dir()).collect();
    dirs.sort_by_key(|e| e.file_name());
    for d in dirs {
        let mut files: Vec<_> = std::fs::read_dir(d.path()).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "txt")).collect();
        files.sort();
        ms.push((d.file_name().to_string_lossy().into_owned(), files.iter().map(|f| cremma_page(f)).collect()));
    }
    // character inventory: which signs count as abbreviations
    let mut inv: HashMap<char, usize> = HashMap::new();
    for c in ms.iter().flat_map(|m| m.1.iter().flatten().flatten()).flat_map(|w| w.chars()) { if !c.is_ascii_alphabetic() { *inv.entry(c).or_default() += 1; } }
    let mut inv: Vec<_> = inv.into_iter().collect(); inv.sort_by(|a, b| b.1.cmp(&a.1));
    println!("CREMMA signs other than a-z (count, A = counted as abbreviation): {}", inv.iter().map(|(c, n)| format!("{}{} {n}{}", if is_mark(*c) { "\u{25cc}" } else { "" }, c, if abbr(&c.to_string()) { " A" } else { "" })).collect::<Vec<_>>().join(", "));
    let full = |l: Layout| -> Pages { l.iter().map(|pg| (0..pg.len()).filter(|&i| i + 1 < pg.len() && !pg[i + 1].0).map(|i| pg[i].1.clone()).collect()).collect() };
    let c15 = ["BGO-511", "Latin8236", "LaurentianusPluteus39.34", "LaurentianusPluteus53.08", "LaurentianusPluteus53.09", "PalLat373", "SBB_PK_Hdschr25"];
    let med = ["CLM13027", "Egerton821", "H318", "Latin16195", "Phi_10a135"];
    let pick = |names: &[&str]| -> Pages { ms.iter().filter(|m| names.is_empty() || names.contains(&m.0.as_str())).flat_map(|m| m.1.clone()).collect() };
    let mut rng = Rng(47);
    report("Voynich B", &keep(full(voy_layout(&dt.pages, 'B'))), &mut rng, false);
    report("Voynich A", &keep(full(voy_layout(&dt.pages, 'A'))), &mut rng, false);
    report("CREMMA, all 21 manuscripts", &keep(pick(&[])), &mut rng, true);
    report("CREMMA, 15th century (7)", &keep(pick(&c15)), &mut rng, true);
    report("CREMMA, medical, 12th-14th c. (5)", &keep(pick(&med)), &mut rng, true);
    println!("\nper manuscript: lines | width variance real/null | first word narrow->wide | last word narrow->wide | abbreviated mid-line / last | last word broken off");
    let mut fitted: Vec<&str> = Vec::new();
    for (name, pg) in &ms {
        let pg = keep(pg.clone());
        let vr = if pg.is_empty() { f64::NAN } else { var_within(&pg) / mean(&(0..20).map(|_| var_within(&shuffle_pages(&pg, &mut rng))).collect::<Vec<_>>()) };
        if vr < 0.3 { fitted.push(name); }
        let mut rows: Vec<(f64, usize, usize, bool)> = Vec::new();
        let (mut mid, mut last) = (Vec::new(), Vec::new());
        for p in &pg {
            let mw = mean(&p.iter().map(|l| width(&l[1..l.len() - 1])).collect::<Vec<_>>());
            for l in p { rows.push((width(&l[1..l.len() - 1]) - mw, blen(&l[0]), blen(l.last().unwrap()), l.last().unwrap().ends_with('¬'))); mid.extend(l[1..l.len() - 1].iter()); last.push(l.last().unwrap()); }
        }
        if rows.len() < 30 { println!("  {name:26} {} lines (too few)", rows.len()); continue; }
        rows.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        let k = rows.len() / 3;
        let m = |r: &[(f64, usize, usize, bool)], f: &dyn Fn(&(f64, usize, usize, bool)) -> f64| mean(&r.iter().map(f).collect::<Vec<_>>());
        println!("  {name:26} {:4} | {vr:.2} | {:.2} -> {:.2} | {:.2} -> {:.2} | {:.1}% / {:.1}% | {:.1}%", rows.len(), m(&rows[..k], &|x| x.1 as f64), m(&rows[2 * k..], &|x| x.1 as f64),
            m(&rows[..k], &|x| x.2 as f64), m(&rows[2 * k..], &|x| x.2 as f64), share(&mid, &abbr), share(&last, &abbr), 100.0 * m(&rows, &|x| x.3 as u8 as f64));
    }
    println!("\nwidth-fitted manuscripts (variance ratio < 0.3, 30+ lines): {}", fitted.join(", "));
    report("CREMMA, width-fitted manuscripts only", &keep(pick(&fitted)), &mut rng, true);
    println!("\nwords split over the line break (last word + next line's first word = a word of the text; null = a random line's first word):");
    let raw = |names: &[&str]| -> Vec<Vec<(bool, Vec<String>)>> { ms.iter().filter(|m| names.is_empty() || names.contains(&m.0.as_str())).flat_map(|m| m.1.iter().map(|pg| pg.iter().map(|l| (false, l.clone())).collect())).collect() };
    for (name, pg) in [("Voynich B", voy_layout(&dt.pages, 'B')), ("Voynich A", voy_layout(&dt.pages, 'A')), ("CREMMA, all", raw(&[])), ("CREMMA, 15th century", raw(&c15)), ("CREMMA, medical", raw(&med))] {
        let (n, r, z) = split_rate(&pg, &mut rng);
        println!("  {name:24} {n:5} line pairs: joins to a word {r:5.1}%, null {z:5.1}%, excess {:+5.1} points", r - z);
    }
    for (name, _) in &ms { let (n, r, z) = split_rate(&raw(&[name.as_str()]), &mut rng); println!("    {name:26} {n:4} pairs: {r:5.1}% vs {z:5.1}%"); }
    println!("\neach manuscript with 100+ kept lines on its own:");
    for (name, pg) in &ms { let pg = keep(pg.clone()); if pg.iter().map(|p| p.len()).sum::<usize>() >= 100 { report(name, &pg, &mut rng, true); } }
    if let Some(cp) = a.get(3) {
        let cm = catmus(cp);
        println!("\n\n######## CATMuS Medieval: {} manuscripts", cm.len());
        println!("columns (CATMuS pseudo-pages are random line samples of one manuscript, so widths are compared within a manuscript and split joins are not measurable): lines kept | width variance real/null | first word narrow->wide | last word narrow->wide | abbreviated mid / last | top line-end ending by excess (last vs mid) | split joins, real minus null points");
        metrics_row("Voynich B", &full(voy_layout(&dt.pages, 'B')), &mut rng, true);
        metrics_row("Voynich A", &full(voy_layout(&dt.pages, 'A')), &mut rng, true);
        let group = |f: &dyn Fn(&(String, String, String, String, String, Pages)) -> bool| -> Pages { cm.iter().filter(|m| f(m)).flat_map(|m| m.5.clone()).collect() };
        let mut langs: Vec<String> = cm.iter().map(|m| m.1.clone()).collect(); langs.sort(); langs.dedup();
        println!("\nby language, prose:");
        for l in &langs { let g = group(&|m| &m.1 == l && m.4 == "prose"); if !g.is_empty() { metrics_row(l, &g, &mut rng, false); } }
        println!("\n15th century, prose, by language:");
        for l in &langs { let g = group(&|m| &m.1 == l && m.4 == "prose" && m.2 == "15"); if !g.is_empty() { metrics_row(&format!("{l}, 15th c."), &g, &mut rng, false); } }
        println!("\nby genre, prose:");
        let mut gens: Vec<String> = cm.iter().map(|m| m.3.clone()).collect(); gens.sort(); gens.dedup();
        for gname in &gens { let g = group(&|m| &m.3 == gname && m.4 == "prose"); if !g.is_empty() { metrics_row(gname, &g, &mut rng, false); } }
        println!("\nverse, all languages:");
        metrics_row("verse", &group(&|m| m.4 == "verse"), &mut rng, false);
        println!("\neach manuscript with 200+ kept lines (language, century, genre, verse):");
        let mut ms2: Vec<&(String, String, String, String, String, Pages)> = cm.iter().collect();
        ms2.sort_by(|x, y| (&x.1, &x.2, &x.0).cmp(&(&y.1, &y.2, &y.0)));
        for m in ms2 {
            if keep(m.5.clone()).iter().map(|p| p.len()).sum::<usize>() < 200 { continue; }
            let nm: String = format!("{} | {} {} {} {}", m.0, m.1, m.2, m.3, m.4).chars().take(58).collect();
            metrics_row(&nm, &m.5, &mut rng, false);
        }
    }
}
