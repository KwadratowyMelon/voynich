//! Shared pieces of the line-edge tests (linepos, nulls, nullsolve): known ciphers laid out in Voynich lines,
//! nonsense with its own lines, the N1/N2 null rules, and the common data built in a fixed random order.
use crate::{dec::*, setup::*, *};
use std::collections::HashMap;

pub const GLYPH26: [&str; 26] = ["ckh", "cth", "cph", "cfh", "ch", "sh", "iiin", "iin", "in", "ee", "a", "o", "d", "y", "k", "t", "p", "f", "l", "r", "s", "q", "m", "g", "x", "v"];

/// known-answer test laid out in Voynich B's own lines: middle words use the standard table, each edge class its own
/// random table. glyph: 2-5 letters per word, one glyph group per letter; else 2 letters per word, prefix + suffix
pub fn edge_cipher(plain: &[String], layout: &Layout, glyph: bool, rng: &mut Rng) -> (Pages, usize) { edge_cipher_with(plain, layout, glyph, &line_classes, rng) }
/// the same with another rule for which class each word of a line belongs to
pub fn edge_cipher_with(plain: &[String], layout: &Layout, glyph: bool, classes: &dyn Fn(bool, usize) -> Vec<char>, rng: &mut Rng) -> (Pages, usize) {
    let lt: Vec<char> = letters(plain).chars().collect();
    let fr = freq_order(&letters(plain));
    let perm = |v: &[&str], c: char, rng: &mut Rng| { let mut o = owned(v); if c != 'm' { rng.shuffle(&mut o); } o };
    let mut gt: HashMap<char, HashMap<char, String>> = HashMap::new();
    let mut vt: HashMap<char, (HashMap<char, Vec<String>>, HashMap<char, Vec<String>>)> = HashMap::new();
    for c in CLASSES {
        if glyph { gt.insert(c, fr.iter().cloned().zip(perm(&GLYPH26, c, rng)).collect()); }
        else { let p = perm(&PRE, c, rng); let s = perm(&SUFS, c, rng); vt.insert(c, (homophone_table(&fr, &p, false), homophone_table(&fr, &s, false))); }
    }
    let suf = suffixes();
    let (mut out, mut i, mut bad) = (Vec::new(), 0, 0);
    for pg in layout {
        let mut opg = Vec::new();
        for (ps, ws) in pg {
            for c in classes(*ps, ws.len()) {
                let w = if glyph {
                    let k = 2 + rng.below(4);
                    let w: String = lt[i.min(lt.len())..(i + k).min(lt.len())].iter().map(|ch| gt[&c][ch].as_str()).collect(); i += k; w
                } else {
                    let (p, s) = &vt[&c]; let (a, b) = (lt[i], lt[i + 1]); i += 2;
                    let combos: Vec<(&String, &String)> = p[&a].iter().flat_map(|x| s[&b].iter().map(move |y| (x, y)))
                        .filter(|(x, y)| ps_units(&format!("{x}{y}"), &suf) == vec![format!("{x}-"), format!("-{y}")]).collect();
                    if combos.is_empty() { bad += 1; }
                    let (x, y) = combos.first().copied().unwrap_or((&p[&a][0], &s[&b][0])); format!("{x}{y}")
                };
                if !w.is_empty() { opg.push(format!("{c}|{w}")); }
            }
        }
        out.push(opg);
        if i + 10 >= lt.len() { break; }
    }
    (out, bad)
}

/// self-citation nonsense keeps its own lines; pages are cut every ~278 words and each page starts a paragraph
pub fn nonsense_layout(lines: Vec<Vec<String>>) -> Layout {
    let (mut lay, mut cur, mut n): (Layout, Vec<(bool, Vec<String>)>, usize) = (Vec::new(), Vec::new(), 0);
    for l in lines { n += l.len(); cur.push((cur.is_empty(), l)); if n >= 278 { lay.push(std::mem::take(&mut cur)); n = 0; } }
    if !cur.is_empty() { lay.push(cur); }
    lay
}


pub const GALLOWS: [&str; 8] = ["ckh", "cth", "cph", "cfh", "k", "t", "p", "f"];
/// N1: drop a leading gallows from line-first and paragraph-first words, a final m from line-last words
pub fn rule_n1(tp: &Pages) -> Pages {
    tp.iter().map(|pg| pg.iter().map(|w| {
        let (c, mut b) = split_tag(w);
        if c == "^" || c == "F" { if let Some(g) = GALLOWS.iter().find(|g| b.starts_with(*g) && b.len() > g.len()) { b = &b[g.len()..]; } }
        if c == "$" && b.ends_with('m') && b.len() > 1 { b = &b[..b.len() - 1]; }
        b.to_string()
    }).collect()).collect()
}
/// N2: drop every line-first, paragraph-first and line-last word
pub fn rule_n2(tp: &Pages) -> Pages { tp.iter().map(|pg| pg.iter().filter(|w| split_tag(w).0 == "m").map(|w| split_tag(w).1.to_string()).collect()).collect() }
pub fn no_rule(tp: &Pages) -> Pages { tp.iter().map(|pg| pg.iter().map(|w| split_tag(w).1.to_string()).collect()).collect() }

/// known-answer test in Voynich B's own lines. glyph: glyph cipher whose edge words get a null leading gallows /
/// null final m with chance 0.6; else 2-letter verbose cipher whose edge words are all filler Voynich B words
pub fn padded_cipher(plain: &[String], layout: &Layout, glyph: bool, filler: &[String], rng: &mut Rng) -> Pages {
    let lt: Vec<char> = letters(plain).chars().collect();
    let fr = freq_order(&letters(plain));
    let gl: HashMap<char, &str> = fr.iter().cloned().zip(GLYPH26).collect();
    let (p, s) = (homophone_table(&fr, &owned(&PRE), false), homophone_table(&fr, &owned(&SUFS), false));
    let suf = suffixes();
    let (mut out, mut i) = (Vec::new(), 0);
    for pg in layout {
        let mut opg = Vec::new();
        for (ps, ws) in pg {
            for c in line_classes(*ps, ws.len()) {
                let w = if !glyph && c != 'm' { filler[rng.below(filler.len())].clone() }
                else if !glyph {
                    let (a, b) = (lt[i], lt[i + 1]); i += 2;
                    let combos: Vec<(&String, &String)> = p[&a].iter().flat_map(|x| s[&b].iter().map(move |y| (x, y)))
                        .filter(|(x, y)| ps_units(&format!("{x}{y}"), &suf) == vec![format!("{x}-"), format!("-{y}")]).collect();
                    let (x, y) = combos.first().copied().unwrap_or((&p[&a][0], &s[&b][0])); format!("{x}{y}")
                } else {
                    let k = 2 + rng.below(4);
                    let mut w: String = lt[i.min(lt.len())..(i + k).min(lt.len())].iter().map(|ch| gl[ch]).collect(); i += k;
                    if (c == '^' || c == 'F') && rng.unit() < 0.6 { w = format!("{}{w}", ["p", "f", "t", "k"][rng.below(4)]); }
                    if c == '$' && rng.unit() < 0.6 { w.push('m'); }
                    w
                };
                if !w.is_empty() { opg.push(format!("{c}|{w}")); }
            }
        }
        out.push(opg);
        if i + 10 >= lt.len() { break; }
    }
    out
}

/// everything the edge tests share, drawn in one fixed order so linepos, nulls and nullsolve see identical texts
pub struct Edge { pub lb: Layout, pub tb: Pages, pub ta: Pages, pub edge_lat: Pages, pub edge_ita: Pages, pub bad_i: usize,
                  pub neg: Pages, pub pad_lat: Pages, pub pad_ita: Pages }
impl Edge {
    pub fn new(dt: &Data) -> Edge {
        let mut rng = Rng(5);
        let mut grng = Rng(11);
        let _ = dt.nonsense_lines(&mut grng); let _ = grille_gen(&dt.blines.concat(), dt.n_tok, &mut grng); // as decipher.py drew them first
        let (lb, la) = (voy_layout(&dt.pages, 'B'), voy_layout(&dt.pages, 'A'));
        let (tb, ta) = (tag_pages(&lb), tag_pages(&la));
        let (edge_lat, _) = edge_cipher(dt.lat2(), &lb, true, &mut rng);
        let (edge_ita, bad_i) = edge_cipher(dt.ita2(), &lb, false, &mut rng);
        let neg = tag_pages(&nonsense_layout(dt.nonsense_lines(&mut grng)));
        let filler = dt.vb.concat();
        let pad_lat = padded_cipher(dt.lat2(), &lb, true, &filler, &mut rng);
        let pad_ita = padded_cipher(dt.ita2(), &lb, false, &filler, &mut rng);
        Edge { lb, tb, ta, edge_lat, edge_ita, bad_i, neg, pad_lat, pad_ita }
    }
}
