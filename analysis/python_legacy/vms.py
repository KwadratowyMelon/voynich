"""Voynich (ZL3b EVA transcription) vs natural-language and synthetic controls.
Usage: python -I vms.py <data_dir>
"""
import re, math, random, collections, sys
import numpy as np

D = sys.argv[1]
rng = random.Random(408)

# ---------------------------------------------------------------- parsing
def clean_eva(text):
    text = re.sub(r'<!.*?>', '', text)
    text = text.replace('<->', '.')
    text = re.sub(r'<[^>]*>', '', text)
    text = text.replace('{', '').replace('}', '').replace("'", '')
    text = re.sub(r'\[([^:\]]*)(?::[^\]]*)+\]', r'\1', text)   # alternate readings -> first
    text = re.sub(r'@\d+;', '?', text)
    out = []
    for w in re.split(r'[.,]+', text):
        if not w:
            continue
        out.append(w if re.fullmatch(r'[a-z]+', w) else None)        # None = unreadable, breaks adjacency
    return out

def parse_zl(path):
    pages, cur = [], None
    for raw in open(path, encoding='latin-1'):
        line = raw.rstrip('\n')
        if not line or line.startswith('#'):
            continue
        m = re.match(r'<(f\w+)>\s+<!(.*)>', line)
        if m:
            cur = {'folio': m.group(1), 'v': dict(re.findall(r'\$(\w)=(\S)', m.group(2))), 'lines': []}
            pages.append(cur)
            continue
        m = re.match(r'<(f\w+)\.(\d+),(.)(.)\w*>\s*(.*)', line)
        if m and cur:
            cur['lines'].append({'pos': m.group(3), 'type': m.group(4), 'words': clean_eva(m.group(5))})
    return pages

def gutenberg_words(path):
    t = open(path, encoding='utf-8', errors='ignore').read()
    a = t.find('*** START OF'); a = t.find('\n', a) if a >= 0 else 0
    b = t.find('*** END OF'); b = b if b >= 0 else len(t)
    t = t[a:b].lower()
    return re.findall(r"[^\W\d_]+", t)

# ---------------------------------------------------------------- metrics
def H(counter):
    n = sum(counter.values())
    return -sum(c / n * math.log2(c / n) for c in counter.values() if c)

def char_entropies(words):
    s = ' '.join(words)
    uni = collections.Counter(s)
    bi = collections.Counter(zip(s, s[1:]))
    h1 = H(uni)
    h2 = H(bi) - h1                      # conditional entropy H(X2|X1)
    return len(uni), h1, h2

def zipf_slope(words):
    f = np.array(sorted(collections.Counter(words).values(), reverse=True)[:1000], float)
    r = np.arange(1, len(f) + 1)
    return np.polyfit(np.log(r), np.log(f), 1)[0]

def lev(a, b):
    if abs(len(a) - len(b)) > 1:
        return 2
    prev = list(range(len(b) + 1))
    for i, ca in enumerate(a, 1):
        cur = [i]
        for j, cb in enumerate(b, 1):
            cur.append(min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (ca != cb)))
        prev = cur
    return prev[-1]

def near_repeat(words, window=10):
    """share of tokens that are an exact copy / one-edit variant of one of the previous `window` tokens"""
    ex = nr = 0
    for i, w in enumerate(words):
        prev = words[max(0, i - window):i]
        if w in prev:
            ex += 1
        elif len(w) >= 3 and any(lev(w, p) == 1 for p in prev):
            nr += 1
    return ex / len(words), nr / len(words)

def mi(pairs):
    pairs = list(pairs)
    return H(collections.Counter(a for a, _ in pairs)) + H(collections.Counter(b for _, b in pairs)) - H(collections.Counter(pairs))

def excess_mi(words, fn, k=5):
    real = mi((fn(a), fn(b)) for a, b in zip(words, words[1:]))
    base = []
    for _ in range(k):
        s = words[:]; rng.shuffle(s)
        base.append(mi((fn(a), fn(b)) for a, b in zip(s, s[1:])))
    return real - float(np.mean(base))

def topic_info(words, chunks=64, minc=10, k=10):
    """Montemurro-Zanette style: how unevenly words spread over equal text chunks vs a shuffled text (bits/token)."""
    n = len(words); size = n // chunks
    def ent(ws):
        per = collections.defaultdict(lambda: [0] * chunks)
        for i, w in enumerate(ws[:size * chunks]):
            per[w][i // size] += 1
        return {w: H(collections.Counter(dict(enumerate(v)))) for w, v in per.items()}
    cnt = collections.Counter(words[:size * chunks])
    keep = [w for w, c in cnt.items() if c >= minc]
    real = ent(words)
    shuf = collections.defaultdict(float)
    for _ in range(k):
        s = words[:size * chunks]; rng.shuffle(s)
        for w, h in ent(s).items():
            shuf[w] += h / k
    tot = sum(cnt.values())
    return sum(cnt[w] / tot * (shuf[w] - real[w]) for w in keep)

def cramers_v(table):
    t = np.array(table, float)
    t = t[t.sum(1) > 0][:, t.sum(0) > 0]
    e = np.outer(t.sum(1), t.sum(0)) / t.sum()
    chi = ((t - e) ** 2 / e).sum()
    return math.sqrt(chi / (t.sum() * (min(t.shape) - 1)))

def line_effect(lines):
    """Cramér's V between position in line (first / middle / last word) and the word's first and last letter."""
    def v(fn):
        tab = collections.defaultdict(lambda: [0, 0, 0])
        for ln in lines:
            ws = [w for w in ln if w]
            if len(ws) < 3:
                continue
            for i, w in enumerate(ws):
                tab[fn(w)][0 if i == 0 else 2 if i == len(ws) - 1 else 1] += 1
        return cramers_v(list(tab.values()))
    return v(lambda w: w[0]), v(lambda w: w[-1])

def reflow(words, lens):
    out, i = [], 0
    for L in lens:
        if i >= len(words):
            break
        out.append(words[i:i + L]); i += L
    return out

# ---------------------------------------------------------------- synthetic controls
SLOT = re.compile(r'^(q|y|d|s|o|l|r)?(o|a)?(l|r)?(k|t|p|f|ckh|cth|cph|cfh)?(ch|sh)?(e|ee|eee)?(k|t|p|f|ckh|cth)?(o|a)?(d|l|r|s|m|n|iin|in|iiin|ir|iir)?(y|o)?$')

def grille_gen(vwords, n):
    """Rugg-style table gibberish: each word built independently from per-slot choices seen in Voynich."""
    slots = [collections.Counter() for _ in range(10)]
    for w in vwords:
        m = SLOT.match(w)
        if m:
            for i, g in enumerate(m.groups()):
                slots[i][g or ''] += 1
    pools = [(list(c), list(c.values())) for c in slots]
    out = []
    while len(out) < n:
        w = ''.join(rng.choices(p, wt)[0] for p, wt in pools)
        if w:
            out.append(w)
    return out

SWAPS = [('k', 't'), ('t', 'k'), ('p', 'f'), ('ch', 'sh'), ('sh', 'ch'), ('o', 'a'), ('a', 'o'), ('ee', 'e'), ('e', 'ee'),
         ('aiin', 'ain'), ('ain', 'aiin'), ('l', 'r'), ('r', 'l'), ('dy', 'y'), ('edy', 'eedy'), ('ol', 'al'), ('od', 'ok')]
PRE = ['q', 'o', 'qo', 'ch', 'y', 'd', 's']

def mutate(w):
    r = rng.random()
    if r < 0.6:
        opts = [(a, b) for a, b in SWAPS if a in w]
        if opts:
            a, b = rng.choice(opts); i = [m.start() for m in re.finditer(re.escape(a), w)]
            j = rng.choice(i); return w[:j] + b + w[j + len(a):]
    if r < 0.8:
        for p in sorted(PRE, key=len, reverse=True):
            if w.startswith(p) and len(w) > len(p) + 1:
                return w[len(p):]
        return rng.choice(PRE) + w
    return w + rng.choice(['y', 'dy', 'ol', 'ar']) if len(w) < 7 else w[:-1]

def self_citation_gen(seed_lines, n, line_len):
    """Timm & Schinner style: every new word is a copied-and-mutated word from the last few lines."""
    lines = [l[:] for l in seed_lines]
    total = sum(len(l) for l in lines)
    while total < n:
        L = rng.choice(line_len); new = []
        src = [w for l in lines[-3:] for w in l]
        for _ in range(L):
            w = rng.choice(src)
            for _ in range(rng.choice([0, 1, 1, 2])):
                w = mutate(w)
            new.append(w)
        lines.append(new); total += L
    return lines

def verbose_cipher(plain_words, n):
    """Naibbe-style verbose homophonic cipher: each cipher word encodes 1-2 plaintext letters via prefix+suffix tables."""
    letters = ''.join(plain_words)
    freq = [c for c, _ in collections.Counter(letters).most_common()]
    pre = ['qo', 'o', 'ch', 'sh', 'qok', 'ok', 'ot', 'd', 's', 'y', 'cth', 'ckh', 'qot', 'l', 'r', 'k', 't', 'p', 'chk', 'f', 'cph', 'yk', 'yt', 'sch', 'ol']
    suf = ['edy', 'dy', 'aiin', 'ar', 'ol', 'y', 'eey', 'al', 'or', 'ain', 'eedy', 'ey', 'iin', 'am', 'eody', 'ody', 'chy', 'air', 'es', 'om', 'an', 'eo', 'ir', 'eol', 'oiin']
    whole = ['daiin', 'chol', 'chor', 'shol', 'dar', 'dal', 'or', 'ar', 'ol', 'aiin', 'shey', 'chey', 'qokain', 'okaiin', 'sho', 'cho', 'dain', 'chy', 'shy', 'kar', 'sar', 'dor', 'qol', 'sal', 'yor']
    def homo(table, c):
        k = freq.index(c) if c in freq else len(freq) - 1
        return table[(k + rng.choice([0, 0, 0, 1, 2])) % len(table)]   # dice-chosen homophone, biased to the main one
    out, i = [], 0
    while len(out) < n and i < len(letters):
        if rng.random() < 0.45 or i + 1 >= len(letters):
            out.append(homo(whole, letters[i])); i += 1
        else:
            out.append(homo(pre, letters[i]) + homo(suf, letters[i + 1])); i += 2
    return out

def context_consistency(ws_a, ws_b, top=150):
    """For frequent words shared by two corpora, correlation of their right-neighbour distributions (syntax carries over if > null)."""
    ca, cb = collections.Counter(ws_a), collections.Counter(ws_b)
    shared = [w for w, _ in (ca + cb).most_common(400) if ca[w] >= 15 and cb[w] >= 15][:top]
    def nb(ws):
        d = collections.defaultdict(collections.Counter)
        for x, y in zip(ws, ws[1:]):
            d[x][y] += 1
        return d
    na, nb_ = nb(ws_a), nb(ws_b)
    vocab = [w for w, _ in (ca + cb).most_common(60)]
    def vec(d, w):
        v = np.array([d[w][x] for x in vocab], float); return v / (v.sum() or 1)
    same = [np.corrcoef(vec(na, w), vec(nb_, w))[0, 1] for w in shared]
    diff = [np.corrcoef(vec(na, w), vec(nb_, rng.choice(shared)))[0, 1] for w in shared]
    return np.nanmean(same), np.nanmean(diff), len(shared)

# ---------------------------------------------------------------- run
pages = parse_zl(f'{D}/ZL3b-n.txt')
para_lines = [l['words'] for p in pages for l in p['lines'] if l['type'] == 'P']
V = [w for l in para_lines for w in l if w]
line_len = [len([w for w in l if w]) for l in para_lines if len([w for w in l if w]) >= 3]
VA = [w for p in pages if p['v'].get('L') == 'A' for l in p['lines'] if l['type'] == 'P' for w in l['words'] if w]
VB = [w for p in pages if p['v'].get('L') == 'B' for l in p['lines'] if l['type'] == 'P' for w in l['words'] if w]

lat = gutenberg_words(f'{D}/pg218.txt')
ita = gutenberg_words(f'{D}/pg1012.txt')
ger = gutenberg_words(f'{D}/pg2229.txt')
_l = list('abcdefghijklmnopqrstuvwxyz'); rng.shuffle(_l); PERM = str.maketrans('abcdefghijklmnopqrstuvwxyz', ''.join(_l))
N = min(len(V), len(lat), len(ita), len(ger))
print(f'Voynich paragraph tokens {len(V)} (A {len(VA)}, B {len(VB)}), types {len(set(V))}; lines {len(para_lines)}; '
      f'Latin {len(lat)}, Italian {len(ita)}, German {len(ger)}; comparing first N={N} tokens')

def lines_of(words):
    lens = line_len[:]; rng.shuffle(lens)
    return reflow(words, lens * 3)

sc_lines = self_citation_gen(para_lines[:3], N, line_len)
SC = [w for l in sc_lines for w in l]
texts = {
    'Voynich (all)':      (V[:N], para_lines),
    'Voynich A':          (VA[:N], None),
    'Voynich B':          (VB[:N], None),
    'Latin (Caesar)':     (lat[:N], None),
    'Italian (Dante)':    (ita[:N], None),
    'German (Faust)':     (ger[:N], None),
    'Latin substituted':  ([w.translate(PERM) for w in lat[:N]], None),
    'Latin verbose cipher': (verbose_cipher(lat, N), None),
    'Gibberish: grille':  (grille_gen(V, N), None),
    'Gibberish: self-cite': (SC[:N], sc_lines),
    'Random: shuffled chars': (None, None),
}
chars = list(''.join(V[:N])); rng.shuffle(chars); it = iter(chars)
texts['Random: shuffled chars'] = ([''.join(next(it) for _ in w) for w in V[:N]], None)

hdr = f"{'text':24}{'alph':>5}{'h1':>6}{'h2':>6}{'wlen':>6}{'wl sd':>6}{'TTR':>6}{'zipf':>7}{'rep%':>6}{'near%':>6}{'bndMI':>7}{'wrdMI':>7}{'topic':>7}{'lineV1':>7}{'lineV2':>7}"
print(hdr)
for name, (ws, lines) in texts.items():
    if not ws:
        continue
    n = len(ws)
    a, h1, h2 = char_entropies(ws)
    L = np.array([len(w) for w in ws])
    ex, nr = near_repeat(ws)
    pairs = list(zip(ws, ws[1:]))
    real = mi((x[-1], y[0]) for x, y in pairs)
    base = np.mean([mi((x[-1], y[0]) for x, y in zip(s, s[1:])) for s in [rng.sample(ws, n) for _ in range(5)]])
    bmi = real - base
    wmi = excess_mi(ws, lambda w: w)
    ti = topic_info(ws)
    lv = line_effect(lines if lines else lines_of(ws))
    print(f"{name:24}{a:>5}{h1:6.2f}{h2:6.2f}{L.mean():6.2f}{L.std():6.2f}{len(set(ws))/n:6.3f}{zipf_slope(ws):7.2f}"
          f"{100*ex:6.1f}{100*nr:6.1f}{bmi:7.3f}{wmi:7.3f}{ti:7.3f}{lv[0]:7.3f}{lv[1]:7.3f}")

# glyph-grouped Voynich entropy (answers "EVA splits glyphs, so h2 is an artefact")
def group(w):
    for a, b in [('ckh', 'K'), ('cth', 'T'), ('cph', 'P'), ('cfh', 'F'), ('ch', 'C'), ('sh', 'S'), ('iiin', 'M'), ('iin', 'N'), ('in', 'I'), ('ee', 'E')]:
        w = w.replace(a, b)
    return w
a, h1, h2 = char_entropies([group(w) for w in V[:N]])
print(f'\nVoynich with multi-stroke glyphs merged (ch, sh, cth, iin, ee ... = 1 symbol): alphabet {a}, h1 {h1:.2f}, h2 {h2:.2f}')
print(f'Slot-grammar coverage (one 10-slot regex): {sum(1 for w in V if SLOT.match(w))/len(V):.1%} of Voynich tokens, '
      f'{sum(1 for w in set(V) if SLOT.match(w))/len(set(V)):.1%} of types')
print('top words:', collections.Counter(V).most_common(12))

# ---------------------------------------------------------------- section / language / hand structure
SEC = {'H': 'herbal', 'P': 'pharma', 'B': 'balneo', 'S': 'stars', 'Z': 'zodiac', 'A': 'astro', 'C': 'cosmo', 'T': 'text'}
groups = collections.defaultdict(list)
for p in pages:
    key = f"{SEC.get(p['v'].get('I'), '?')}-{p['v'].get('L', '?')}"
    groups[key] += [w for l in p['lines'] if l['type'] == 'P' for w in l['words'] if w]
groups = {k: v for k, v in groups.items() if len(v) >= 1500}

def jsd(a, b, top=None):
    ca, cb = collections.Counter(a), collections.Counter(b)
    na, nb = sum(ca.values()), sum(cb.values())
    vocab = set(ca) | set(cb)
    m = {w: 0.5 * (ca[w] / na + cb[w] / nb) for w in vocab}
    kl = lambda c, n: sum(c[w] / n * math.log2(c[w] / n / m[w]) for w in c)
    return 0.5 * kl(ca, na) + 0.5 * kl(cb, nb)

def sub(ws, k=1500):
    i = rng.randrange(0, len(ws) - k + 1); return ws[i:i + k]
print('\nVocabulary distance between sections (Jensen-Shannon, equal 1500-token samples, mean of 30; lower = more alike)')
ks = sorted(groups)
print(' ' * 13 + ''.join(f'{k:>12}' for k in ks))
for a_ in ks:
    print(f'{a_:13}' + ''.join(f"{np.mean([jsd(sub(groups[a_]), sub(groups[b_])) for _ in range(30)]):12.3f}" for b_ in ks))

# herbal-A vs pharma-A (same Currier language, same hand 1): does vocabulary follow the subject?
hA = [w for p in pages if p['v'].get('I') == 'H' and p['v'].get('L') == 'A' and p['v'].get('H') == '1' for l in p['lines'] if l['type'] == 'P' for w in l['words'] if w]
pA = [w for p in pages if p['v'].get('I') == 'P' and p['v'].get('L') == 'A' for l in p['lines'] if l['type'] == 'P' for w in l['words'] if w]
half = len(hA) // 2
k = min(1200, len(pA), half)
d_sub = np.mean([jsd(sub(hA, k), sub(pA, k)) for _ in range(40)])
d_drift = np.mean([jsd(sub(hA[:half], k), sub(hA[half:], k)) for _ in range(40)])
d_same = np.mean([jsd(sub(hA, k), sub(hA, k)) for _ in range(40)])
print(f'\nSame scribe & dialect (hand 1, Currier A): herbal vs pharma JSD {d_sub:.3f} | early vs late herbal {d_drift:.3f} | herbal vs herbal (random) {d_same:.3f}')

# labels: are plant/jar/nymph labels words that occur in running text?
labels = [w for p in pages for l in p['lines'] if l['type'] == 'L' for w in l['words'] if w]
vs = set(V)
print(f'Labels: {len(labels)} tokens, {len(set(labels))} types; {sum(w in vs for w in set(labels))/len(set(labels)):.0%} of label types also occur in running text')
lab_hapax = sum(1 for w in set(labels) if collections.Counter(labels)[w] == 1 and w not in vs)
print(f'          {lab_hapax} label types occur exactly once anywhere (unique names?)')

# paragraph-initial gallows
first = collections.Counter(); other = collections.Counter()
for p in pages:
    for l in p['lines']:
        if l['type'] != 'P':
            continue
        ws = [w for w in l['words'] if w]
        if not ws:
            continue
        (first if l['pos'] in '@*' else other)[ws[0][0]] += 1
fp = first['p'] + first['t'] + first['k'] + first['f']
op = other['p'] + other['t'] + other['k'] + other['f']
print(f"Paragraph-first lines start with a gallows glyph {fp/sum(first.values()):.0%} of the time; other lines {op/sum(other.values()):.0%}")
print(f"  'p'/'f' as first glyph: paragraph-first lines {(first['p']+first['f'])/sum(first.values()):.0%}, other lines {(other['p']+other['f'])/sum(other.values()):.1%}")
