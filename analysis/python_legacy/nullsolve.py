"""Solver-chosen nulls at line edges, four checks built in.
Hypothesis: some unit types in edge words (line-first, paragraph-first, line-last; tagged as in Round 8) stand for
nothing. The KEY may map any tagged unit type to NULL, chosen on TRAIN pages only:
  pass 1: the Round 8 tagged key (saved keys reused for Voynich and nonsense; solved afresh for the known ciphers)
  nulls : with that key fixed, a tagged unit type becomes NULL if deleting all its tokens raises the train 4-gram
          log-likelihood by more than the stream's average cost per character times the tokens deleted
          (deleting an average character gains nothing; only types that fit worse than average go)
  pass 2: re-solve the key on the train stream with the null types removed (Round 4b solver)
  test  : decode TEST pages with nulls dropped; word order scored with the Round 8 class-preserving shuffle
Usage: python nullsolve.py <data_dir> [k/n]"""
import sys
ARGS0 = sys.argv[:]
__file__ = __file__.replace('nullsolve.py', 'nulls.py')
exec(open(__file__).read().split("\nJOBS = [")[0])
KEYDIR = os.path.join(DATA, '..')

def build(pages_, unit):
    train = pages_[0::2]
    vocab = collections.Counter(u for pg in train for w in pg for u in unit(w))
    keep = [u for u, c in vocab.items() if c >= 2]
    return {u: i for i, u in enumerate(keep)}, keep

def encode(pgs, unit, vi, nulls=frozenset()):
    return np.array([vi[u] for pg in pgs for w in pg for u in unit(w) if u in vi and vi[u] not in nulls], np.int64)

def ll(P):
    e = np.arange(3, len(P)); return L_[((P[e - 3] * K + P[e - 2]) * K + P[e - 1]) * K + P[e]]

def choose_nulls(U, key, edge):
    P = key[U]; base = ll(P); H0 = -base.mean()
    pos = {t: np.flatnonzero(U == t) for t in edge}
    mask = np.ones(len(U), bool); J = base.sum(); nulls = set(); improved = True
    while improved:
        improved = False
        for t in sorted(edge, key=lambda t: -len(pos[t])):
            if t in nulls or len(pos[t]) == 0:
                continue
            m2 = mask.copy(); m2[pos[t]] = False
            j = ll(P[m2]).sum() - H0 * (~m2).sum()
            if j > J + 1e-9:
                mask, J = m2, j; nulls.add(t); improved = True
    return nulls

def score_test(key, vi, test, unit, nulls, dict_words):
    def H(pgs):
        return -ll(key[encode(pgs, unit, vi, nulls)]).mean()
    h = H(test); gain = H([class_shuffle(pg) for pg in test]) - h
    txt = ''.join(AB[i] for i in key[encode(test, unit, vi, nulls)])
    hits = sum(txt.count(w) for w in dict_words)
    return h, gain, 1000 * hits / len(txt), txt[:150]

def run_nulls(name, pages_, lm_name, model, saved):
    global L_
    L_, p1, dict_words = LMS[lm_name]; unit = MODELS[model]
    vi, keep = build(pages_, unit); train, test = pages_[0::2], pages_[1::2]
    U = encode(train, unit, vi)
    if saved is not None:
        key1 = pickle.load(open(os.path.join(KEYDIR, f'lpkey_{saved}.pkl'), 'rb')); assert len(key1) == len(keep)
    else:
        key1 = solve(U, L_, p1, ITERS, restarts=RESTARTS)
    edge = [vi[u] for u in keep if '@' in u]
    nulls = choose_nulls(U, key1, edge)
    n_edge = sum((U == t).sum() for t in edge); n_null = sum((U == t).sum() for t in nulls)
    key2 = solve(encode(train, unit, vi, nulls), L_, p1, ITERS, restarts=RESTARTS)
    pickle.dump((nulls, key2), open(os.path.join(KEYDIR, f'nullsolve_{PART}.pkl'), 'wb'))
    h1, g1, d1, _ = score_test(key1, vi, test, unit, frozenset(), dict_words)
    h2, g2, d2, smp = score_test(key2, vi, test, unit, nulls, dict_words)
    print(f"{name:36}{lm_name:8}{model:13} nulls: {len(nulls)} of {len(edge)} edge types = {n_null / max(1, n_edge):.0%} of edge tokens, "
          f"{n_null / len(U):.1%} of all | no nulls: TEST H {h1:.2f} gain {g1:+.3f} dict {d1:.1f} | "
          f"with nulls: TEST H {h2:.2f} gain {g2:+.3f} dict {d2:.1f}/1000", flush=True)
    print(f"{'':36}null units: {' '.join(sorted(keep[t] for t in nulls)[:30])}", flush=True)
    print(f"{'':36}test sample: {smp}", flush=True)

JOBS = [('CONTROL Latin glyph + edge null glyphs', pad_lat, 'Lat-1st', 'glyph@line', None),
        ('CONTROL Italian 2-letter + filler edges', pad_ita, 'Ita-70%', 'pre+suf@line', None),
        ('NONSENSE self-citation', neg_lines, 'Latin', 'glyph@line', 4),
        ('NONSENSE self-citation', neg_lines, 'Latin', 'pre+suf@line', 5),
        ('VOYNICH B', TB, 'Latin', 'glyph@line', 6), ('VOYNICH B', TB, 'Latin', 'pre+suf@line', 7),
        ('VOYNICH B', TB, 'Italian', 'glyph@line', 8), ('VOYNICH B', TB, 'Italian', 'pre+suf@line', 9),
        ('VOYNICH A', TA, 'Latin', 'glyph@line', 12), ('VOYNICH A', TA, 'Latin', 'pre+suf@line', 13)]
for i, (name, pg, lm, m, saved) in enumerate(JOBS):
    if i % NPARTS == PART:
        run_nulls(name, pg, lm, m, saved)
