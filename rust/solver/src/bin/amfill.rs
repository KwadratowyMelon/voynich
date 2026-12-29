//! Round 50 (counting only): is Voynich's line-final -am a line-end mark? A filler sign (like the x of Oxford,
//! Bodleian, Digby 94, Round 49) stands where the text runs short: lines that end in it are shorter without it, and it
//! is extra to the words. An end form of a word replaces the word's usual ending and leaves the line as long as others.
//! For Voynich B and A, lines of 4+ words: the last word's ending class (-am, -y, other), the line's width without its
//! last word relative to the page's mean (full lines), the last word's length, and how often each class ends a
//! paragraph-last line (which ends early and needs no fitting). For Digby 94 the same for lines ending in a lone x.
//! ± is one standard error.
//! Usage: amfill <data_dir> <catmus.tsv>
use solver::{dec::*, setup::*, *};

fn width(l: &[String]) -> f64 { l.iter().map(|w| w.chars().count()).sum::<usize>() as f64 + l.len() as f64 - 1.0 }
fn mean(x: &[f64]) -> f64 { if x.is_empty() { f64::NAN } else { x.iter().sum::<f64>() / x.len() as f64 } }
fn se(x: &[f64]) -> f64 { let m = mean(x); (x.iter().map(|v| (v - m).powi(2)).sum::<f64>() / (x.len() as f64 - 1.0) / x.len() as f64).sqrt() }
fn class(w: &str) -> &'static str { if w.ends_with("am") { "-am" } else if w.ends_with('y') { "-y" } else { "other" } }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dt = Data::load(&a[1]);
    for lang in ['B', 'A'] {
        let lay = voy_layout(&dt.pages, lang);
        // (class, full line?, width without last word minus page mean, last word length)
        let mut rows: Vec<(&str, bool, f64, f64)> = Vec::new();
        for pg in &lay {
            let full: Vec<bool> = (0..pg.len()).map(|i| i + 1 < pg.len() && !pg[i + 1].0).collect();
            let ls: Vec<(bool, &Vec<String>)> = (0..pg.len()).filter(|&i| pg[i].1.len() >= 4).map(|i| (full[i], &pg[i].1)).collect();
            let fw: Vec<f64> = ls.iter().filter(|x| x.0).map(|x| width(&x.1[..x.1.len() - 1])).collect();
            if fw.len() < 2 { continue; }
            let m = mean(&fw);
            for (f, l) in ls { let lw = l.last().unwrap(); rows.push((class(lw), f, width(&l[..l.len() - 1]) - m, lw.chars().count() as f64)); }
        }
        let n_full = rows.iter().filter(|r| r.1).count() as f64;
        let n_end = rows.iter().filter(|r| !r.1).count() as f64;
        println!("Voynich {lang}: {} full lines, {} paragraph-last lines (4+ words)", n_full, n_end);
        for c in ["-am", "-y", "other"] {
            let f: Vec<&(&str, bool, f64, f64)> = rows.iter().filter(|r| r.0 == c && r.1).collect();
            let e = rows.iter().filter(|r| r.0 == c && !r.1).count() as f64;
            println!("  last word {c:6} share of full lines {:5.1}%  of paragraph-last lines {:5.1}% | full lines: rest of line {:+.2} ± {:.2} glyphs vs page mean, last word {:.2} glyphs",
                100.0 * f.len() as f64 / n_full, 100.0 * e / n_end, mean(&f.iter().map(|r| r.2).collect::<Vec<_>>()), se(&f.iter().map(|r| r.2).collect::<Vec<_>>()), mean(&f.iter().map(|r| r.3).collect::<Vec<_>>()));
        }
    }
    // Digby 94: lines ending in a lone x
    let txt = std::fs::read_to_string(&a[2]).unwrap();
    let ls: Vec<Vec<String>> = txt.lines().skip(1).map(|l| l.split('\t').collect::<Vec<_>>()).filter(|f| f.len() >= 11 && f[2].contains("Digby 94") && f[7] == "MainZone")
        .map(|f| f[10].split_whitespace().map(String::from).collect::<Vec<_>>()).filter(|l: &Vec<String>| l.len() >= 4).collect();
    let (xs, rest): (Vec<&Vec<String>>, Vec<&Vec<String>>) = ls.iter().partition(|l| l.last().unwrap() == "x");
    let m = mean(&rest.iter().map(|l| width(l)).collect::<Vec<_>>());
    println!("Digby 94: {} lines of 4+ words, {} end in a lone x ({:.1}%)", ls.len(), xs.len(), 100.0 * xs.len() as f64 / ls.len() as f64);
    println!("  lines with x: width without the x {:+.2} ± {:.2} letters vs the other lines' mean ({m:.1}); lines without x: {:+.2}",
        mean(&xs.iter().map(|l| width(&l[..l.len() - 1]) - m).collect::<Vec<_>>()), se(&xs.iter().map(|l| width(&l[..l.len() - 1])).collect::<Vec<_>>()), 0.0);
}
