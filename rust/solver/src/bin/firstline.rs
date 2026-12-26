//! Round 25: decipher with the paragraph's whole first line as its own class (Round 24 found its word forms differ
//! well beyond its first word). Same as Round 8 (linepos) except the classes: every word of a paragraph-first line
//! is 'F'; other lines keep line-first '^', line-last '$', middle 'm'. Each class gets its own key table (tagged
//! models). Known-answer tests are laid out the same way, with a different random table per class.
//! Usage: firstline <data_dir> [k/n]
use solver::{dec::*, edges::*, setup::*, *};

fn first_line_classes(ps: bool, n: usize) -> Vec<char> { if ps { vec!['F'; n] } else { line_classes(false, n) } }
fn tag(layout: &Layout) -> Pages {
    layout.iter().map(|pg| pg.iter().flat_map(|(ps, ws)| first_line_classes(*ps, ws.len()).into_iter().zip(ws).map(|(c, w)| format!("{c}|{w}"))).collect()).collect()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (part, nparts) = part_arg(a.get(2));
    let dt = Data::load(&a[1]);
    let mut rng = Rng(25);
    let (lb, la) = (voy_layout(&dt.pages, 'B'), voy_layout(&dt.pages, 'A'));
    let (tb, ta) = (tag(&lb), tag(&la));
    let (edge_lat, _) = edge_cipher_with(dt.lat2(), &lb, true, &first_line_classes, &mut rng);
    let (edge_ita, _) = edge_cipher_with(dt.ita2(), &lb, false, &first_line_classes, &mut rng);
    let neg = tag(&nonsense_layout(dt.nonsense_lines(&mut Rng(11))));
    if part == 0 {
        for (nm, tp) in [("Voynich B", &tb), ("Voynich A", &ta), ("known Latin", &edge_lat), ("nonsense", &neg)] {
            let cs: Vec<char> = tp.iter().flatten().map(|w| w.chars().next().unwrap()).collect();
            let cnt = counter(cs.iter()); let tot = cs.len() as f64;
            println!("{nm:12} words {:6}  {}", cs.len(), CLASSES.iter().map(|c| format!("{c}:{:.1}%", 100.0 * *cnt.get(c).unwrap_or(&0) as f64 / tot)).collect::<Vec<_>>().join("  "));
        }
    }
    use Model::*;
    let mut jobs: Vec<(&str, &Pages, &str, Model)> = vec![
        ("CONTROL Latin first-line glyph", &edge_lat, "Lat-1st", TagGlyph), ("CONTROL Latin first-line glyph", &edge_lat, "Lat-1st", UntagGlyph),
        ("CONTROL Italian first-line verb", &edge_ita, "Ita-70%", TagPS), ("CONTROL Italian first-line verb", &edge_ita, "Ita-70%", UntagPS),
        ("NONSENSE self-citation", &neg, "Latin", TagGlyph), ("NONSENSE self-citation", &neg, "Latin", TagPS)];
    for lm in ["Latin", "Italian", "German"] { for m in [TagGlyph, TagPS] { jobs.push(("VOYNICH B", &tb, lm, m)); } }
    for lm in ["Latin", "Italian"] { for m in [TagGlyph, TagPS] { jobs.push(("VOYNICH A", &ta, lm, m)); } }
    for (i, (name, pg, lm, m)) in jobs.iter().enumerate() {
        if i % nparts != part { continue; }
        let mut r = Rng(1000 + i as u64);
        let res = run(name, pg, lm, &dt.lms[lm], *m, 60000, 8, &mut r);
        let test: Pages = pg.iter().skip(1).step_by(2).map(|p| class_shuffle(p, &mut r)).collect();
        println!("{:28}class-preserving word-order gain {:+.3}", "", h_pages(&res.key, &res.vi, &test, *m, &dt.lms[lm]) - res.ev.h);
    }
}
