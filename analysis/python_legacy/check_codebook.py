"""Check the Rust codebook solver against codebook.solve_py: same objective, same quality, faster.
Usage: python check_codebook.py <data_dir>"""
import sys, time
src = open(__file__.replace('check_codebook.py', 'codebook.py')).read().split("\nJOBS = [")[0]
__file__ = __file__.replace('check_codebook.py', 'codebook.py')
exec(src)

def objective(key, C, LM, p):   # exactly what solve_py maximises
    P = key[C]; n = len(C); q = np.bincount(P, minlength=M + 1) / n; lp = np.log2(p)
    g = np.where(q > 0, q * (np.log2(np.maximum(q, 1e-300)) - lp), 0.0)
    return LM[P[:-1], P[1:]].sum() - LAM * n * g.sum()

for name, pages, lm, plain in [('KNOWN Italian codebook', paginate(codebook_cipher(ita_plain, False)), 'Ita-70%', paginate(ita_plain)),
                               ('VOYNICH B', vB, 'Latin', None)]:
    LM, p, vocab, ix = LMS_W[lm]
    train, test = pages[0::2], pages[1::2]
    cv = [w for w, _ in collections.Counter(w for pg in train for w in pg).most_common(KC)]
    ci = {w: i for i, w in enumerate(cv)}
    enc = lambda pgs: np.array([ci.get(w, KC) for pg in pgs for w in pg])
    C = enc(train)
    def acc(key):
        if plain is None: return ''
        truth = np.array([ix.get(w, M) for pg in plain[1::2] for w in pg]); P = key[enc(test)]; k = truth < M
        return f'words decoded right {(P[k] == truth[k]).mean():.0%}'
    t = time.time(); kr, sr = solve(C, LM, p, return_score=True); tr = time.time() - t
    assert abs(sr - objective(kr, C, LM, p)) < 1e-6 * abs(sr), (sr, objective(kr, C, LM, p))
    print(f'{name:24} RUST 6 restarts: {tr:6.1f}s objective {sr:10.1f} {acc(kr)}', flush=True)
    t = time.time(); kp = solve_py(C, LM, p, restarts=1); tp = time.time() - t
    print(f'{"":24} PY   1 restart : {tp:6.1f}s objective {objective(kp, C, LM, p):10.1f} {acc(kp)}  -> Python 6 restarts ~{6*tp/60:.0f} min, speed-up ~{6*tp/tr:.0f}x', flush=True)
