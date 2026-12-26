"""Structured-nonsense test: can a line-wise copying generator with a word-junction habit reproduce Voynich B?
Round 13 showed: inside a line the end of a word predicts the start of the next (0.24 bits), across a line break it
does not. The Round 3 self-citation generator reaches only ~0.01 and a word-order gap of ~0.05-0.10 against 0.18.
New generator, period-plausible: each word is copied (and maybe mutated) from recent lines as before, but the
scribe picks among C candidate words with weight J(prev last glyph -> candidate first glyph)^beta, where J is the
junction ratio measured on Voynich B. Line starts reset the habit. Edge habits: line-first candidates weighted by
the line-start glyph ratio, line-last candidates by the line-end ending ratio, a-endings at line end written -am.
Fitted: unigram source (B lines as seed), junction ratios, edge ratios. NOT fitted, so they test the model:
word-order gap, near-repeat rate, topic information, Zipf slope, entropy, type/token ratio.
Usage: python junction.py <data_dir>"""
import sys, collections, math
import numpy as np
DATA = sys.argv[1]
__file__ = __file__.replace('junction.py', 'generator.py')
exec(open(__file__).read().split("\nN = 20000")[0])

# ---- habits measured on Voynich B (inside-line junctions, line-start glyphs, line-end endings)
pairs = collections.Counter((a[-1], b[0]) for l in Blines for a, b in zip(l, l[1:]))
lastc = collections.Counter(); firstc = collections.Counter()
for (x, y), c in pairs.items():
    lastc[x] += c; firstc[y] += c
npairs = sum(pairs.values())
def J(x, y):
    return (pairs[(x, y)] + 0.5) * npairs / ((lastc[x] + 1) * (firstc[y] + 1))
fs_line = collections.Counter(l[0][0] for l in Blines if len(l) >= 2); fs_all = collections.Counter(w[0] for w in B)
def S(y):
    return (fs_line[y] / len(Blines) + 1e-4) / (fs_all[y] / len(B) + 1e-4)
ENDS = ['aiin', 'ain', 'ar', 'al', 'am', 'or', 'ol', 'om', 'edy', 'eedy', 'ey', 'eey', 'dy', 'y']
def ending(w):
    return max((e for e in ENDS if w.endswith(e)), key=len, default='other')
el_line = collections.Counter(ending(l[-1]) for l in Blines if len(l) >= 2); el_all = collections.Counter(ending(w) for w in B)
def E(w):
    e = ending(w); return (el_line[e] / len(Blines) + 1e-4) / (el_all[e] / len(B) + 1e-4)

def generate_j(n, back, p_mut, p_run, p_fresh, seed_lines, beta, C=12, reset=True, edges=True, p_am=0.45):
    lines = [l[:] for l in seed_lines]; seed = [w for l in seed_lines for w in l]
    total = 0; out = []; prev_last = None
    while total < n:
        L = rng.choice(lens); new = []
        src = [w for l in lines[-back:] for w in l]; k = None
        while len(new) < L:
            cands = []
            for _ in range(C):
                kk = k + 1 if k is not None and rng.random() < p_run and k + 1 < len(src) else rng.randrange(len(src))
                w = rng.choice(seed) if rng.random() < p_fresh else src[kk]
                while rng.random() < p_mut:
                    w = mutate_learned(w)
                cands.append((kk, w))
            prev = new[-1] if new else (None if reset else prev_last)
            wts = []
            for kk, w in cands:
                x = J(prev[-1], w[0]) ** beta if prev else 1.0
                if edges and not new:
                    x *= S(w[0])
                if edges and len(new) == L - 1:
                    x *= E(w)
                wts.append(x)
            k, w = rng.choices(cands, wts)[0]
            if edges and len(new) == L - 1 and ending(w) in ('aiin', 'ar', 'al') and rng.random() < p_am:
                w = w[:-len(ending(w))] + 'am'
            new.append(w)
        prev_last = new[-1]; lines.append(new); out.append(new); total += L
    return out

def mi(ps):
    c = collections.Counter(ps); n = len(ps); a = collections.Counter(x for x, _ in ps); b = collections.Counter(y for _, y in ps)
    return sum(k / n * math.log2(k * n / (a[x] * b[y])) for (x, y), k in c.items())
def excess(ps, reps=20):
    xs = [x for x, _ in ps]; ys = [y for _, y in ps]
    return mi(ps) - np.mean([mi(list(zip(xs, rng.sample(ys, len(ys))))) for _ in range(reps)])
def junction(lines):
    ins = [(a[-1], b[0]) for l in lines for a, b in zip(l, l[1:])]
    acr = [(a[-1][-1], b[0][0]) for a, b in zip(lines, lines[1:]) if a and b]
    return excess(rng.sample(ins, len(acr))), excess(acr)
def edge_stats(lines):
    ls = [l for l in lines if len(l) >= 4]
    return (np.mean([l[0][0] == 'p' for l in ls]), np.mean([l[-1].endswith('am') for l in ls]))

N = 20000
rows = [('Voynich B', Blines)]
rows.append(('self-citation, Round 3 settings', generate(N, 8, 0.7, 0.15, 0.03, Blines[:40])))
for beta in (1, 2, 3):
    rows.append((f'junction habit beta={beta}', generate_j(N, 8, 0.7, 0.15, 0.03, Blines[:40], beta)))
rows.append(('junction beta=2, no line reset', generate_j(N, 8, 0.7, 0.15, 0.03, Blines[:40], 2, reset=False)))
rows.append(('junction beta=2, copy runs 0.45', generate_j(N, 8, 0.7, 0.45, 0.03, Blines[:40], 2)))
rows.append(('junction beta=2, back 3 lines', generate_j(N, 3, 0.7, 0.15, 0.03, Blines[:40], 2)))
print(f"{'text':34}{'junct in':>9}{'across':>8}{'p- start':>9}{'-am end':>8} |{'GAP':>7}{'near':>7}{'topic':>7}{'zipf':>7}{'h2':>6}{'ttr':>6}{'wlen':>6}")
for name, lines in rows:
    ws = [w for l in lines for w in l][:N]
    ji, ja = junction(lines); ps, am = edge_stats(lines); s = stats(ws)
    print(f"{name:34}{ji:9.3f}{ja:8.3f}{ps:9.1%}{am:8.1%} |{s['gap']:7.3f}{s['near']:7.3f}{s['topic']:7.3f}{s['zipf']:7.2f}{s['h2']:6.2f}{s['ttr']:6.3f}{s['wlen']:6.2f}", flush=True)
