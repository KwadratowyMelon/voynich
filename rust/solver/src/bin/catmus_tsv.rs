//! Round 49 data prep: turns the CATMuS Medieval rows fetched from the Hugging Face dataset viewer API (one JSON file
//! per 100 rows, named <split>.<offset>.json) into one tab-separated table, in row order, without the image links:
//! split, row, shelfmark, language, century, genre, verse, region, line_type, script_type, text.
//! Usage: catmus_tsv <json_dir> <out.tsv>
use std::collections::BTreeMap;

#[derive(Debug)]
enum J { Null, B(bool), N(f64), S(String), A(Vec<J>), O(BTreeMap<String, J>) }
struct P<'a> { s: &'a [u8], i: usize }
impl P<'_> {
    fn ws(&mut self) { while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() { self.i += 1; } }
    fn hex4(&mut self) -> u32 { let h = std::str::from_utf8(&self.s[self.i..self.i + 4]).unwrap(); self.i += 4; u32::from_str_radix(h, 16).unwrap() }
    fn string(&mut self) -> String {
        self.i += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let c = self.s[self.i]; self.i += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let e = self.s[self.i]; self.i += 1;
                    match e {
                        b'n' => out.push(b'\n'), b't' => out.push(b'\t'), b'r' => out.push(b'\r'), b'b' => out.push(8), b'f' => out.push(12),
                        b'u' => {
                            let mut u = self.hex4();
                            if (0xD800..0xDC00).contains(&u) && self.s.get(self.i) == Some(&b'\\') && self.s.get(self.i + 1) == Some(&b'u') {
                                self.i += 2; let lo = self.hex4(); u = 0x10000 + ((u - 0xD800) << 10) + (lo.wrapping_sub(0xDC00) & 0x3FF);
                            }
                            let ch = char::from_u32(u).unwrap_or('\u{FFFD}');
                            let mut b = [0u8; 4]; out.extend_from_slice(ch.encode_utf8(&mut b).as_bytes());
                        }
                        x => out.push(x),
                    }
                }
                x => out.push(x),
            }
        }
        String::from_utf8_lossy(&out).into_owned()
    }
    fn value(&mut self) -> J {
        self.ws();
        match self.s[self.i] {
            b'{' => { self.i += 1; let mut m = BTreeMap::new();
                loop { self.ws(); if self.s[self.i] == b'}' { self.i += 1; break; }
                    let k = self.string(); self.ws(); self.i += 1; let v = self.value(); m.insert(k, v); self.ws();
                    if self.s[self.i] == b',' { self.i += 1; } }
                J::O(m) }
            b'[' => { self.i += 1; let mut v = Vec::new();
                loop { self.ws(); if self.s[self.i] == b']' { self.i += 1; break; }
                    v.push(self.value()); self.ws(); if self.s[self.i] == b',' { self.i += 1; } }
                J::A(v) }
            b'"' => J::S(self.string()),
            b't' => { self.i += 4; J::B(true) } b'f' => { self.i += 5; J::B(false) } b'n' => { self.i += 4; J::Null }
            _ => { let st = self.i; while self.i < self.s.len() && b"+-0123456789.eE".contains(&self.s[self.i]) { self.i += 1; }
                J::N(std::str::from_utf8(&self.s[st..self.i]).unwrap().parse().unwrap()) }
        }
    }
}
fn get<'a>(o: &'a J, k: &str) -> Option<&'a J> { if let J::O(m) = o { m.get(k) } else { None } }
fn txt(o: &J, k: &str) -> String {
    match get(o, k) { Some(J::S(s)) => s.replace(['\t', '\n', '\r'], " "), Some(J::N(n)) => format!("{n}"), _ => String::new() }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut files: Vec<_> = std::fs::read_dir(&a[1]).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    let mut out = String::from("split\trow\tshelfmark\tlanguage\tcentury\tgenre\tverse\tregion\tline_type\tscript_type\ttext\n");
    let mut n = 0;
    for f in &files {
        let b = std::fs::read(f).unwrap();
        let j = P { s: &b, i: 0 }.value();
        let split = f.file_name().unwrap().to_str().unwrap().split('.').next().unwrap().to_string();
        let Some(J::A(rows)) = get(&j, "rows") else { panic!("no rows in {}", f.display()) };
        for r in rows {
            let idx = match get(r, "row_idx") { Some(J::N(x)) => *x as usize, _ => 0 };
            let row = get(r, "row").unwrap();
            out += &format!("{split}\t{idx}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n", txt(row, "shelfmark"), txt(row, "language"), txt(row, "century"), txt(row, "genre"),
                txt(row, "verse"), txt(row, "region"), txt(row, "line_type"), txt(row, "script_type"), txt(row, "text"));
            n += 1;
        }
    }
    std::fs::write(&a[2], out).unwrap();
    println!("{} files, {n} rows", files.len());
}
