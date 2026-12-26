"""Are line-last words abbreviated or truncated? Counting only, no solver.
Positions within lines of 4+ words: first, second, middle, penultimate, last.
  length       : glyph units per word (Voynich) or letters (controls)
  grammar fit  : share matching the Voynich word-grammar slot pattern (Voynich only)
  unseen       : word form never seen among held-out middle words (half the middle tokens, chosen at random)
  cut-short    : unseen, but a proper beginning of a held-out middle form (truncated at the end)
  cut-front    : unseen, but a proper ending of a held-out middle form (missing its start)
Controls: Caesar and Dante wrapped greedily at Voynich B's mean line width (a short word fits a line end more
easily, so wrapping alone makes last words a little shorter), and the self-citation nonsense in its own lines.
Then the -m question: does line-final -m REPLACE other endings of the same family (abbreviation: the family's
share stays, its make-up shifts) or ADD words (padding: the family's share grows)?
Usage: python abbrev.py <data_dir>"""
import sys, collections
import numpy as np
ARGS = sys.argv[:]
sys.argv = ['linepos.py', ARGS[1], '99/100']
__file__ = __file__.replace('abbrev.py', 'linepos.py')
exec(open(__file__).read().split("\nJOBS = [")[0])

def lines_of(layout):
    return [ws for pg in layout for _, ws in pg if len(ws) >= 4]

def wrap(words, width):
    out, cur, n = [], [], 0
    for w in words:
        if cur and n + 1 + len(w) > width:
            out.append(cur); cur, n = [], 0
        n += (1 if cur else 0) + len(w); cur.append(w)
    return [l for l in out if len(l) >= 4]

def groups(lines):
    g = collections.defaultdict(list)
    for l in lines:
        g['first'].append(l[0]); g['second'].append(l[1]); g['penult'].append(l[-2]); g['last'].append(l[-1])
        g['middle'] += l[2:-2]
    return g

def report(name, lines, length):
    g = groups(lines); mid = g['middle']; idx = R.permutation(len(mid))
    held = set(mid[i] for i in idx[len(mid) // 2:]); g['middle'] = [mid[i] for i in idx[:len(mid) // 2]]
    pre = {w[:k] for w in held for k in range(1, len(w))}; suf = {w[k:] for w in held for k in range(1, len(w))}
    allc = collections.Counter(w for l in lines for w in l)
    print(f"\n{name}: {len(lines)} lines of 4+ words, {sum(map(len, lines)) / len(lines):.1f} words per line")
    print(f"{'position':8}{'tokens':>8}{'length':>8}{'grammar':>9}{'hapax':>8}{'unseen':>8}{'cut-short':>10}{'cut-front':>10}")
    for pos in ('first', 'second', 'middle', 'penult', 'last'):
        ws = g[pos]; un = [w not in held for w in ws]
        gram = np.mean([bool(SLOT.match(w)) for w in ws]) if name.startswith('Voynich') or name.startswith('nonsense') else float('nan')
        print(f"{pos:8}{len(ws):8}{np.mean([length(w) for w in ws]):8.2f}{gram:9.1%}{np.mean([allc[w] == 1 for w in ws]):8.1%}"
              f"{np.mean(un):8.1%}{np.mean([u and w in pre for u, w in zip(un, ws)]):10.1%}{np.mean([u and w in suf for u, w in zip(un, ws)]):10.1%}")
    return g

glen = lambda w: len(glyph_units(w))
VBL, VAL = lines_of(LB), lines_of(LA)
width = int(round(np.mean([sum(map(len, l)) + len(l) - 1 for pg in LB for _, l in pg])))
gB = report('Voynich B', VBL, glen)
gA = report('Voynich A', VAL, glen)
report('nonsense (self-citation, own lines)', [l for pg in nonsense_layout() for _, l in pg if len(l) >= 4], glen)
report(f'Caesar wrapped at {width} characters', wrap(lat_w, width), len)
report(f'Dante wrapped at {width} characters', wrap(ita_w, width), len)

ENDS = ['aiin', 'ain', 'aiiin', 'ar', 'al', 'am', 'as', 'an', 'oiin', 'or', 'ol', 'om', 'os', 'dy', 'edy', 'eedy', 'y', 'ey', 'eey',
        'chy', 'shy', 'ody']
def ending(w):
    return max((e for e in ENDS if w.endswith(e)), key=len, default='other')
for name, g in (('Voynich B', gB), ('Voynich A', gA)):
    mid = g['middle'] + g['second'] + g['penult']; last = g['last']
    cm, cl = collections.Counter(map(ending, mid)), collections.Counter(map(ending, last))
    print(f"\n{name}: endings, share among middle words -> among line-last words (ratio)")
    rows = sorted(ENDS + ['other'], key=lambda e: -(cl[e] / len(last)) / max(cm[e] / len(mid), 1e-9))
    print('  ' + '  '.join(f"{e} {cm[e] / len(mid):.1%}->{cl[e] / len(last):.1%} (x{(cl[e] / len(last)) / max(cm[e] / len(mid), 1e-9):.1f})" for e in rows if cm[e] + cl[e] >= 20))
    for fam, members in (('a-', ['aiin', 'ain', 'aiiin', 'ar', 'al', 'am', 'as', 'an']), ('o-', ['oiin', 'or', 'ol', 'om', 'os'])):
        fm = sum(cm[e] for e in members) / len(mid); fl = sum(cl[e] for e in members) / len(last)
        mm = cm[members[5] if fam == 'a-' else 'om'] / len(mid); ml = cl['am' if fam == 'a-' else 'om'] / len(last)
        print(f"  family {fam}: share of all words {fm:.1%} middle -> {fl:.1%} last;  its -m member {mm:.1%} -> {ml:.1%};"
              f"  other members {fm - mm:.1%} -> {fl - ml:.1%}")
    stems_m = collections.Counter(w[:-1] for w in last if w.endswith('m') and len(w) > 1)
    midset = collections.Counter(mid)
    found = sum(c for s, c in stems_m.items() if any(midset[s + e] for e in ('iin', 'in', 'r', 'l', 's', 'n', 'iiin')))
    print(f"  line-final -m words whose stem also appears mid-line with another a/o ending (stem+iin/in/r/l/s/n): "
          f"{found} of {sum(stems_m.values())} ({found / max(1, sum(stems_m.values())):.0%});  same stem + m mid-line: "
          f"{sum(c for s, c in stems_m.items() if midset[s + 'm'])} of {sum(stems_m.values())}")

# which endings does line-final -am stand in for? compare the stems in front of -am (line end) with the stems in front of
# each ending mid-line, and the stems in front of each ending at line end with the same ending mid-line (baseline)
def stem_vec(words, end):
    return collections.Counter(w[:-len(end)] for w in words if ending(w) == end)
def cos(a, b):
    ks = set(a) | set(b); x = np.array([a[k] for k in ks], float); y = np.array([b[k] for k in ks], float)
    return x @ y / np.sqrt((x @ x) * (y @ y)) if x.any() and y.any() else float('nan')
for name, g in (('Voynich B', gB), ('Voynich A', gA)):
    mid = g['middle'] + g['second'] + g['penult']; last = g['last']; am = stem_vec(last, 'am')
    cands = ['aiin', 'ain', 'ar', 'al', 'edy', 'eedy', 'ey', 'eey', 'y', 'dy', 'ol', 'or', 'am']
    print(f"\n{name}: stems before line-final -am ({sum(am.values())} words), similarity to stems before each ending mid-line"
          f" (cosine; top stems at line end: {', '.join(s or '-' for s, _ in am.most_common(6))})")
    print('  ' + '  '.join(f"{e} {cos(am, stem_vec(mid, e)):.2f}" for e in sorted(cands, key=lambda e: -cos(am, stem_vec(mid, e)))))
    print('  baseline, same ending line end vs mid-line: ' + '  '.join(f"{e} {cos(stem_vec(last, e), stem_vec(mid, e)):.2f}" for e in ('aiin', 'ar', 'al', 'edy', 'y')))

# the e-endings (-edy -eedy -ey -eey) also thin out at line end, while bare -y and -dy grow: is that a shortening?
for name, g in (('Voynich B', gB), ('Voynich A', gA)):
    mid = g['middle'] + g['second'] + g['penult']; last = g['last']
    for short in ('y', 'dy'):
        v = stem_vec(last, short)
        cands = ['y', 'dy', 'edy', 'eedy', 'ey', 'eey', 'aiin', 'ar', 'al', 'ol']
        print(f"{name}: stems before line-final -{short} ({sum(v.values())} words) vs stems before mid-line endings: "
              + '  '.join(f"{e} {cos(v, stem_vec(mid, e)):.2f}" for e in sorted(cands, key=lambda e: -cos(v, stem_vec(mid, e)))))
