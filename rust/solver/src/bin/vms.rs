//! Port of analysis/vms.py: Voynich (ZL3b EVA) vs natural-language and synthetic controls.
//! Usage: vms <data_dir>
use solver::*;
use std::collections::HashMap;

fn main() {
    let d = std::env::args().nth(1).expect("usage: vms <data_dir>");
    let mut rng = Rng(std::env::args().nth(2).map_or(408, |s| s.parse().unwrap()));
    let pages = parse_zl(&format!("{d}/ZL3b-n.txt"));
    let para_lines: Vec<Vec<String>> = pages.iter().flat_map(|p| p.lines.iter()).filter(|l| l.kind == 'P')
        .map(|l| l.words.iter().flatten().cloned().collect()).collect();
    let v: Vec<String> = para_lines.concat();
    let line_len: Vec<usize> = para_lines.iter().map(|l| l.len()).filter(|&n| n >= 3).collect();
    let lang = |c: char| -> Vec<String> { pages.iter().filter(|p| p.v.get(&'L') == Some(&c)).flat_map(page_words).collect() };
    let (va, vb) = (lang('A'), lang('B'));
    let lat = gutenberg_words(&format!("{d}/pg218.txt"));
    let ita = gutenberg_words(&format!("{d}/pg1012.txt"));
    let ger = gutenberg_words(&format!("{d}/pg2229.txt"));
    let mut perm: Vec<char> = ('a'..='z').collect(); rng.shuffle(&mut perm);
    let n = v.len().min(lat.len()).min(ita.len()).min(ger.len());
    let types = counter(v.iter()).len();
    println!("Voynich paragraph tokens {} (A {}, B {}), types {}; lines {}; Latin {}, Italian {}, German {}; comparing first N={} tokens",
             v.len(), va.len(), vb.len(), types, para_lines.len(), lat.len(), ita.len(), ger.len(), n);

    let sc_lines = self_citation_gen(&para_lines[..3], n, &line_len, &mut rng);
    let sc: Vec<String> = sc_lines.concat();
    let subst: Vec<String> = lat[..n].iter().map(|w| w.chars().map(|c| if c.is_ascii_lowercase() { perm[(c as u8 - b'a') as usize] } else { c }).collect()).collect();
    let mut texts: Vec<(&str, Vec<String>, Option<Vec<Vec<String>>>)> = vec![
        ("Voynich (all)", v[..n].to_vec(), Some(para_lines.clone())),
        ("Voynich A", va[..n.min(va.len())].to_vec(), None),
        ("Voynich B", vb[..n.min(vb.len())].to_vec(), None),
        ("Latin (Caesar)", lat[..n].to_vec(), None),
        ("Italian (Dante)", ita[..n].to_vec(), None),
        ("German (Faust)", ger[..n].to_vec(), None),
        ("Latin substituted", subst, None),
        ("Latin verbose cipher", verbose_cipher(&lat, n, &mut rng), None),
        ("Gibberish: grille", grille_gen(&v, n, &mut rng), None),
        ("Gibberish: self-cite", sc[..n].to_vec(), Some(sc_lines.clone())),
    ];
    let mut chars: Vec<char> = v[..n].concat().chars().collect(); rng.shuffle(&mut chars);
    let mut it = chars.into_iter();
    texts.push(("Random: shuffled chars", v[..n].iter().map(|w| (0..w.len()).map(|_| it.next().unwrap()).collect()).collect(), None));

    println!("{:24}{:>5}{:>6}{:>6}{:>6}{:>6}{:>6}{:>7}{:>6}{:>6}{:>7}{:>7}{:>7}{:>7}{:>7}",
             "text", "alph", "h1", "h2", "wlen", "wl sd", "TTR", "zipf", "rep%", "near%", "bndMI", "wrdMI", "topic", "lineV1", "lineV2");
    for (name, ws, lines) in &texts {
        let nw = ws.len();
        let (a, h1, h2) = char_entropies(ws);
        let lens: Vec<f64> = ws.iter().map(|w| w.chars().count() as f64).collect();
        let mean = lens.iter().sum::<f64>() / nw as f64;
        let sd = (lens.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / nw as f64).sqrt();
        let (ex, nr) = near_repeat(ws, 10);
        let bnd = |s: &[String]| mi(&s.windows(2).map(|p| (p[0].chars().last().unwrap(), p[1].chars().next().unwrap())).collect::<Vec<_>>());
        let real = bnd(ws);
        let mut s = ws.clone();
        let base = (0..5).map(|_| { rng.shuffle(&mut s); bnd(&s) }).sum::<f64>() / 5.0;
        let wmi = excess_mi(ws, |w| w.clone(), 5, &mut rng);
        let ti = topic_info(ws, 64, 10, 10, &mut rng);
        let lv = match lines {
            Some(l) => line_effect(l),
            None => { let mut ll = line_len.clone(); rng.shuffle(&mut ll); let l3 = [ll.clone(), ll.clone(), ll].concat(); line_effect(&reflow(ws, &l3)) }
        };
        println!("{:24}{:>5}{:6.2}{:6.2}{:6.2}{:6.2}{:6.3}{:7.2}{:6.1}{:6.1}{:7.3}{:7.3}{:7.3}{:7.3}{:7.3}",
                 name, a, h1, h2, mean, sd, counter(ws.iter()).len() as f64 / nw as f64, zipf_slope(ws), 100.0 * ex, 100.0 * nr, real - base, wmi, ti, lv.0, lv.1);
    }

    let group = |w: &String| [("ckh", "K"), ("cth", "T"), ("cph", "P"), ("cfh", "F"), ("ch", "C"), ("sh", "S"), ("iiin", "M"), ("iin", "N"), ("in", "I"), ("ee", "E")]
        .iter().fold(w.clone(), |w, (a, b)| w.replace(a, b));
    let (a, h1, h2) = char_entropies(&v[..n].iter().map(group).collect::<Vec<_>>());
    println!("\nVoynich with multi-stroke glyphs merged (ch, sh, cth, iin, ee ... = 1 symbol): alphabet {a}, h1 {h1:.2}, h2 {h2:.2}");
    let vt: Vec<&String> = counter(v.iter()).into_keys().collect();
    println!("Slot-grammar coverage (one 10-slot regex): {:.1}% of Voynich tokens, {:.1}% of types",
             100.0 * v.iter().filter(|w| slot_match(w).is_some()).count() as f64 / v.len() as f64,
             100.0 * vt.iter().filter(|w| slot_match(w).is_some()).count() as f64 / vt.len() as f64);
    println!("top words: [{}]", most_common(&v)[..12].iter().map(|(w, c)| format!("('{w}', {c})")).collect::<Vec<_>>().join(", "));

    // section / language / hand structure
    let sec = |c: Option<&char>| match c { Some('H') => "herbal", Some('P') => "pharma", Some('B') => "balneo", Some('S') => "stars",
        Some('Z') => "zodiac", Some('A') => "astro", Some('C') => "cosmo", Some('T') => "text", _ => "?" };
    let mut groups: HashMap<String, Vec<String>> = HashMap::new();
    for p in &pages {
        let key = format!("{}-{}", sec(p.v.get(&'I')), p.v.get(&'L').map_or("?".into(), |c| c.to_string()));
        groups.entry(key).or_default().extend(page_words(p));
    }
    groups.retain(|_, v| v.len() >= 1500);
    let sub = |ws: &[String], k: usize, rng: &mut Rng| { let i = rng.below(ws.len() - k + 1); ws[i..i + k].to_vec() };
    println!("\nVocabulary distance between sections (Jensen-Shannon, equal 1500-token samples, mean of 30; lower = more alike)");
    let mut ks: Vec<&String> = groups.keys().collect(); ks.sort();
    println!("{}{}", " ".repeat(13), ks.iter().map(|k| format!("{k:>12}")).collect::<String>());
    for a in &ks {
        let row: String = ks.iter().map(|b| {
            let m = (0..30).map(|_| { let x = sub(&groups[*a], 1500, &mut rng); let y = sub(&groups[*b], 1500, &mut rng); jsd(&x, &y) }).sum::<f64>() / 30.0;
            format!("{m:12.3}")
        }).collect();
        println!("{a:13}{row}");
    }
    let sel = |i: char, l: char, h: Option<char>| -> Vec<String> {
        pages.iter().filter(|p| p.v.get(&'I') == Some(&i) && p.v.get(&'L') == Some(&l) && h.map_or(true, |h| p.v.get(&'H') == Some(&h))).flat_map(page_words).collect()
    };
    let (ha, pa) = (sel('H', 'A', Some('1')), sel('P', 'A', None));
    let half = ha.len() / 2;
    let k = 1200.min(pa.len()).min(half);
    let mut avg = |f: &mut dyn FnMut(&mut Rng) -> f64| (0..40).map(|_| f(&mut rng)).sum::<f64>() / 40.0;
    let d_sub = avg(&mut |r| { let x = sub(&ha, k, r); let y = sub(&pa, k, r); jsd(&x, &y) });
    let d_drift = avg(&mut |r| { let x = sub(&ha[..half], k, r); let y = sub(&ha[half..], k, r); jsd(&x, &y) });
    let d_same = avg(&mut |r| { let x = sub(&ha, k, r); let y = sub(&ha, k, r); jsd(&x, &y) });
    println!("\nSame scribe & dialect (hand 1, Currier A): herbal vs pharma JSD {d_sub:.3} | early vs late herbal {d_drift:.3} | herbal vs herbal (random) {d_same:.3}");

    let labels: Vec<String> = pages.iter().flat_map(|p| p.lines.iter()).filter(|l| l.kind == 'L').flat_map(|l| l.words.iter().flatten().cloned()).collect();
    let vs: std::collections::HashSet<&String> = v.iter().collect();
    let lc = counter(labels.iter());
    println!("Labels: {} tokens, {} types; {:.0}% of label types also occur in running text", labels.len(), lc.len(),
             100.0 * lc.keys().filter(|w| vs.contains(*w)).count() as f64 / lc.len() as f64);
    println!("          {} label types occur exactly once anywhere (unique names?)", lc.iter().filter(|(w, &c)| c == 1 && !vs.contains(*w)).count());

    let (mut first, mut other): (HashMap<char, usize>, HashMap<char, usize>) = (HashMap::new(), HashMap::new());
    for l in pages.iter().flat_map(|p| p.lines.iter()).filter(|l| l.kind == 'P') {
        if let Some(w) = l.words.iter().flatten().next() {
            *(if l.pos == '@' || l.pos == '*' { &mut first } else { &mut other }).entry(w.chars().next().unwrap()).or_insert(0) += 1;
        }
    }
    let g = |m: &HashMap<char, usize>, cs: &str| cs.chars().map(|c| *m.get(&c).unwrap_or(&0)).sum::<usize>() as f64 / m.values().sum::<usize>() as f64;
    println!("Paragraph-first lines start with a gallows glyph {:.0}% of the time; other lines {:.0}%", 100.0 * g(&first, "ptkf"), 100.0 * g(&other, "ptkf"));
    println!("  'p'/'f' as first glyph: paragraph-first lines {:.0}%, other lines {:.1}%", 100.0 * g(&first, "pf"), 100.0 * g(&other, "pf"));
}
