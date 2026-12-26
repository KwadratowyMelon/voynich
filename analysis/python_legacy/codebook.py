"""Word-level codebook (nomenclator) test with the four checks built in.
Hypothesis: every Voynich word stands for one plaintext WORD (several Voynich words may share one plaintext word).
  1. fixed key   : a table Voynich word -> plaintext word, fitted once on TRAIN pages, then frozen
  2. unseen pages: scored only on TEST pages (alternate pages)
  3. one language: a word-bigram model of Latin, Italian or German per run
  4. no free choices: the only freedom is the table itself
The solver is first shown to break codebooks I build from real Latin/Italian text.
Usage: python codebook.py <data_dir> [k/n]"""
import sys, collections, unicodedata
import numpy as np
ARGS = sys.argv[:]
sys.argv = ['decipher.py', ARGS[1]]
__file__ = __file__.replace('codebook.py', 'decipher.py')
exec(open(__file__).read().split("JOBS = ")[0])      # data, Voynich A/B pages, nonsense controls, paginate, R
PART, NPARTS = (int(x) for x in ARGS[2].split('/')) if len(ARGS) > 2 else (0, 1)
M = 300            # plaintext vocabulary: 300 commonest words + UNK (all other words)
KC = 300           # cipher vocabulary: 300 commonest Voynich words on the train pages + one "other" class
LAM = 1.0          # word-frequency constraint weight (bits per word)
# the 300 commonest cipher words must stand for real (top-300) words: without this the solver maps everything to UNK

def norm(words):
    out = []
    for w in words:
        w = ''.join(c for c in unicodedata.normalize('NFKD', w) if 'a' <= c <= 'z')
        if w:
            out.append(w)
    return out

def word_lm(words):
    vocab = [w for w, _ in collections.Counter(words).most_common(M)]
    ix = {w: i for i, w in enumerate(vocab)}
    ids = np.array([ix.get(w, M) for w in words])
    uni = np.bincount(ids, minlength=M + 1) + 0.5; p = uni / uni.sum()
    big = np.zeros((M + 1, M + 1)); np.add.at(big, (ids[:-1], ids[1:]), 1)
    row = big.sum(1, keepdims=True)
    cond = np.divide(big, row, out=np.zeros_like(big), where=row > 0)
    return np.log2(0.7 * cond + 0.3 * p[None, :]), p, vocab, ix

CODEBOOK_EXE = 'D:/rust/target/release/codebook.exe'
def solve(C, LM, p, sweeps=150, restarts=6, return_score=False):
    """Rust port of solve_py (rust/solver/src/bin/codebook.rs); same search, seed drawn from R."""
    import os, subprocess, tempfile
    d = tempfile.mkdtemp(); fi, fo = f'{d}/in.bin', f'{d}/out.bin'
    with open(fi, 'wb') as f:
        f.write(np.array([len(C), KC, M, sweeps, restarts, int(R.integers(2 ** 62))], '<i8').tobytes())
        f.write(np.array([LAM], '<f8').tobytes()); f.write(np.asarray(C, '<i8').tobytes())
        f.write(np.ascontiguousarray(LM, '<f8').tobytes()); f.write(np.asarray(p, '<f8').tobytes())
    subprocess.run([CODEBOOK_EXE, fi, fo], check=True)
    raw = open(fo, 'rb').read(); os.remove(fi); os.remove(fo); os.rmdir(d)
    key = np.frombuffer(raw[:8 * (KC + 1)], '<i8').astype(np.int64)
    return (key, np.frombuffer(raw[8 * (KC + 1):], '<f8')[0]) if return_score else key

def solve_py(C, LM, p, sweeps=150, restarts=6):
    """heat-bath annealing over the table: each cipher word in turn gets a plaintext word sampled from exp(score/T)"""
    n = len(C); freq = np.bincount(C, minlength=KC + 1)
    order = np.argsort(C, kind='stable'); st = np.r_[0, np.cumsum(freq)]
    pos = [order[st[t]:st[t + 1]] for t in range(KC + 1)]
    diag = np.diag(LM).copy(); lp = np.log2(p)
    def g(x):
        q = x / n
        return np.where(q > 0, q * (np.log2(np.maximum(q, 1e-300)) - lp), 0.0)
    def objective(key):
        P = key[C]; cnt = np.bincount(P, minlength=M + 1)
        return LM[P[:-1], P[1:]].sum() - LAM * n * g(cnt).sum()
    best = (-np.inf, None)
    for r in range(restarts):
        key = np.full(KC + 1, M)
        load = np.zeros(M + 1)
        for t in np.argsort(-freq[:KC]):
            c = int(np.argmax(p[:M] * n - load[:M])) if r == 0 else int(R.choice(M, p=p[:M] / p[:M].sum())); key[t] = c; load[c] += freq[t]
        P = key[C].copy(); cnt = np.bincount(P, minlength=M + 1).astype(float)
        temps = list(np.geomspace(30, 0.05, sweeps)) + [0.0] * 10
        for T in temps:
            changed = 0
            for t in R.permutation(KC):
                ps = pos[t]
                if len(ps) == 0:
                    continue
                f = freq[t]; cur = key[t]
                lft = ps[ps > 0] - 1; self_l = C[lft] == t
                rgt = ps[ps < n - 1] + 1; self_r = C[rgt] == t
                s = LM[P[lft[~self_l]], :].sum(0) + self_l.sum() * diag + LM[:, P[rgt[~self_r]]].sum(1)
                cw = cnt.copy(); cw[cur] -= f
                gw = g(cw); pen = gw.sum() - gw + g(cw + f)
                tot = s - LAM * n * pen
                tot[M] = -np.inf
                if T > 0:
                    z = (tot - tot.max()) / T; pr = np.exp(z); c = int(R.choice(M + 1, p=pr / pr.sum()))
                else:
                    c = int(np.argmax(tot))
                if c != cur:
                    changed += 1
                key[t] = c; P[ps] = c; cw[c] += f; cnt = cw
            if T == 0 and changed == 0:
                break
        o = objective(key)
        if o > best[0]:
            best = (o, key.copy())
    return best[1]

def run(name, pages, lm_name, plain_pages=None):
    LM, p, vocab, ix = LMS_W[lm_name]
    train, test = pages[0::2], pages[1::2]
    cv = [w for w, _ in collections.Counter(w for pg in train for w in pg).most_common(KC)]
    ci = {w: i for i, w in enumerate(cv)}
    enc = lambda pgs: np.array([ci.get(w, KC) for pg in pgs for w in pg])
    key = solve(enc(train), LM, p)
    Ct = enc(test); P = key[Ct]
    def H(Pp):
        return -LM[Pp[:-1], Pp[1:]].mean()
    Ps = key[enc([list(R.permutation(pg)) for pg in test])]
    res = dict(H=H(P), gain=H(Ps) - H(P))
    line = f"{name:30}{lm_name:9}| TEST bits/word {res['H']:.2f}  word-order gain {res['gain']:+.3f}"
    if plain_pages is not None:
        truth = np.array([ix.get(w, M) for pg in plain_pages[1::2] for w in pg])
        Pt = truth; Pts = np.array([ix.get(w, M) for pg in plain_pages[1::2] for w in R.permutation(pg)])
        known = truth < M
        res['acc'] = (P[known] == truth[known]).mean()
        line += f"  | true text: {H(Pt):.2f}, gain {H(Pts) - H(Pt):+.3f} | words decoded right: {res['acc']:.0%}"
    print(line, flush=True)
    print(f"{'':30}test sample: " + ' '.join(vocab[i] if i < M else '·' for i in P[:28]), flush=True)
    return res

def codebook_cipher(plain, homophonic):
    """known-answer test: every plaintext word type gets its own codeword(s), drawn from real Voynich B words
    (plus Voynich-like invented words once those run out)"""
    pool = list(dict.fromkeys(list(R.permutation(sorted({w for pg in vB for w in pg}))) + grille_gen(B, 40000)))
    ranked = [w for w, _ in collections.Counter(plain).most_common()]
    it = iter(pool); book = {}
    for r, w in enumerate(ranked):
        k = 3 if homophonic and r < 30 else 2 if homophonic and r < 100 else 1
        book[w] = [next(it) for _ in range(k)]
    return [book[w][int(R.integers(len(book[w])))] for w in plain]

lat_n, ita_n, ger_n = norm(lat_w), norm(ita_w), norm(ger_w)
hl, ci_ = len(lat_n) // 2, int(len(ita_n) * .7)
LMS_W = {'Latin': word_lm(lat_n), 'Italian': word_lm(ita_n), 'German': word_lm(ger_n),
         'Lat-1st': word_lm(lat_n[:hl]), 'Ita-70%': word_lm(ita_n[:ci_])}
ita_plain = ita_n[ci_:][:N_TOK]; lat_plain = lat_n[hl:]
JOBS = [('KNOWN Italian codebook', lambda: (paginate(codebook_cipher(ita_plain, False)), 'Ita-70%', paginate(ita_plain))),
        ('KNOWN Italian homophonic book', lambda: (paginate(codebook_cipher(ita_plain, True)), 'Ita-70%', paginate(ita_plain))),
        ('KNOWN Latin codebook', lambda: (paginate(codebook_cipher(lat_plain, False)), 'Lat-1st', paginate(lat_plain))),
        ('NONSENSE self-citation', lambda: (neg_sc, 'Italian', None)),
        ('NONSENSE grille', lambda: (neg_gr, 'Italian', None))]
JOBS += [(f'VOYNICH B', (lambda lm: lambda: (vB, lm, None))(lm)) for lm in ('Latin', 'Italian', 'German')]
JOBS += [(f'VOYNICH A', (lambda lm: lambda: (vA, lm, None))(lm)) for lm in ('Latin', 'Italian')]
for i, (name, make) in enumerate(JOBS):
    if i % NPARTS == PART:
        pg, lm, plain = make()
        run(name, pg, lm, plain)
