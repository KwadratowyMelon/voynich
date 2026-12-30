//! Shared Voynich analysis code (port of analysis/vms.py): RNG, transcription parsing, text loading,
//! statistics and the synthetic-text generators.
use std::collections::HashMap;
use std::hash::Hash;

// ---------------------------------------------------------------- random numbers
pub mod letters;
pub mod gen;
pub mod dec;
pub mod setup;
pub mod edges;
pub mod cb;
pub mod crib;
pub mod marg;
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 { // splitmix64
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, m: usize) -> usize { (self.next() % m as u64) as usize }
    pub fn unit(&mut self) -> f64 { ((self.next() >> 11) as f64 + 0.5) / (1u64 << 53) as f64 }
    pub fn choice<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.below(v.len())] }
    /// index drawn with probability proportional to w
    pub fn pick(&mut self, w: &[f64]) -> usize {
        let x = self.unit() * w.iter().sum::<f64>();
        let mut acc = 0.0;
        for (i, &v) in w.iter().enumerate() { acc += v; if x < acc { return i; } }
        w.iter().rposition(|&v| v > 0.0).unwrap()
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for j in (1..v.len()).rev() { let k = self.below(j + 1); v.swap(j, k); }
    }
}

// ---------------------------------------------------------------- parsing
/// one transcription line: locus position ('@' = paragraph start), type (P text, L label), words (None = unreadable)
pub struct Line { pub pos: char, pub kind: char, pub words: Vec<Option<String>> }
pub struct Page { pub folio: String, pub v: HashMap<char, char>, pub lines: Vec<Line> }

pub fn clean_eva(text: &str) -> Vec<Option<String>> {
    // inline comments and markup: <!...> removed, <-> = word break, other <...> removed
    let mut s = String::new();
    let mut rest = text;
    while let Some(i) = rest.find('<') {
        s.push_str(&rest[..i]);
        let t = &rest[i..];
        if t.starts_with("<->") && !t.starts_with("<!") { s.push('.'); rest = &t[3..]; continue; }
        match t.find('>') { Some(j) => rest = &t[j + 1..], None => { s.push_str(t); rest = ""; } }
    }
    s.push_str(rest);
    let s: String = s.chars().filter(|c| !matches!(c, '{' | '}' | '\'')).collect();
    // alternate readings [a:b:c] -> a
    let mut t = String::new();
    let mut rest = s.as_str();
    while let Some(i) = rest.find('[') {
        t.push_str(&rest[..i]);
        let u = &rest[i + 1..];
        let first_end = u.find(|c| c == ':' || c == ']');
        match (first_end, u.find(']')) {
            (Some(a), Some(b)) if u.as_bytes()[a] == b':' => { t.push_str(&u[..a]); rest = &u[b + 1..]; }
            _ => { t.push('['); rest = u; }
        }
    }
    t.push_str(rest);
    // @123; (rare glyph codes) -> ?
    let mut out_s = String::new();
    let b = t.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'@' {
            let mut j = i + 1;
            while j < b.len() && b[j].is_ascii_digit() { j += 1; }
            if j > i + 1 && j < b.len() && b[j] == b';' { out_s.push('?'); i = j + 1; continue; }
        }
        let c = t[i..].chars().next().unwrap();
        out_s.push(c); i += c.len_utf8();
    }
    out_s.split(|c| c == '.' || c == ',').filter(|w| !w.is_empty())
        .map(|w| if w.bytes().all(|c| c.is_ascii_lowercase()) { Some(w.to_string()) } else { None }).collect()
}

fn is_word(c: char) -> bool { c.is_alphanumeric() || c == '_' }

pub fn parse_zl(path: &str) -> Vec<Page> {
    let raw = std::fs::read(path).expect("read transcription");
    let text: String = raw.iter().map(|&b| b as char).collect(); // latin-1
    let mut pages: Vec<Page> = Vec::new();
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.is_empty() || line.starts_with('#') { continue; }
        if !line.starts_with("<f") { continue; }
        let body = &line[2..];
        let name_len = body.find(|c: char| !is_word(c)).unwrap_or(body.len());
        if name_len == 0 { continue; }
        let folio = format!("f{}", &body[..name_len]);
        let after = &body[name_len..];
        if let Some(r) = after.strip_prefix('>') {
            // page header: <f1r>   <! $I=H $L=A ...>
            let r2 = r.trim_start();
            if r2.len() < r.len() && r2.starts_with("<!") {
                if let Some(end) = r2.rfind('>') {
                    let vars = &r2[2..end];
                    let mut v = HashMap::new();
                    let cs: Vec<char> = vars.chars().collect();
                    for k in 0..cs.len().saturating_sub(3) {
                        if cs[k] == '$' && is_word(cs[k + 1]) && cs[k + 2] == '=' && !cs[k + 3].is_whitespace() { v.insert(cs[k + 1], cs[k + 3]); }
                    }
                    pages.push(Page { folio, v, lines: Vec::new() });
                    continue;
                }
            }
        }
        // text line: <f1r.3,@P0>  words
        if let Some(r) = after.strip_prefix('.') {
            let nd = r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len());
            if nd == 0 || !r[nd..].starts_with(',') { continue; }
            let cs: Vec<char> = r[nd + 1..].chars().collect();
            if cs.len() < 3 { continue; }
            let (pos, kind) = (cs[0], cs[1]);
            let mut k = 2;
            while k < cs.len() && is_word(cs[k]) { k += 1; }
            if k >= cs.len() || cs[k] != '>' { continue; }
            let words: String = cs[k + 1..].iter().collect();
            // Round 53 fix: <%> marks every paragraph start. '@' only marks the first line of a text block, so a paragraph
            // that starts lower down in a block (most of the stars section) used to pass for an ordinary line.
            let pos = if words.contains("<%>") { '@' } else { pos };
            if let Some(p) = pages.last_mut() { p.lines.push(Line { pos, kind, words: clean_eva(words.trim_start()) }); }
        }
    }
    pages
}

/// words of a Project Gutenberg text (between the START/END markers), lower-case, letters only
pub fn gutenberg_words(path: &str) -> Vec<String> {
    let t = String::from_utf8_lossy(&std::fs::read(path).expect("read text")).into_owned();
    let a = t.find("*** START OF").map(|a| t[a..].find('\n').map_or(t.len(), |j| a + j)).unwrap_or(0);
    let b = t.find("*** END OF").unwrap_or(t.len());
    let t = t[a..b].to_lowercase();
    t.split(|c: char| !(c.is_alphabetic() && !c.is_numeric())).filter(|w| !w.is_empty()).map(String::from).collect()
}

/// paragraph-text words of a page (unreadable words dropped)
pub fn page_words(p: &Page) -> Vec<String> {
    p.lines.iter().filter(|l| l.kind == 'P').flat_map(|l| l.words.iter().flatten().cloned()).collect()
}

// ---------------------------------------------------------------- metrics
pub fn counter<T: Hash + Eq, I: IntoIterator<Item = T>>(it: I) -> HashMap<T, usize> {
    let mut m = HashMap::new();
    for x in it { *m.entry(x).or_insert(0) += 1; }
    m
}
/// most common first; ties in order of first appearance (like Python's Counter.most_common)
pub fn most_common<T: Hash + Eq + Clone>(xs: &[T]) -> Vec<(T, usize)> {
    let mut first: HashMap<&T, (usize, usize)> = HashMap::new();
    for (i, x) in xs.iter().enumerate() { first.entry(x).or_insert((i, 0)).1 += 1; }
    let mut v: Vec<(usize, &T, usize)> = first.into_iter().map(|(x, (i, c))| (i, x, c)).collect();
    v.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    v.into_iter().map(|(_, x, c)| (x.clone(), c)).collect()
}
pub fn entropy<T>(c: &HashMap<T, usize>) -> f64 {
    let n: usize = c.values().sum();
    -c.values().filter(|&&v| v > 0).map(|&v| { let p = v as f64 / n as f64; p * p.log2() }).sum::<f64>()
}
pub fn char_entropies(words: &[String]) -> (usize, f64, f64) {
    let s: Vec<char> = words.join(" ").chars().collect();
    let uni = counter(s.iter().cloned());
    let bi = counter(s.windows(2).map(|w| (w[0], w[1])));
    let h1 = entropy(&uni);
    (uni.len(), h1, entropy(&bi) - h1)
}
pub fn zipf_slope(words: &[String]) -> f64 {
    let mut f: Vec<usize> = counter(words.iter()).into_values().collect();
    f.sort_unstable_by(|a, b| b.cmp(a)); f.truncate(1000);
    let (x, y): (Vec<f64>, Vec<f64>) = f.iter().enumerate().map(|(i, &c)| (((i + 1) as f64).ln(), (c as f64).ln())).unzip();
    let (mx, my) = (x.iter().sum::<f64>() / x.len() as f64, y.iter().sum::<f64>() / y.len() as f64);
    x.iter().zip(&y).map(|(a, b)| (a - mx) * (b - my)).sum::<f64>() / x.iter().map(|a| (a - mx).powi(2)).sum::<f64>()
}
pub fn lev(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len().abs_diff(b.len()) > 1 { return 2; }
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() { cur.push((prev[j + 1] + 1).min(cur[j] + 1).min(prev[j] + (ca != cb) as usize)); }
        prev = cur;
    }
    prev[b.len()]
}
/// share of tokens that are an exact copy / one-edit variant of one of the previous `window` tokens
pub fn near_repeat(words: &[String], window: usize) -> (f64, f64) {
    let (mut ex, mut nr) = (0, 0);
    for (i, w) in words.iter().enumerate() {
        let prev = &words[i.saturating_sub(window)..i];
        if prev.contains(w) { ex += 1; } else if w.chars().count() >= 3 && prev.iter().any(|p| lev(w, p) == 1) { nr += 1; }
    }
    (ex as f64 / words.len() as f64, nr as f64 / words.len() as f64)
}
pub fn mi<A: Hash + Eq + Clone, B: Hash + Eq + Clone>(pairs: &[(A, B)]) -> f64 {
    entropy(&counter(pairs.iter().map(|p| p.0.clone()))) + entropy(&counter(pairs.iter().map(|p| p.1.clone()))) - entropy(&counter(pairs.iter().cloned()))
}
pub fn excess_mi<T: Hash + Eq + Clone, F: Fn(&String) -> T>(words: &[String], f: F, k: usize, rng: &mut Rng) -> f64 {
    let pm = |ws: &[String]| mi(&ws.windows(2).map(|w| (f(&w[0]), f(&w[1]))).collect::<Vec<_>>());
    let real = pm(words);
    let mut s = words.to_vec();
    let base: f64 = (0..k).map(|_| { rng.shuffle(&mut s); pm(&s) }).sum::<f64>() / k as f64;
    real - base
}
/// Montemurro-Zanette style: how unevenly words spread over equal text chunks vs shuffled text (bits/token)
pub fn topic_info(words: &[String], chunks: usize, minc: usize, k: usize, rng: &mut Rng) -> f64 {
    let size = words.len() / chunks;
    let w = &words[..size * chunks];
    let ent = |ws: &[String]| {
        let mut per: HashMap<&String, Vec<usize>> = HashMap::new();
        for (i, x) in ws.iter().enumerate() { per.entry(x).or_insert_with(|| vec![0; chunks])[i / size] += 1; }
        per.into_iter().map(|(x, v)| {
            let n: usize = v.iter().sum();
            (x.clone(), -v.iter().filter(|&&c| c > 0).map(|&c| { let p = c as f64 / n as f64; p * p.log2() }).sum::<f64>())
        }).collect::<HashMap<String, f64>>()
    };
    let cnt = counter(w.iter());
    let real = ent(w);
    let mut shuf: HashMap<String, f64> = HashMap::new();
    let mut s = w.to_vec();
    for _ in 0..k { rng.shuffle(&mut s); for (x, h) in ent(&s) { *shuf.entry(x).or_insert(0.0) += h / k as f64; } }
    let tot: usize = cnt.values().sum();
    cnt.iter().filter(|(_, &c)| c >= minc).map(|(x, &c)| c as f64 / tot as f64 * (shuf[*x] - real[*x])).sum()
}
pub fn cramers_v(table: &[Vec<f64>]) -> f64 {
    let cols = table.first().map_or(0, |r| r.len());
    let rows: Vec<&Vec<f64>> = table.iter().filter(|r| r.iter().sum::<f64>() > 0.0).collect();
    let keep: Vec<usize> = (0..cols).filter(|&j| rows.iter().map(|r| r[j]).sum::<f64>() > 0.0).collect();
    let rs: Vec<f64> = rows.iter().map(|r| keep.iter().map(|&j| r[j]).sum()).collect();
    let cs: Vec<f64> = keep.iter().map(|&j| rows.iter().map(|r| r[j]).sum()).collect();
    let n: f64 = rs.iter().sum();
    let mut chi = 0.0;
    for (i, r) in rows.iter().enumerate() { for (jj, &j) in keep.iter().enumerate() { let e = rs[i] * cs[jj] / n; chi += (r[j] - e).powi(2) / e; } }
    (chi / (n * (rows.len().min(keep.len()) - 1) as f64)).sqrt()
}
/// Cramér's V between position in line (first / middle / last) and the word's first and last letter
pub fn line_effect(lines: &[Vec<String>]) -> (f64, f64) {
    let v = |f: &dyn Fn(&String) -> char| {
        let mut tab: HashMap<char, Vec<f64>> = HashMap::new();
        for ws in lines.iter().filter(|l| l.len() >= 3) {
            for (i, w) in ws.iter().enumerate() {
                tab.entry(f(w)).or_insert_with(|| vec![0.0; 3])[if i == 0 { 0 } else if i == ws.len() - 1 { 2 } else { 1 }] += 1.0;
            }
        }
        cramers_v(&tab.into_values().collect::<Vec<_>>())
    };
    (v(&|w| w.chars().next().unwrap()), v(&|w| w.chars().last().unwrap()))
}
pub fn reflow(words: &[String], lens: &[usize]) -> Vec<Vec<String>> {
    let mut out = Vec::new(); let mut i = 0;
    for &l in lens { if i >= words.len() { break; } out.push(words[i..(i + l).min(words.len())].to_vec()); i += l; }
    out
}
pub fn jsd(a: &[String], b: &[String]) -> f64 {
    let (ca, cb) = (counter(a.iter()), counter(b.iter()));
    let (na, nb) = (a.len() as f64, b.len() as f64);
    let m = |w: &String| 0.5 * (*ca.get(w).unwrap_or(&0) as f64 / na + *cb.get(w).unwrap_or(&0) as f64 / nb);
    let kl = |c: &HashMap<&String, usize>, n: f64| c.iter().map(|(w, &k)| k as f64 / n * (k as f64 / n / m(w)).log2()).sum::<f64>();
    0.5 * kl(&ca, na) + 0.5 * kl(&cb, nb)
}

// ---------------------------------------------------------------- synthetic controls
/// the 10-slot word grammar: ^(q|y|d|s|o|l|r)?(o|a)?(l|r)?(k|t|p|f|ckh|cth|cph|cfh)?(ch|sh)?(e|ee|eee)?(k|t|p|f|ckh|cth)?(o|a)?(d|l|r|s|m|n|iin|in|iiin|ir|iir)?(y|o)?$
pub const SLOTS: [&[&str]; 10] = [
    &["q", "y", "d", "s", "o", "l", "r"], &["o", "a"], &["l", "r"], &["k", "t", "p", "f", "ckh", "cth", "cph", "cfh"], &["ch", "sh"],
    &["e", "ee", "eee"], &["k", "t", "p", "f", "ckh", "cth"], &["o", "a"], &["d", "l", "r", "s", "m", "n", "iin", "in", "iiin", "ir", "iir"], &["y", "o"]];
/// full match with Python-regex backtracking order (each slot: alternatives in order, then empty)
pub fn slot_match(w: &str) -> Option<Vec<&'static str>> {
    fn go(w: &str, k: usize, acc: &mut Vec<&'static str>) -> bool {
        if k == SLOTS.len() { return w.is_empty(); }
        for &alt in SLOTS[k] {
            if let Some(r) = w.strip_prefix(alt) { acc.push(alt); if go(r, k + 1, acc) { return true; } acc.pop(); }
        }
        acc.push(""); if go(w, k + 1, acc) { return true; } acc.pop(); false
    }
    let mut acc = Vec::new();
    if go(w, 0, &mut acc) { Some(acc) } else { None }
}
/// Rugg-style table gibberish: each word built independently from per-slot choices seen in Voynich
pub fn grille_gen(vwords: &[String], n: usize, rng: &mut Rng) -> Vec<String> {
    let mut slots: Vec<Vec<(&str, f64)>> = vec![Vec::new(); 10];
    for w in vwords {
        if let Some(g) = slot_match(w) {
            for (i, x) in g.into_iter().enumerate() {
                match slots[i].iter_mut().find(|e| e.0 == x) { Some(e) => e.1 += 1.0, None => slots[i].push((x, 1.0)) }
            }
        }
    }
    let wts: Vec<Vec<f64>> = slots.iter().map(|s| s.iter().map(|e| e.1).collect()).collect();
    let mut out = Vec::new();
    while out.len() < n {
        let w: String = slots.iter().zip(&wts).map(|(s, wt)| s[rng.pick(wt)].0).collect();
        if !w.is_empty() { out.push(w); }
    }
    out
}
const SWAPS: [(&str, &str); 17] = [("k", "t"), ("t", "k"), ("p", "f"), ("ch", "sh"), ("sh", "ch"), ("o", "a"), ("a", "o"), ("ee", "e"), ("e", "ee"),
    ("aiin", "ain"), ("ain", "aiin"), ("l", "r"), ("r", "l"), ("dy", "y"), ("edy", "eedy"), ("ol", "al"), ("od", "ok")];
const MPRE: [&str; 7] = ["q", "o", "qo", "ch", "y", "d", "s"];
const MPRE_LONG_FIRST: [&str; 7] = ["qo", "ch", "q", "o", "y", "d", "s"];
pub fn mutate(w: &str, rng: &mut Rng) -> String {
    let r = rng.unit();
    if r < 0.6 {
        let opts: Vec<&(&str, &str)> = SWAPS.iter().filter(|(a, _)| w.contains(a)).collect();
        if !opts.is_empty() {
            let (a, b) = **rng.choice(&opts);
            let idx: Vec<usize> = w.match_indices(a).map(|(i, _)| i).collect();
            let j = *rng.choice(&idx);
            return format!("{}{}{}", &w[..j], b, &w[j + a.len()..]);
        }
    }
    if r < 0.8 {
        for p in MPRE_LONG_FIRST { if w.starts_with(p) && w.len() > p.len() + 1 { return w[p.len()..].to_string(); } }
        return format!("{}{}", rng.choice(&MPRE), w);
    }
    if w.len() < 7 { format!("{}{}", w, rng.choice(&["y", "dy", "ol", "ar"])) } else { w[..w.len() - 1].to_string() }
}
/// Timm & Schinner style: every new word is a copied-and-mutated word from the last few lines
pub fn self_citation_gen(seed: &[Vec<String>], n: usize, line_len: &[usize], rng: &mut Rng) -> Vec<Vec<String>> {
    let mut lines = seed.to_vec();
    let mut total: usize = lines.iter().map(|l| l.len()).sum();
    while total < n {
        let l = *rng.choice(line_len);
        let src: Vec<String> = lines[lines.len().saturating_sub(3)..].iter().flatten().cloned().collect();
        let new: Vec<String> = (0..l).map(|_| {
            let mut w = rng.choice(&src).clone();
            for _ in 0..*rng.choice(&[0, 1, 1, 2]) { w = mutate(&w, rng); }
            w
        }).collect();
        lines.push(new); total += l;
    }
    lines
}
/// Naibbe-style verbose homophonic cipher: each cipher word encodes 1-2 plaintext letters via prefix+suffix tables
pub fn verbose_cipher(plain: &[String], n: usize, rng: &mut Rng) -> Vec<String> {
    let letters: Vec<char> = plain.concat().chars().collect();
    let freq: Vec<char> = most_common(&letters).into_iter().map(|x| x.0).collect();
    const PRE: [&str; 25] = ["qo", "o", "ch", "sh", "qok", "ok", "ot", "d", "s", "y", "cth", "ckh", "qot", "l", "r", "k", "t", "p", "chk", "f", "cph", "yk", "yt", "sch", "ol"];
    const SUF: [&str; 25] = ["edy", "dy", "aiin", "ar", "ol", "y", "eey", "al", "or", "ain", "eedy", "ey", "iin", "am", "eody", "ody", "chy", "air", "es", "om", "an", "eo", "ir", "eol", "oiin"];
    const WHOLE: [&str; 25] = ["daiin", "chol", "chor", "shol", "dar", "dal", "or", "ar", "ol", "aiin", "shey", "chey", "qokain", "okaiin", "sho", "cho", "dain", "chy", "shy", "kar", "sar", "dor", "qol", "sal", "yor"];
    let homo = |t: &[&str; 25], c: char, rng: &mut Rng| {
        let k = freq.iter().position(|&x| x == c).unwrap_or(freq.len() - 1);
        t[(k + *rng.choice(&[0, 0, 0, 1, 2])) % t.len()].to_string()
    };
    let (mut out, mut i) = (Vec::new(), 0);
    while out.len() < n && i < letters.len() {
        if rng.unit() < 0.45 || i + 1 >= letters.len() { out.push(homo(&WHOLE, letters[i], rng)); i += 1; }
        else { let a = homo(&PRE, letters[i], rng); out.push(a + &homo(&SUF, letters[i + 1], rng)); i += 2; }
    }
    out
}

/// label cleaning of zodiac.py/hands.py: drop <...>, [a:b] -> a, drop {}?!*, split on . , and whitespace
pub fn clean_label(t: &str) -> Vec<String> {
    let mut s = String::new(); let mut rest = t;
    while let Some(i) = rest.find('<') { s.push_str(&rest[..i]); match rest[i..].find('>') { Some(j) => rest = &rest[i + j + 1..], None => { s.push_str(&rest[i..]); rest = ""; } } }
    s.push_str(rest);
    let mut u = String::new(); let mut rest = s.as_str();
    while let Some(i) = rest.find('[') {
        u.push_str(&rest[..i]); let r = &rest[i + 1..];
        match (r.find(|c| c == ':' || c == ']'), r.find(']')) {
            (Some(a), Some(b)) if r.as_bytes()[a] == b':' => { u.push_str(&r[..a]); rest = &r[b + 1..]; }
            _ => { u.push('['); rest = r; }
        }
    }
    u.push_str(rest);
    u.chars().filter(|c| !"{}?!*".contains(*c)).collect::<String>().split(|c: char| c == '.' || c == ',' || c.is_whitespace())
        .filter(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_lowercase())).map(String::from).collect()
}
/// label pages in file order: (folio, section $I, first word of each label line), cleaned with clean_label
pub fn label_pages(d: &str) -> Vec<(String, Option<char>, Vec<String>)> {
    let raw = std::fs::read(format!("{d}/ZL3b-n.txt")).unwrap();
    let text: String = raw.iter().map(|&b| b as char).collect();
    let (mut order, mut pages, mut info): (Vec<String>, HashMap<String, Vec<String>>, HashMap<String, char>) = (Vec::new(), HashMap::new(), HashMap::new());
    let mut cur: Option<String> = None;
    // the same pages and labels as parse_zl, but labels keep this script's cleaning (first word of each label line)
    for p in parse_zl(&format!("{d}/ZL3b-n.txt")) { if let Some(i) = p.v.get(&'I') { info.insert(p.folio.clone(), *i); } }
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if !line.starts_with("<f") { continue; }
        let close = match line.find('>') { Some(c) => c, None => continue };
        let tag = &line[1..close];
        if !tag.contains('.') { cur = Some(tag.to_string()); continue; }
        let (folio, rest) = tag.split_once('.').unwrap();
        let Some((_, kind)) = rest.split_once(',') else { continue };
        let kc: Vec<char> = kind.chars().collect();
        if cur.as_deref() != Some(folio) || kc.len() < 2 || kc[1] != 'L' { continue; }
        let ws = clean_label(&line[close + 1..]);
        if let Some(w) = ws.first() {
            if !pages.contains_key(folio) { order.push(folio.to_string()); }
            pages.entry(folio.to_string()).or_default().push(w.clone());
        }
    }
    order.into_iter().map(|p| { let i = info.get(&p).copied(); let v = pages.remove(&p).unwrap(); (p, i, v) }).collect()
}

#[cfg(test)]
mod tests {
    /// a paragraph that starts lower down in a text block counts as a paragraph start (Round 53)
    #[test]
    fn paragraph_starts() {
        let p = std::env::temp_dir().join("zl_paragraph_test.txt");
        std::fs::write(&p, "<f1r>  <! $I=S $L=B>\n<f1r.1,@P0>  <%>pol.dar\n<f1r.2,+P0>  dy<$>\n<f1r.3,+P0>  <%>tol.ar\n<f1r.4,+P0>  chol\n").unwrap();
        let pg = super::parse_zl(p.to_str().unwrap());
        assert_eq!(pg[0].lines.iter().map(|l| l.pos == '@').collect::<Vec<_>>(), [true, false, true, false]);
        assert_eq!(pg[0].lines[2].words, [Some("tol".to_string()), Some("ar".to_string())]);
    }
    use super::*;
    #[test]
    fn eva_and_slots() {
        assert_eq!(clean_eva("qo{k}eedy.<!@ x>dal<->ch[a:o]r,@123;ar.okaiin<$>"),
                   vec![Some("qokeedy".into()), Some("dal".into()), Some("char".into()), None, Some("okaiin".into())]);
        assert_eq!(slot_match("qokeedy"), Some(vec!["q", "o", "", "k", "", "ee", "", "", "d", "y"]));
        assert!(slot_match("daiin").is_some() && slot_match("xyz").is_none());
        assert_eq!(lev("daiin", "dain"), 1);
    }
}
