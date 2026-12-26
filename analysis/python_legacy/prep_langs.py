"""Data prep for Round 23 (not analysis): turn the downloaded texts into lower-case a-z word lines.
Czech, Catalan, Occitan: accents dropped. Greek, Hebrew, Arabic: letters mapped one-to-one onto Latin letters
(Hebrew final forms merged; Arabic merges tha into ta, zha into ta', ta marbuta into ha, hamza seats into their
letters, so 26 classes). Writes <lang>_all.txt (natural lines) and <lang>_lines.txt (Voynich-B line lengths,
first 23,078 words) into the data dir. Run with python -I; the downloads are untrusted data.
Usage: python -I prep_langs.py <data_dir>"""
import sys, os, re, unicodedata
D = sys.argv[1]

def body(path):
    t = open(path, encoding='utf-8', errors='replace').read()
    a = t.find('*** START OF'); a = t.find('\n', a) + 1 if a >= 0 else 0
    b = t.find('*** END OF'); b = b if b >= 0 else len(t)
    return t[a:b].splitlines()

def latin_words(line):
    s = ''.join(c for c in unicodedata.normalize('NFKD', line.lower()) if not unicodedata.combining(c))
    return re.findall('[a-z]+', s)

GREEK = dict(zip('αβγδεζηθικλμνξοπρστυφχψω', 'abgdezhqiklmnxoprstufcyw')); GREEK['ς'] = 's'
def greek_words(line):
    s = ''.join(c for c in unicodedata.normalize('NFD', line.lower()) if not unicodedata.combining(c))
    return [''.join(GREEK[c] for c in w) for w in re.findall('[α-ως]+', s)]

HEB = dict(zip('אבגדהוזחטיכלמנסעפצקרשת', 'abgdhvzxjyklmnsopcqrwt'))
HEB.update({'ך': 'k', 'ם': 'm', 'ן': 'n', 'ף': 'p', 'ץ': 'c'})
def hebrew_words(line):
    s = line.replace('־', ' ').replace('׀', ' ')
    s = ''.join(c for c in s if c in HEB or c.isspace())
    return [''.join(HEB[c] for c in w) for w in s.split()]

AR = {}
for letters, r in (('اأإآء', 'a'), ('ب', 'b'), ('تث', 't'), ('ج', 'j'), ('ح', 'c'), ('خ', 'x'), ('د', 'd'), ('ذ', 'v'),
                   ('ر', 'r'), ('ز', 'z'), ('س', 's'), ('ش', 'w'), ('ص', 'q'), ('ض', 'e'), ('طظ', 'u'), ('ع', 'o'),
                   ('غ', 'g'), ('ف', 'f'), ('ق', 'p'), ('ك', 'k'), ('ل', 'l'), ('م', 'm'), ('ن', 'n'), ('هة', 'h'),
                   ('وؤ', 'i'), ('يىئ', 'y')):
    for c in letters:
        AR[c] = r
def arabic_words(line):
    return [w for w in (''.join(AR.get(c, '') for c in w) for w in line.split()) if w]

def out(name, lines):
    lines = [l for l in lines if l]
    open(f'{D}/{name}_all.txt', 'w').write('\n'.join(' '.join(l) for l in lines) + '\n')
    ws = [w for l in lines for w in l][:23078]
    lens = [len(l.split()) for l in open(f'{D}/B_lines.txt') if l.strip()]
    res, i, k = [], 0, 0
    while i < len(ws):
        res.append(' '.join(ws[i:i + lens[k % len(lens)]])); i += lens[k % len(lens)]; k += 1
    open(f'{D}/{name}_lines.txt', 'w').write('\n'.join(res) + '\n')
    n = sum(map(len, lines)); print(f'{name:8} {n:7} words, {len(set(w for l in lines for w in l)):6} types, letters {"".join(sorted(set("".join(ws))))}')

out('czech', [latin_words(l) for f in ('dl_cs_34225/pg34225.txt', 'dl_cs_13083/pg13083.txt') for l in body(f'{D}/{f}')])
out('catalan', [latin_words(l) for l in body(f'{D}/dl_ca_75409/pg75409.txt')])
rh = body(f'{D}/dl_oc_37854/pg37854.txt')
a = next(i for i, l in enumerate(rh) if l.strip() == '_CANT PROUMIÉ_'); b = next(i for i, l in enumerate(rh) if l.strip().startswith('CANT PROUMIÉ. --'))
out('occitan', [latin_words(l) for l in rh[a:b] if not re.fullmatch(r'\s*[IVXLC]+\s*', l)] +
               [latin_words(l) for l in body(f'{D}/dl_oc_17544/pg17544.txt')])
out('greek', [greek_words(l) for l in body(f'{D}/dl_el_36248/pg36248.txt')])
hd = f'{D}/dl_he_wlc/x'
out('hebrew', [hebrew_words(l) for f in sorted(os.listdir(hd)) if f.endswith('_read.txt') and not f.startswith('hebwlc_000')
               for l in open(f'{hd}/{f}', encoding='utf-8-sig')])
out('arabic', [arabic_words(l) for l in open(f'{D}/dl_ar_tanzil/quran-simple-clean.txt', encoding='utf-8') if not l.startswith('#')])
