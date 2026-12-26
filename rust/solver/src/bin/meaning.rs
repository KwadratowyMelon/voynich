//! Port of analysis/meaning.py: tests that separate meaningful text from self-citation nonsense.
//! 1. copy-from-above (interior words vs the word at the same place in the line above); 2. where pharma labels'
//! rare text occurrences fall; 3. does the same word keep its right-neighbours across distant sections?
//! Usage: meaning <data_dir>
use solver::{gen::context_consistency, *};
use std::collections::{HashMap, HashSet};

fn near(a: &str, b: &str) -> bool { a == b || (a.len().min(b.len()) >= 3 && lev(a, b) == 1) }
fn alignment(pairs: &[(Vec<String>, Vec<String>)]) -> (f64, f64, f64) {
    let (mut al, mut nal) = ((0.0, 0.0), (0.0, 0.0));
    for (up, lo) in pairs {
        if up.len() < 5 || lo.len() < 5 { continue; }
        let (u, l) = (&up[1..up.len() - 1], &lo[1..lo.len() - 1]);
        for (i, w) in l.iter().enumerate() {
            let ri = (i as f64 + 0.5) / l.len() as f64;
            let j0 = (0..u.len()).fold(0, |b, j| if ((j as f64 + 0.5) / u.len() as f64 - ri).abs() < ((b as f64 + 0.5) / u.len() as f64 - ri).abs() { j } else { b });
            for (j, x) in u.iter().enumerate() {
                let m = near(w, x) as u8 as f64;
                if j == j0 { al.0 += m; al.1 += 1.0; } else if j.abs_diff(j0) >= 2 { nal.0 += m; nal.1 += 1.0; }
            }
        }
    }
    ((al.0 / al.1) / (nal.0 / nal.1), al.0 / al.1, nal.0 / nal.1)
}
fn zip_lines(ls: &[Vec<String>]) -> Vec<(Vec<String>, Vec<String>)> { ls.windows(2).map(|p| (p[0].clone(), p[1].clone())).collect() }

fn main() {
    let d = std::env::args().nth(1).expect("usage: meaning <data_dir>");
    let mut rng = Rng(7);
    let pages = parse_zl(&format!("{d}/ZL3b-n.txt"));
    let secn = |p: &Page| -> String {
        let s = match p.v.get(&'I') { Some('H') => "herbal", Some('P') => "pharma", Some('B') => "balneo", Some('S') => "stars", Some('Z') => "zodiac",
            Some('A') => "astro", Some('C') => "cosmo", Some('T') => "text", _ => "?" };
        format!("{s}-{}", p.v.get(&'L').map_or("?".into(), |c| c.to_string()))
    };
    let mut vpairs = Vec::new();
    for p in &pages { let ls: Vec<Vec<String>> = p.lines.iter().filter(|l| l.kind == 'P').map(|l| l.words.iter().flatten().cloned().collect()).collect(); vpairs.extend(zip_lines(&ls)); }
    let (r, a, n) = alignment(&vpairs);
    println!("1. Copy-from-above: Voynich near-match with word directly above {:.2}%, with words elsewhere in that line {:.2}%  -> ratio {r:.2}", 100.0 * a, 100.0 * n);
    let rev: Vec<(Vec<String>, Vec<String>)> = vpairs.iter().map(|(u, l)| (u.iter().rev().cloned().collect(), l.clone())).collect();
    println!("   null (line above reversed): ratio {:.2}", alignment(&rev).0);
    let lat = gutenberg_words(&format!("{d}/pg218.txt")); let ger = gutenberg_words(&format!("{d}/pg2229.txt"));
    let lens: Vec<usize> = vpairs.iter().map(|x| x.1.len()).filter(|&n| n >= 3).collect();
    let l3 = [lens.clone(), lens.clone(), lens.clone()].concat();
    for (name, ws) in [("Latin", &lat), ("German", &ger)] { println!("   {name} (re-lined) ratio {:.2}", alignment(&zip_lines(&reflow(ws, &l3))).0); }
    let seed: Vec<Vec<String>> = vpairs[..3].iter().map(|x| x.0.clone()).collect();
    let sc = self_citation_gen(&seed, 30000, &lens, &mut rng);
    println!("   self-citation generator (copies from last 3 lines, no position bias) ratio {:.2}", alignment(&zip_lines(&sc)).0);

    // 2. labels
    let mut text_occ: HashMap<String, Vec<(String, String)>> = HashMap::new();
    let mut pw: HashMap<&str, HashSet<String>> = HashMap::new();
    let mut sec_order: Vec<String> = Vec::new();
    for p in &pages {
        let ws = page_words(p);
        pw.insert(&p.folio, ws.iter().cloned().collect());
        for w in ws { let s = secn(p); if !sec_order.contains(&s) { sec_order.push(s.clone()); } text_occ.entry(w).or_default().push((p.folio.clone(), s)); }
    }
    let mut tot_sec: HashMap<String, usize> = HashMap::new();
    for occ in text_occ.values() { for (_, s) in occ { *tot_sec.entry(s.clone()).or_insert(0) += 1; } }
    let t: usize = tot_sec.values().sum();
    let where_ = |words: &[String], folio: &str, hits: &mut HashMap<String, usize>| {
        for w in words { let occ: Vec<&String> = text_occ.get(w).map_or(vec![], |v| v.iter().filter(|x| x.0 != folio).map(|x| &x.1).collect()); if (1..=6).contains(&occ.len()) { for s in occ { *hits.entry(s.clone()).or_insert(0) += 1; } } }
    };
    let (mut lab_hits, mut par_hits) = (HashMap::new(), HashMap::new());
    let (mut lab_local, mut rnd_local) = ((0, 0), (0, 0));
    let folios: Vec<&str> = pages.iter().filter(|p| !pw[p.folio.as_str()].is_empty()).map(|p| p.folio.as_str()).collect();
    let labs_of = |p: &Page| -> Vec<String> { p.lines.iter().filter(|l| l.kind == 'L').flat_map(|l| l.words.iter().flatten().cloned()).collect() };
    for p in pages.iter().filter(|p| p.v.get(&'I') == Some(&'P')) {
        let (labs, pars) = (labs_of(p), page_words(p));
        where_(&labs, &p.folio, &mut lab_hits); where_(&pars, &p.folio, &mut par_hits);
        for w in &labs {
            let own = &pw[p.folio.as_str()]; let other = &pw[*rng.choice(&folios)];
            lab_local.0 += own.iter().any(|x| near(w, x)) as usize; lab_local.1 += 1;
            rnd_local.0 += other.iter().any(|x| near(w, x)) as usize; rnd_local.1 += 1;
        }
    }
    println!("\n2. Pharma-section labels (jars / plant parts): where do their rare text occurrences fall?");
    println!("   {:10}{:>9}{:>13}{:>10}", "section", "labels", "pharma text", "expected");
    let (lt, pt): (usize, usize) = (lab_hits.values().sum(), par_hits.values().sum());
    let mut ss = sec_order.clone(); ss.sort_by(|a, b| tot_sec[b].cmp(&tot_sec[a]));
    let g = |m: &HashMap<String, usize>, s: &String| *m.get(s).unwrap_or(&0) as f64;
    for s in &ss { println!("   {s:10}{:>9}{:>13}{:>10}", format!("{:.1}%", 100.0 * g(&lab_hits, s) / lt as f64), format!("{:.1}%", 100.0 * g(&par_hits, s) / pt as f64), format!("{:.1}%", 100.0 * tot_sec[s] as f64 / t as f64)); }
    println!("   labels with a near-variant in their own page text {:.1}% vs a random page {:.1}%", 100.0 * lab_local.0 as f64 / lab_local.1 as f64, 100.0 * rnd_local.0 as f64 / rnd_local.1 as f64);
    let mut conc = Vec::new();
    for p in pages.iter().filter(|p| p.v.get(&'I') == Some(&'P')) {
        for w in labs_of(p).into_iter().collect::<HashSet<_>>() {
            let hf: Vec<&String> = text_occ.get(&w).map_or(vec![], |v| v.iter().filter(|x| x.1.starts_with("herbal")).map(|x| &x.0).collect());
            if hf.len() >= 2 { conc.push(hf.iter().collect::<HashSet<_>>().len() as f64 / hf.len() as f64); }
        }
    }
    println!("   label words found >=2x on herbal pages: {}; mean distinct-pages/occurrences {:.2} (1.0 = fully scattered)", conc.len(), conc.iter().sum::<f64>() / conc.len() as f64);

    // 3. word-order consistency
    let mut grp: HashMap<String, Vec<String>> = HashMap::new();
    for p in &pages { grp.entry(secn(p)).or_default().extend(page_words(p)); }
    println!("\n3. Word-order consistency: right-neighbour profile of the same word in two sections (same word vs random other word)");
    for (a_, b_) in [("herbal-A", "pharma-A"), ("balneo-B", "stars-B"), ("herbal-B", "stars-B"), ("herbal-A", "stars-B")] {
        let (s, d, k) = context_consistency(&grp[a_], &grp[b_], 150, &mut rng);
        println!("   {a_} vs {b_}: same word r={s:.2}, different word r={d:.2}  ({k} shared words)");
    }
    let half = lat.len() / 2;
    let (s, dd, k) = context_consistency(&lat[..half], &lat[half..], 150, &mut rng);
    println!("   Latin first half vs second half: same word r={s:.2}, different word r={dd:.2}  ({k} shared words)");
    let b: Vec<String> = ["balneo-B", "stars-B", "herbal-B", "text-B"].iter().flat_map(|k| grp[*k].clone()).collect();
    let mut nxt: HashMap<char, Vec<(char, f64)>> = HashMap::new();
    for p in b.windows(2) {
        let (x, y) = (p[0].chars().last().unwrap(), p[1].chars().next().unwrap());
        let e = nxt.entry(x).or_default(); match e.iter_mut().find(|z| z.0 == y) { Some(z) => z.1 += 1.0, None => e.push((y, 1.0)) }
    }
    let mut by_first: HashMap<char, Vec<&String>> = HashMap::new();
    for w in &b { by_first.entry(w.chars().next().unwrap()).or_default().push(w); }
    let mut boundary = vec![rng.choice(&b).clone()];
    while boundary.len() < b.len() {
        let gch = match nxt.get(&boundary.last().unwrap().chars().last().unwrap()) {
            Some(c) => c[rng.pick(&c.iter().map(|z| z.1).collect::<Vec<_>>())].0, None => rng.choice(&b).chars().next().unwrap() };
        boundary.push((*rng.choice(&by_first[&gch])).clone());
    }
    let scb: Vec<String> = self_citation_gen(&seed, b.len(), &lens, &mut rng).concat();
    let vc = verbose_cipher(&lat, b.len(), &mut rng);
    for (name, ws) in [("boundary-glyph rule only (from Voynich B)", &boundary), ("self-citation generator", &scb), ("verbose cipher of Latin", &vc)] {
        let h = ws.len() / 2; let (s, dd, k) = context_consistency(&ws[..h], &ws[h..], 150, &mut rng);
        println!("   control, {name}: same word r={s:.2}, different word r={dd:.2}  ({k} shared words)");
    }
    let h = b.len() / 2; let (s, dd, k) = context_consistency(&b[..h], &b[h..], 150, &mut rng);
    println!("   Voynich B first half vs second half: same word r={s:.2}, different word r={dd:.2}  ({k} shared words)");
}
