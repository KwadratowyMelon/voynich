//! Data prep: writes the Voynich's running text (paragraph lines, one manuscript line per row, words separated by
//! spaces, unreadable words left out) as <data_dir>/A_lines.txt (Currier A) and B_lines.txt (Currier B).
//! `prep_langs` and rust/junction read these files.
//! Usage: ab_lines <data_dir>
use solver::*;

fn main() {
    let d = std::env::args().nth(1).expect("usage: ab_lines <data_dir>");
    let pages = parse_zl(&format!("{d}/ZL3b-n.txt"));
    for lang in ['A', 'B'] {
        let rows: Vec<String> = pages.iter().filter(|p| p.v.get(&'L') == Some(&lang)).flat_map(|p| &p.lines).filter(|l| l.kind == 'P')
            .map(|l| l.words.iter().flatten().cloned().collect::<Vec<_>>().join(" ")).filter(|r| !r.is_empty()).collect();
        std::fs::write(format!("{d}/{lang}_lines.txt"), rows.join("\n") + "\n").unwrap();
        println!("{lang}_lines.txt: {} lines, {} words", rows.len(), rows.iter().map(|r| r.split(' ').count()).sum::<usize>());
    }
}
