//! Data prep for Round 23 (port of analysis/python_legacy/prep_langs.py): turn the downloaded texts into lower-case
//! a-z word lines. Czech, Catalan, Occitan: accents dropped. Greek, Hebrew, Arabic: letters mapped one-to-one onto
//! Latin letters (Hebrew final forms merged; Arabic merges tha into ta, zha into ta', ta marbuta into ha, hamza seats
//! into their letters, so 26 classes). Writes <lang>_all.txt (natural lines) and <lang>_lines.txt (Voynich-B line
//! lengths, first 23,078 words). The downloads are untrusted data and are only read.
//! Medieval Latin (Round 36): "medlat" = the 14th-century Liber de coquina and Tractatus de modo preparandi (Gloning's
//! transcriptions of Mulon's edition, HTML pages), plus the 15th-century "Alchemical Herbal" (Ponzi's transcription)
//! when a saved copy of that page is in dl_la_ahe/; "medrec" = the two recipe texts alone. Only the Latin text is kept: the header, headings, page markers
//! <<NNN>>, bracketed apparatus notes and (for the herbal) the English translation paragraphs are dropped.
//! Usage: prep_langs <data_dir> [out_dir=data_dir]
use solver::dec::fold;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;

fn read(p: &str) -> String { String::from_utf8_lossy(&fs::read(p).expect(p)).replace("\r\n", "\n").replace('\r', "\n") }
/// lines between the Gutenberg START and END markers
fn body(p: &str) -> Vec<String> {
    let t = read(p);
    let a = t.find("*** START OF").map_or(0, |a| t[a..].find('\n').map_or(0, |j| a + j + 1));
    let b = t.find("*** END OF").unwrap_or(t.len());
    t[a..b].lines().map(String::from).collect()
}
/// cut a line into words: chars mapped to Some(letter) join, None splits
fn words(l: &str, f: impl Fn(char) -> Option<char>) -> Vec<String> {
    l.chars().map(|c| f(c).unwrap_or(' ')).collect::<String>().split(' ').filter(|w| !w.is_empty()).map(String::from).collect()
}
fn table(pairs: &[(&str, char)]) -> HashMap<char, char> { pairs.iter().flat_map(|(s, r)| s.chars().map(move |c| (c, *r))).collect() }

/// remove every span from `open` to the next `close` (inclusive)
fn cut(s: &str, open: &str, close: &str) -> String {
    let (mut out, mut r) = (String::new(), s);
    while let Some(i) = r.find(open) {
        out += &r[..i];
        match r[i..].find(close) { Some(j) => r = &r[i + j + close.len()..], None => { r = ""; } }
    }
    out + r
}
/// text of one HTML fragment: tags removed, the few entities these pages use decoded
fn untag(s: &str) -> String {
    cut(s, "<", ">").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&amp;", "&").replace("&nbsp;", " ")
}
/// Gloning's pages: the text runs from the first <hr /> after the header to the next <hr; one line per paragraph
fn gloning(p: &str) -> Vec<Vec<String>> {
    let t = read(p);
    let s = t.find("parent-fieldname-text").expect("text div");
    let a = s + t[s..].find("<hr").expect("start");
    let a = a + t[a..].find('>').unwrap() + 1;
    let b = a + t[a..].find("<hr").expect("end");
    let body = cut(&cut(&cut(&cut(&t[a..b], "<h2", "</h2>"), "<h3", "</h3>"), "<sup", "</sup>"), "[", "]");
    body.split("</p>").map(|par| cut(&untag(par), "<<", ">>")).map(|x| latin_words(&x)).collect()
}
/// the herbal page: <p> paragraphs; a paragraph is Latin when Latin function words outnumber English ones
fn herbal(p: &str) -> Vec<Vec<String>> {
    let t = read(p);
    let en = ["the", "and", "of", "it", "is", "to", "with", "this", "will", "be", "for", "a", "he", "she", "they", "his", "her"];
    let la = ["et", "est", "cum", "de", "ad", "istius", "herbe", "accipe", "super", "si", "quis", "item", "nascitur"];
    t.split("<p").skip(1).filter_map(|x| x.find("</p>").map(|j| &x[..j])).map(|x| untag(&x[x.find('>').map_or(0, |k| k + 1)..]))
        // two editorial notes in English ("[one of nine]", "[BNF Lat 17848 f17v]"); other brackets hold restored Latin, kept
        .map(|x| latin_words(&cut(&x.replace("[one of nine]", ""), "[BNF", "]"))).filter(|w| w.len() >= 4)
        .filter(|w| w.iter().map(|x| la.contains(&x.as_str()) as i32 - en.contains(&x.as_str()) as i32).sum::<i32>() > 0).collect()
}

fn latin_words(l: &str) -> Vec<String> { words(&l.to_lowercase(), |c| match c { 'º' => Some('o'), 'ª' => Some('a'), _ => fold(c) }) }

fn out(d: &str, o: &str, name: &str, lines: Vec<Vec<String>>) {
    let lines: Vec<Vec<String>> = lines.into_iter().filter(|l| !l.is_empty()).collect();
    fs::write(format!("{o}/{name}_all.txt"), lines.iter().map(|l| l.join(" ") + "\n").collect::<String>()).unwrap();
    let ws: Vec<&str> = lines.iter().flatten().take(23078).map(|w| w.as_str()).collect();
    let lens: Vec<usize> = read(&format!("{d}/B_lines.txt")).lines().filter(|l| !l.trim().is_empty()).map(|l| l.split_whitespace().count()).collect();
    let (mut res, mut i, mut k) = (String::new(), 0, 0);
    while i < ws.len() {
        let n = lens[k % lens.len()];
        res += &(ws[i..(i + n).min(ws.len())].join(" ") + "\n"); i += n; k += 1;
    }
    fs::write(format!("{o}/{name}_lines.txt"), res).unwrap();
    let n: usize = lines.iter().map(|l| l.len()).sum();
    let types: HashSet<&String> = lines.iter().flatten().collect();
    let letters: BTreeSet<char> = ws.iter().flat_map(|w| w.chars()).collect();
    println!("{name:8} {n:7} words, {:6} types, letters {}", types.len(), letters.iter().collect::<String>());
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = a[1].as_str();
    let o = a.get(2).map_or(d, |s| s.as_str());
    let lat = |files: &[&str]| files.iter().flat_map(|f| body(&format!("{d}/{f}"))).map(|l| latin_words(&l)).collect::<Vec<_>>();
    out(d, o, "czech", lat(&["dl_cs_34225/pg34225.txt", "dl_cs_13083/pg13083.txt"]));
    out(d, o, "catalan", lat(&["dl_ca_75409/pg75409.txt"]));
    let mut ml = gloning(&format!("{d}/dl_la_liber/mul2-lib.htm"));
    ml.extend(gloning(&format!("{d}/dl_la_tract/mul1-tra.htm")));
    out(d, o, "medrec", ml.clone()); // the two recipe texts alone
    let ahe: Vec<String> = fs::read_dir(format!("{d}/dl_la_ahe")).map(|r| r.filter_map(|e| e.ok()).map(|e| e.path().to_string_lossy().into_owned())
        .filter(|f| f.ends_with(".html") || f.ends_with(".htm")).collect()).unwrap_or_default();
    for f in &ahe { let h = herbal(f); println!("herbal {f}: {} Latin paragraphs, {} words", h.len(), h.iter().map(|l| l.len()).sum::<usize>()); ml.extend(h); }
    if ahe.is_empty() { println!("herbal: no saved page in dl_la_ahe, medlat = the two recipe texts only"); }
    out(d, o, "medlat", ml);
    // Mistral: only the Provençal cantos (the French translation follows the contents list); stanza numerals dropped
    let rh = body(&format!("{d}/dl_oc_37854/pg37854.txt"));
    let s = rh.iter().position(|l| l.trim() == "_CANT PROUMIÉ_").expect("Provençal start");
    let e = rh.iter().position(|l| l.trim().starts_with("CANT PROUMIÉ. --")).expect("contents list");
    let roman = |l: &str| { let t = l.trim(); !t.is_empty() && t.chars().all(|c| "IVXLC".contains(c)) };
    let mut oc: Vec<Vec<String>> = rh[s..e].iter().filter(|l| !roman(l)).map(|l| latin_words(l)).collect();
    oc.extend(lat(&["dl_oc_17544/pg17544.txt"]));
    out(d, o, "occitan", oc);

    let mut greek: HashMap<char, char> = "αβγδεζηθικλμνξοπρστυφχψω".chars().zip("abgdezhqiklmnxoprstufcyw".chars()).collect();
    greek.insert('ς', 's');
    let unaccent = table(&[("ά", 'α'), ("έ", 'ε'), ("ή", 'η'), ("ίϊΐ", 'ι'), ("ό", 'ο'), ("ύϋΰ", 'υ'), ("ώ", 'ω')]);
    out(d, o, "greek", body(&format!("{d}/dl_el_36248/pg36248.txt")).iter()
        .map(|l| words(&l.to_lowercase(), |c| greek.get(unaccent.get(&c).unwrap_or(&c)).copied())).collect());

    let mut heb: HashMap<char, char> = "אבגדהוזחטיכלמנסעפצקרשת".chars().zip("abgdhvzxjyklmnsopcqrwt".chars()).collect();
    heb.extend(table(&[("ך", 'k'), ("ם", 'm'), ("ן", 'n'), ("ף", 'p'), ("ץ", 'c')]));
    let hd = format!("{d}/dl_he_wlc/x");
    let mut files: Vec<String> = fs::read_dir(&hd).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|f| f.ends_with("_read.txt") && !f.starts_with("hebwlc_000")).collect();
    files.sort();
    // maqaf and paseq split words; vowel points and cantillation marks are dropped
    let hw = |l: &str| words(l, |c| if c == '\u{05be}' || c == '\u{05c0}' || c.is_whitespace() { None } else { heb.get(&c).copied().or(Some('\0')) })
        .into_iter().map(|w| w.replace('\0', "")).filter(|w| !w.is_empty()).collect::<Vec<_>>();
    out(d, o, "hebrew", files.iter().flat_map(|f| { let t = read(&format!("{hd}/{f}")); t.trim_start_matches('\u{feff}').lines().map(|l| hw(l)).collect::<Vec<_>>() }).collect());

    let ar = table(&[("اأإآء", 'a'), ("ب", 'b'), ("تث", 't'), ("ج", 'j'), ("ح", 'c'), ("خ", 'x'), ("د", 'd'), ("ذ", 'v'), ("ر", 'r'), ("ز", 'z'),
        ("س", 's'), ("ش", 'w'), ("ص", 'q'), ("ض", 'e'), ("طظ", 'u'), ("ع", 'o'), ("غ", 'g'), ("ف", 'f'), ("ق", 'p'), ("ك", 'k'), ("ل", 'l'),
        ("م", 'm'), ("ن", 'n'), ("هة", 'h'), ("وؤ", 'i'), ("يىئ", 'y')]);
    out(d, o, "arabic", read(&format!("{d}/dl_ar_tanzil/quran-simple-clean.txt")).lines().filter(|l| !l.starts_with('#'))
        .map(|l| l.split_whitespace().map(|w| w.chars().filter_map(|c| ar.get(&c)).collect::<String>()).filter(|w| !w.is_empty()).collect()).collect());
}
