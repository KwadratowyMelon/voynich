"""Counting only (no solver): what happens at line breaks and line starts.
1. Are lines self-contained? Dependence between the end of one word and the start of the next, measured as
   excess mutual information (bits) over a shuffled null, for word pairs INSIDE a line and for pairs ACROSS a line
   break (last word of a line -> first word of the next line in the same paragraph). In wrapped real text a break
   falls at random, so both should be similar.
2. Line-start substitution, mirroring line-final -am: for line-first words that begin with a gallows (p t k f),
   which mid-line onset do the remainders match? (cosine of remainder counts)
3. Line-final -om: which mid-line endings share its stems?
Usage: python linebreak.py <data_dir>"""
import sys, collections
import numpy as np
ARGS = sys.argv[:]
sys.argv = ['linepos.py', ARGS[1], '99/100']
__file__ = __file__.replace('linebreak.py', 'linepos.py')
exec(open(__file__).read().split("\nJOBS = [")[0])

def mi(pairs):
    c = collections.Counter(pairs); n = len(pairs)
    a = collections.Counter(x for x, _ in pairs); b = collections.Counter(y for _, y in pairs)
    return sum(k / n * np.log2(k * n / (a[x] * b[y])) for (x, y), k in c.items())

def excess(pairs, reps=30):
    xs = [x for x, _ in pairs]; ys = [y for _, y in pairs]
    null = np.mean([mi(list(zip(xs, R.permutation(ys)))) for _ in range(reps)])
    return mi(pairs) - null

def pairs_of(layout, f_end, f_start):
    inside, across = [], []
    for pg in layout:
        prev = None
        for par_start, ws in pg:
            inside += [(f_end(a), f_start(b)) for a, b in zip(ws, ws[1:])]
            if prev and not par_start:
                across.append((f_end(prev[-1]), f_start(ws[0])))
            prev = ws
    return inside, across

def wrapped_layout(words, width):
    lines, cur, n = [], [], 0
    for w in words:
        if cur and n + 1 + len(w) > width:
            lines.append(cur); cur, n = [], 0
        n += (1 if cur else 0) + len(w); cur.append(w)
    return [[(i % 12 == 0, l) for i, l in enumerate(lines[j:j + 30])] for j in range(0, len(lines), 30)]

def sub_sample(pairs, n):
    return [pairs[i] for i in R.choice(len(pairs), min(n, len(pairs)), replace=False)]

def verse_layout(path):
    """Dante by his own verse lines (a line is a metrical unit, often a clause); stanza breaks start paragraphs"""
    import unicodedata, re
    raw = open(path, encoding='utf-8', errors='ignore').read()
    body = raw[raw.find('*** START'):raw.find('*** END')].splitlines()[1:]
    lines, par = [], True
    for l in body:
        ws = [''.join(c for c in unicodedata.normalize('NFKD', w.lower()) if 'a' <= c <= 'z') for w in re.split(r"[^\w']+", l)]
        ws = [w for w in ws if w]
        if not ws:
            par = True; continue
        lines.append((par, ws)); par = False
    return [lines[j:j + 30] for j in range(0, len(lines), 30)]

def normalize_edges(layout):
    """undo the known line-edge forms before measuring: leading gallows off line-first words; line-final -am / -om
    back to the stem's commonest mid-line a- / o-ending; any other final m off"""
    mid = collections.Counter(w for pg in layout for _, ws in pg for w in ws[1:-1])
    def fix_last(w):
        for tail, ends in (('am', ('ar', 'aiin', 'al')), ('om', ('or', 'oiin', 'ol'))):
            if w.endswith(tail) and len(w) > 2:
                st = w[:-2]; best = max(ends, key=lambda e: mid[st + e]); return st + (best if mid[st + best] else ends[0])
        return w[:-1] if w.endswith('m') and len(w) > 1 else w
    def fix_first(w):
        g = next((g for g in ('ckh', 'cth', 'cph', 'cfh', 'k', 't', 'p', 'f') if w.startswith(g) and len(w) > len(g)), '')
        return w[len(g):]
    return [[(ps_, [fix_first(ws[0])] + ws[1:-1] + [fix_last(ws[-1])] if len(ws) > 1 else ws) for ps_, ws in pg] for pg in layout]

lastg = lambda w: glyph_units(w)[-1]; firstg = lambda w: glyph_units(w)[0]
last2 = lambda w: ''.join(glyph_units(w)[-2:]); first2 = lambda w: ''.join(glyph_units(w)[:2])
texts = [('Voynich B', LB, True), ('Voynich A', LA, True), ('Voynich B, edges undone', normalize_edges(LB), True),
         ('Voynich A, edges undone', normalize_edges(LA), True), ('nonsense (own lines)', nonsense_layout(), True),
         ('Dante by verse lines', verse_layout(f'{DATA}/pg1012.txt'), False),
         ('Caesar wrapped at 56', wrapped_layout(lat_w, 56), False), ('Dante wrapped at 56', wrapped_layout(ita_w, 56), False)]
print("1. Excess mutual information (bits) between the end of a word and the start of the next; inside-line pairs are")
print("   subsampled to the number of across-break pairs so both estimates carry the same small-sample bias")
print(f"{'text':24}{'pairs across':>13} | {'last glyph -> first glyph':>27} | {'last 2 -> first 2':>23} | {'whole word -> word':>21}")
print(f"{'':24}{'':>13} | {'inside':>13}{'across':>14} | {'inside':>11}{'across':>12} | {'inside':>10}{'across':>11}")
for name, lay, voy in texts:
    fe, fs = (lastg, firstg) if voy else ((lambda w: w[-1]), (lambda w: w[0]))
    fe2, fs2 = (last2, first2) if voy else ((lambda w: w[-2:]), (lambda w: w[:2]))
    row = []
    for e, s in ((fe, fs), (fe2, fs2), ((lambda w: w), (lambda w: w))):
        ins, acr = pairs_of(lay, e, s); ins = sub_sample(ins, len(acr))
        row += [excess(ins), excess(acr)]
    print(f"{name:24}{len(acr):13} | {row[0]:13.3f}{row[1]:14.3f} | {row[2]:11.3f}{row[3]:12.3f} | {row[4]:10.3f}{row[5]:11.3f}")

def cos(a, b):
    ks = set(a) | set(b); x = np.array([a[k] for k in ks], float); y = np.array([b[k] for k in ks], float)
    return x @ y / np.sqrt((x @ x) * (y @ y)) if x.any() and y.any() else float('nan')
ONSETS = ['p', 't', 'k', 'f', 'qok', 'qot', 'ok', 'ot', 'q', 'o', 'ch', 'sh', 'd', 's', 'y', '']
def onset(w):
    return max((o for o in ONSETS if o and w.startswith(o)), key=len, default='')
print("\n2. Line-first words beginning with a gallows: share of line-first vs mid-line words, and which mid-line onset's")
print("   remainders the line-first remainders match (cosine of remainder counts; '' = the remainder is itself a mid-line word)")
for name, lay in (('Voynich B', LB), ('Voynich A', LA)):
    first = [ws[0] for pg in lay for _, ws in pg if len(ws) >= 4]
    mid = [w for pg in lay for _, ws in pg if len(ws) >= 4 for w in ws[2:-2]]
    for g in ('p', 't', 'k', 'f'):
        sf = np.mean([w.startswith(g) and not w.startswith('ch') for w in first]); sm = np.mean([w.startswith(g) for w in mid])
        rem = collections.Counter(w[len(g):] for w in first if w.startswith(g) and len(w) > len(g))
        sims = {o: cos(rem, collections.Counter(w[len(o):] for w in mid if onset(w) == o) if o else collections.Counter(mid)) for o in ONSETS}
        top = sorted(sims, key=lambda o: -sims[o])[:4]
        print(f"  {name}: line-first {g}- {sf:.1%} (mid-line {sm:.1%}, x{sf / max(sm, 1e-9):.1f}); remainders after {g}- ({sum(rem.values())}) best match: "
              + '  '.join(f"{o or 'bare word'} {sims[o]:.2f}" for o in top))

print("\n3. Line-final -om: stems compared with the stems before mid-line endings (cosine)")
ENDS = ['or', 'ol', 'oiin', 'os', 'om', 'ar', 'aiin', 'al', 'am', 'y', 'dy', 'edy']
for name, lay in (('Voynich B', LB), ('Voynich A', LA)):
    last = [ws[-1] for pg in lay for _, ws in pg if len(ws) >= 4]
    mid = [w for pg in lay for _, ws in pg if len(ws) >= 4 for w in ws[1:-1]]
    om = collections.Counter(w[:-2] for w in last if w.endswith('om'))
    sims = {e: cos(om, collections.Counter(w[:-len(e)] for w in mid if w.endswith(e))) for e in ENDS}
    print(f"  {name}: {sum(om.values())} line-final -om words; " + '  '.join(f"{e} {sims[e]:.2f}" for e in sorted(ENDS, key=lambda e: -sims[e])))
