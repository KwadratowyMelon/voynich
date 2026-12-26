"""Line-position test with the four checks built in.
Hypothesis: the key depends on where a word sits in its line. The first word of a paragraph, the first word of any
other line, and the last word of a line may each be read with their own table: a cipher with edge rules, or with edge
padding the key absorbs. Every unit in such a word is tagged with its position class; middle words are untagged.
  1. fixed key, found on TRAIN pages  2. scored only on TEST pages  3. one language per run
  4. no other freedom: the position classes come from the transcription's line and paragraph marks
Word order is scored twice on the test pages: shuffling words freely within the page, and shuffling them only among
slots of the same position class (the fair null once words carry tags; a free shuffle also breaks the tag layout).
Solver = the validated Round 4b homophonic solver. Known ciphers built with position tables must break WITH the tags
and fail WITHOUT them.
Usage: python linepos.py <data_dir> [k/n]"""
import sys, os, pickle, collections
import numpy as np
ARGS = sys.argv[:]
sys.argv = ['decipher.py', ARGS[1]]
__file__ = __file__.replace('linepos.py', 'decipher.py')
exec(open(__file__).read().split("JOBS = ")[0])
PART, NPARTS = (int(x) for x in ARGS[2].split('/')) if len(ARGS) > 2 else (0, 1)
CLASSES = 'm^$F'          # middle, line-first, line-last, paragraph-first

def line_classes(par_start, n):
    cl = ['m'] * n
    if n:
        cl[-1] = '$'; cl[0] = 'F' if par_start else '^'
    return cl

def tag_pages(layout):
    """layout: pages of (paragraph-start?, [words]) lines -> pages of 'class|word' tokens"""
    return [[c + '|' + w for ps_, ws in pg for c, w in zip(line_classes(ps_, len(ws)), ws)] for pg in layout]

def voy_layout(L):
    lay = [[(l['pos'] == '@', [w for w in l['words'] if w]) for l in p['lines'] if l['type'] == 'P' and any(l['words'])]
           for p in pages if p['v'].get('L') == L]
    return [pg for pg in lay if pg]

def tagged(base):
    def unit(w):
        c, b = w.split('|', 1)
        return base(b) if c == 'm' else [u + '@' + c for u in base(b)]
    return unit

def untagged(base):
    return lambda w: base(w.split('|', 1)[1])

MODELS.update({'glyph@line': tagged(glyph_units), 'pre+suf@line': tagged(ps_units),
               'glyph,no tags': untagged(glyph_units), 'pre+suf,no tag': untagged(ps_units)})
def class_shuffle(pg):
    """null for tagged text: shuffle words only among slots of the same position class, so the layout of classes
    (which the key can exploit without any meaning) is kept and only which word sits where is destroyed"""
    out = list(pg)
    for c in CLASSES:
        idx = [i for i, w in enumerate(pg) if w.split('|', 1)[0] == c]
        for i, j in zip(idx, R.permutation(idx)):
            out[i] = pg[j]
    return out

_evaluate, _solve = evaluate, solve
def evaluate(key, vi, pages_test, unit, L, dict_words):
    ev = _evaluate(key, vi, pages_test, unit, L, dict_words)
    def H(pgs):
        P = key[np.array([vi[u] for pg in pgs for w in pg for u in unit(w) if u in vi], np.int64)]
        e = np.arange(3, len(P)); return -L[((P[e - 3] * K + P[e - 2]) * K + P[e - 1]) * K + P[e]].mean()
    ev['gain_class'] = H([class_shuffle(pg) for pg in pages_test]) - ev['H']
    return ev

def solve(*a, **k):
    global LAST_KEY
    LAST_KEY = _solve(*a, **k); return LAST_KEY

GLYPH26 = ['ckh', 'cth', 'cph', 'cfh', 'ch', 'sh', 'iiin', 'iin', 'in', 'ee', 'a', 'o', 'd', 'y', 'k', 't', 'p', 'f', 'l', 'r',
           's', 'q', 'm', 'g', 'x', 'v']

def edge_cipher(plain_words, layout, kind):
    """known-answer test laid out in Voynich B's own lines: middle words use the standard table, and each edge class
    (line-first, line-last, paragraph-first) uses its own random table. kind: 'glyph' (2-5 letters per word, one glyph
    group per letter) or 'verbose' (2 letters per word, prefix + suffix)"""
    lt = letters(plain_words); fr = [c for c, _ in collections.Counter(lt).most_common()]
    if kind == 'glyph':
        tab = {c: dict(zip(fr, GLYPH26 if c == 'm' else list(R.permutation(GLYPH26)))) for c in CLASSES}
    else:
        tab = {c: (homophone_table(fr, PRE if c == 'm' else list(R.permutation(PRE)), False),
                   homophone_table(fr, SUFS if c == 'm' else list(R.permutation(SUFS)), False)) for c in CLASSES}
    out, i, bad = [], 0, 0
    for pg in layout:
        opg = []
        for ps_, ws in pg:
            for c in line_classes(ps_, len(ws)):
                if kind == 'glyph':
                    k = int(R.integers(2, 6)); w = ''.join(tab[c][ch] for ch in lt[i:i + k]); i += k
                else:
                    (P, S), (a, b) = tab[c], lt[i:i + 2]; i += 2
                    combos = [(p, q) for p in P[a] for q in S[b] if ps_units(p + q) == [p + '-', '-' + q]]
                    bad += not combos
                    p, q = combos[0] if combos else (P[a][0], S[b][0]); w = p + q
                if w:
                    opg.append(c + '|' + w)
        out.append(opg)
        if i >= len(lt) - 10:
            break
    return out, bad

def nonsense_layout():
    """self-citation nonsense keeps its own lines; pages are cut every ~PG words and each page starts a paragraph"""
    lay, cur, n = [], [], 0
    for l in generate(N_TOK, 8, 0.7, 0.15, 0.03, Blines[:40]):
        cur.append((not cur, l)); n += len(l)
        if n >= PG:
            lay.append(cur); cur, n = [], 0
    return lay + ([cur] if cur else [])

LB, LA = voy_layout('B'), voy_layout('A')
TB, TA = tag_pages(LB), tag_pages(LA)
edge_lat, bad_l = edge_cipher(lat_w[half_l:], LB, 'glyph')
edge_ita, bad_i = edge_cipher(ita_w[cut_i:], LB, 'verbose')
neg_lines = tag_pages(nonsense_layout())
if PART == 0:
    for nm, tp in (('Voynich B', TB), ('Voynich A', TA), ('known Latin', edge_lat), ('nonsense', neg_lines)):
        cnt = collections.Counter(w.split('|')[0] for pg in tp for w in pg); tot = sum(cnt.values())
        print(f"{nm:12} words {tot:6}  " + '  '.join(f"{c}:{cnt[c] / tot:.1%}" for c in CLASSES))
    print(f"known Italian verbose: {bad_i} words not split back by the unit rule; known Latin glyph pages {len(edge_lat)}")
JOBS = [('CONTROL Latin edge-glyph', edge_lat, 'Lat-1st', 'glyph@line'),
        ('CONTROL Latin edge-glyph', edge_lat, 'Lat-1st', 'glyph,no tags'),
        ('CONTROL Italian edge-verbose', edge_ita, 'Ita-70%', 'pre+suf@line'),
        ('CONTROL Italian edge-verbose', edge_ita, 'Ita-70%', 'pre+suf,no tag'),
        ('NONSENSE self-citation', neg_lines, 'Latin', 'glyph@line'),
        ('NONSENSE self-citation', neg_lines, 'Latin', 'pre+suf@line')]
JOBS += [('VOYNICH B', TB, lm, m) for lm in ('Latin', 'Italian', 'German') for m in ('glyph@line', 'pre+suf@line')]
JOBS += [('VOYNICH A', TA, lm, m) for lm in ('Latin', 'Italian') for m in ('glyph@line', 'pre+suf@line')]
for i, (name, pg, lm, m) in enumerate(JOBS):
    if i % NPARTS == PART:
        ev = run(name, pg, lm, m, ITERS)
        print(f"{'':28}class-preserving word-order gain {ev['gain_class']:+.3f}", flush=True)
        pickle.dump(LAST_KEY, open(os.path.join(DATA, '..', f"lpkey_{i}.pkl"), 'wb'))
