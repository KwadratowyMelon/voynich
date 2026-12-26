"""Can a tuned copy-and-mutate (self-citation) generator reproduce Voynich B, including its word-order consistency?
Mutations are learned from Voynich B itself (one-edit pairs of nearby words). Usage: python generator.py <data_dir>"""
import sys, collections, random, itertools
import numpy as np
sys.argv = ['vms', sys.argv[1]]
exec(open(__file__.replace('generator.py', 'vms.py')).read().split('# ---------------------------------------------------------------- run')[0])
rng = random.Random(11)
pages = parse_zl(f'{D}/ZL3b-n.txt')
Blines = [[w for w in l['words'] if w] for p in pages if p['v'].get('L') == 'B' for l in p['lines'] if l['type'] == 'P']
Blines = [l for l in Blines if l]
B = [w for l in Blines for w in l]
lens = [len(l) for l in Blines]

# ---- learn edit operations from nearby one-edit word pairs in Voynich B
def edit_op(a, b):
    """single edit turning a into b, expressed with its local context: (kind, old, new)"""
    if len(a) == len(b):
        i = next(i for i in range(len(a)) if a[i] != b[i]); return ('sub', a[i], b[i])
    if len(b) == len(a) + 1:
        i = next((i for i in range(len(a)) if a[i] != b[i]), len(a)); return ('ins', b[i - 1] if i else '^', b[i])
    i = next((i for i in range(len(b)) if a[i] != b[i]), len(b)); return ('del', a[i - 1] if i else '^', a[i])
ops = collections.Counter()
for i, w in enumerate(B):
    for p in B[max(0, i - 10):i]:
        if p != w and min(len(p), len(w)) >= 3 and lev(p, w) == 1:
            ops[edit_op(p, w)] += 1
OPS, OPW = list(ops), list(ops.values())

BIG = collections.Counter(b for w in B for b in zip('^' + w, w + '$'))
def valid(w):
    """the scribe keeps to the word grammar: length <= 10 and every glyph pair (incl. word start/end) is common in Voynich B"""
    return 1 <= len(w) <= 10 and all(BIG[b] >= 5 for b in zip('^' + w, w + '$'))

UNI = collections.Counter(a for (a, _b) in BIG.elements())
def logp(w):
    """glyph-bigram model of Voynich B words"""
    return sum(math.log((BIG[b] + 0.01) / (UNI[b[0]] + 1)) for b in zip('^' + w, w + '$'))

def mutate_learned(w):
    """one learned edit, accepted Metropolis-style toward Voynich-B word shapes (gives the generator the word grammar for free)"""
    for _ in range(30):
        v = _mutate_once(w)
        if v != w and valid(v) and math.log(rng.random() + 1e-300) < logp(v) - logp(w):
            return v
    return w

def _mutate_once(w):
    for _ in range(20):
        kind, x, y = rng.choices(OPS, OPW)[0]
        if kind == 'sub' and x in w:
            j = rng.choice([k for k, c in enumerate(w) if c == x]); return w[:j] + y + w[j + 1:]
        if kind == 'ins':
            js = [0] if x == '^' else [k + 1 for k, c in enumerate(w) if c == x]
            if js:
                j = rng.choice(js); return w[:j] + y + w[j:]
        if kind == 'del' and len(w) > 2:
            js = [k for k in range(len(w)) if w[k] == y and (x == '^' and k == 0 or k > 0 and w[k - 1] == x)]
            if js:
                j = rng.choice(js); return w[:j] + w[j + 1:]
    return w

def generate(n, back, p_mut, p_run, p_fresh, seed_lines):
    """back: how many previous lines to copy from; p_mut: chance each copied word is mutated (repeatable);
    p_run: chance to continue copying the source's next word (copies word ORDER); p_fresh: chance to take a seed word."""
    lines = [l[:] for l in seed_lines]; seed = [w for l in seed_lines for w in l]
    total = 0; out = []
    while total < n:
        L = rng.choice(lens); new = []
        src = [w for l in lines[-back:] for w in l]
        k = None
        while len(new) < L:
            if k is not None and rng.random() < p_run and k + 1 < len(src):
                k += 1
            else:
                k = rng.randrange(len(src))
            w = rng.choice(seed) if rng.random() < p_fresh else src[k]
            while rng.random() < p_mut:
                w = mutate_learned(w)
            new.append(w)
        lines.append(new); out.append(new); total += L
    return out

def word_order_gap(ws):
    h = len(ws) // 2
    s, d, _ = context_consistency(ws[:h], ws[h:])
    return s - d

def stats(ws):
    a, h1, h2 = char_entropies(ws)
    L = np.array([len(w) for w in ws])
    ex, nr = near_repeat(ws)
    return dict(h2=h2, wlen=L.mean(), wsd=L.std(), ttr=len(set(ws)) / len(ws), zipf=zipf_slope(ws),
                near=nr, rep=ex, topic=topic_info(ws), gap=word_order_gap(ws))

N = 20000
target = stats(B[:N])
scale = dict(h2=0.15, wlen=0.3, wsd=0.2, ttr=0.03, zipf=0.1, near=0.03, rep=0.02, topic=0.05, gap=0.05)
def dist(s):
    return np.sqrt(np.mean([((s[k] - target[k]) / scale[k]) ** 2 for k in scale if k != 'gap']))

print('target Voynich B:', {k: round(v, 3) for k, v in target.items()})
seed_lines = Blines[:40]
results = []
grid = list(itertools.product([3, 8, 20, 40], [0.5, 0.7, 0.9], [0.0, 0.15, 0.3, 0.45], [0.0, 0.03, 0.1]))
for back, pm, pr, pf in grid:
    out = generate(N, back, pm, pr, pf, seed_lines)
    ws = [w for l in out for w in l][:N]
    s = stats(ws)
    results.append((dist(s), (back, pm, pr, pf), s))
    print(f'back={back:2} p_mut={pm} p_run={pr} p_fresh={pf}  fit={dist(s):5.2f}  ' + ' '.join(f'{k}={v:.3f}' for k, v in s.items()), flush=True)

results.sort(key=lambda r: r[0])
print('\nBEST 5 (fit on everything except word-order gap; lower = closer):')
for d, cfg, s in results[:5]:
    print(f'  fit {d:.2f} cfg {cfg} gap {s["gap"]:.3f}  (Voynich B gap {target["gap"]:.3f})')
best = [r for r in results if r[0] < 2.0]
print(f'\nconfigs with fit < 2.0: {len(best)}; their gap range: '
      + (f'{min(r[2]["gap"] for r in best):.3f} .. {max(r[2]["gap"] for r in best):.3f}' if best else 'none'))

full = sorted(results, key=lambda r: np.sqrt((r[0] ** 2 * 8 + ((r[2]['gap'] - target['gap']) / scale['gap']) ** 2) / 9) if r[2]['gap'] == r[2]['gap'] else 99)
d, cfg, s = full[0]
print(f'\nBEST when the word-order gap is also required: cfg {cfg}  ' + ' '.join(f'{k}={v:.3f}' for k, v in s.items()))
