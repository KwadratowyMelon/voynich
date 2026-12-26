"""Naibbe-style mixture test, four checks built in.
Hypothesis (after Greshko 2025): the plaintext is cut at random into 1- and 2-letter pieces. A 1-letter piece becomes a
whole cipher word (several homophones per letter); a 2-letter piece becomes prefix(letter 1) + suffix(letter 2).
The solver does not know which words are which: for every word type it learns EITHER one letter (whole word)
OR to read it as prefix + suffix, together with the letters of all prefix and suffix units.
  1. fixed key, found on TRAIN pages  2. scored only on TEST pages  3. one language per run  4. no other freedom
Usage: python naibbe.py <data_dir> [k/n] [search seed]"""
import sys, collections
import numpy as np
ARGS = sys.argv[:]
sys.argv = ['decipher.py', ARGS[1]]
__file__ = __file__.replace('naibbe.py', 'decipher.py')
exec(open(__file__).read().split("JOBS = ")[0])
ITERS, RESTARTS = 60000, 8
PART, NPARTS = (int(x) for x in ARGS[2].split('/')) if len(ARGS) > 2 else (0, 1)
SA_ITERS, N_RESTARTS, N_ILS = 40000, 6, 8

# ---------------------------------------------------------------- known-answer cipher
def naibbe_cipher(plain_words, n, p_uni=0.4):
    lt = letters(plain_words); freq = [c for c, _ in collections.Counter(lt).most_common()]
    P, S = homophone_table(freq, PRE, True), homophone_table(freq, SUFS, True)
    combos = {p + q for a in P for p in P[a] for b in S for q in S[b]}
    uni_pool = [w for w, _ in collections.Counter(w for pg in vB for w in pg).most_common() if w not in combos][:60]
    U = homophone_table(freq, uni_pool, True)
    out, i = [], 0
    while len(out) < n and i < len(lt) - 1:
        if R.random() < p_uni:
            c = lt[i]; out.append(U[c][int(R.integers(len(U[c])))]); i += 1
        else:
            a, b = lt[i], lt[i + 1]
            ok = [(p, q) for p in P[a] for q in S[b] if ps_units(p + q) == [p + '-', '-' + q]]
            p, q = ok[int(R.integers(len(ok)))] if ok else (P[a][0], S[b][0])
            out.append(p + q); i += 2
    return out

# ---------------------------------------------------------------- mixture solver
class Model:
    def __init__(self, train_pages):
        cnt = collections.Counter(w for pg in train_pages for w in pg)
        self.types = [w for w, c in cnt.items() if c >= 2]; self.ti = {w: i for i, w in enumerate(self.types)}
        pv, sv = {}, {}; T = len(self.types)
        self.pre = np.zeros(T, np.int64); self.suf = np.zeros(T, np.int64); self.splittable = np.zeros(T, bool)
        for i, w in enumerate(self.types):
            u = ps_units(w)
            if len(u) == 2:
                self.pre[i] = pv.setdefault(u[0], len(pv)); self.suf[i] = sv.setdefault(u[1], len(sv)); self.splittable[i] = True
        self.np_, self.ns = max(1, len(pv)), max(1, len(sv))
        # productivity: a 2-letter word's start and ending each combine with many partners; a whole 1-letter word's do not
        pp, sp = collections.defaultdict(set), collections.defaultdict(set)
        for i in np.flatnonzero(self.splittable):
            pp[self.pre[i]].add(self.suf[i]); sp[self.suf[i]].add(self.pre[i])
        self.prod = np.array([min(len(pp[self.pre[i]]), len(sp[self.suf[i]])) if self.splittable[i] else 0 for i in range(T)])
    def encode(self, pages_):
        return np.array([self.ti[w] for pg in pages_ for w in pg if w in self.ti], np.int64)

def stream(tt, st, M_):
    split = st['mode'][tt] == 0
    A = np.where(split, st['lP'][M_.pre[tt]], st['lW'][tt])
    B = np.where(split, st['lS'][M_.suf[tt]], -1)
    S = np.stack([A, B], 1).ravel()
    return S[S >= 0]

def make_score(L, p1):
    def score(S):
        e = np.arange(3, len(S))
        lm = L[((S[e - 3] * K + S[e - 2]) * K + S[e - 1]) * K + S[e]].mean()
        q = np.bincount(S, minlength=K) / len(S); m = q > 0
        return lm - LAMBDA * (q[m] * np.log2(q[m] / p1[m])).sum()
    return score

def solve_mix(M_, tt, L, p1):
    score = make_score(L, p1); T = len(M_.types)
    freqT = np.bincount(tt, minlength=T).astype(float)
    freqP = np.bincount(M_.pre[tt][M_.splittable[tt]], minlength=M_.np_).astype(float)
    freqS = np.bincount(M_.suf[tt][M_.splittable[tt]], minlength=M_.ns).astype(float)
    def init(r):
        def assign(fr):
            out = np.zeros(len(fr), np.int64); load = np.zeros(K)
            for t in np.argsort(-fr):
                c = int(np.argmax(p1 * fr.sum() - load)) if r == 0 else int(R.integers(K)); out[t] = c; load[c] += fr[t]
            return out
        # which words are 1-letter and which are 2-letter is decided BEFORE solving, by a structural rule:
        # a word is read as start+ending only if both parts are productive (combine with >= 4 partners)
        mode = np.where(M_.splittable & (M_.prod >= 4), 0, 1)
        return dict(mode=mode, lP=assign(freqP), lS=assign(freqS), lW=assign(freqT))
    def cur(st):
        return score(stream(tt, st, M_))
    def variables(st):
        v = [('lP', i) for i in np.flatnonzero(freqP)] + [('lS', i) for i in np.flatnonzero(freqS)]
        v += [('lW', i) for i in np.flatnonzero((st['mode'] == 1) & (freqT > 0))]
        return v
    def polish(st, s):
        improved = True
        while improved:
            improved = False
            for kind, i in variables(st):
                old = st[kind][i]; best_v, best_s = old, s
                for v in ((0, 1) if kind == 'mode' else range(K)):
                    if v == old:
                        continue
                    st[kind][i] = v; sv_ = cur(st)
                    if sv_ > best_s + 1e-9:
                        best_v, best_s = v, sv_
                st[kind][i] = best_v
                if best_v != old:
                    s = best_s; improved = True
        # whole-letter swaps everywhere
        improved = True
        while improved:
            improved = False
            for a in range(K):
                for b in range(a + 1, K):
                    perm = np.arange(K); perm[a], perm[b] = b, a
                    trial = {k: (perm[v] if k != 'mode' else v) for k, v in st.items()}
                    sv_ = cur(trial)
                    if sv_ > s + 1e-9:
                        st.update(trial); s = sv_; improved = True
        return s
    best = (-np.inf, None)
    for r in range(N_RESTARTS):
        st = init(r); s = cur(st)
        temps = np.geomspace(0.02, 1e-4, SA_ITERS)
        for it in range(SA_ITERS):
            u = R.random()
            if u < 0.3:
                kind, i = 'lP', int(R.choice(M_.np_, p=np.sqrt(freqP) / np.sqrt(freqP).sum())); v = int(R.integers(K))
            elif u < 0.6:
                kind, i = 'lS', int(R.choice(M_.ns, p=np.sqrt(freqS) / np.sqrt(freqS).sum())); v = int(R.integers(K))
            else:
                kind, i = 'lW', int(R.choice(T, p=np.sqrt(freqT) / np.sqrt(freqT).sum())); v = int(R.integers(K))
                if st['mode'][i] == 0:
                    continue
            old = st[kind][i]
            if v == old:
                continue
            st[kind][i] = v; sn = cur(st)
            if sn >= s or R.random() < np.exp((sn - s) / temps[it]):
                s = sn
            else:
                st[kind][i] = old
        s = polish(st, s)
        for _ in range(N_ILS):
            saved = ({k: v.copy() for k, v in st.items()}, s)
            for kind, i in [variables(st)[j] for j in R.choice(len(variables(st)), max(4, len(variables(st)) // 8), replace=False)]:
                st[kind][i] = (1 - st[kind][i]) if kind == 'mode' else int(R.integers(K))
            s = polish(st, cur(st))
            if s < saved[1]:
                st, s = saved
        if s > best[0]:
            best = (s, {k: v.copy() for k, v in st.items()})
    return best[1]

def mixture_rule(train_pages, threshold=4):
    """fixed BEFORE solving, from the train pages' word forms only: a word is read as start+ending (2 letters) when both
    parts are productive (each combines with >= threshold partners); otherwise it is one whole unit (1 letter)"""
    types = [w for w, c in collections.Counter(w for pg in train_pages for w in pg).items() if c >= 2]
    pp, sp = collections.defaultdict(set), collections.defaultdict(set)
    for w in types:
        u = ps_units(w)
        if len(u) == 2:
            pp[u[0]].add(u[1]); sp[u[1]].add(u[0])
    def unit(w):
        u = ps_units(w)
        return u if len(u) == 2 and len(pp[u[0]]) >= threshold and len(sp[u[1]]) >= threshold else ['=' + w]
    return unit

def run_mix(name, pages, lm_name):
    """same validated homophonic solver as decipher.py (annealing + 30 rounds of local re-search, 8 starts), on mixture units"""
    L, p1, dict_words = LMS[lm_name]
    train, test = pages[0::2], pages[1::2]
    unit = mixture_rule(train)
    vocab = collections.Counter(u for pg in train for w in pg for u in unit(w))
    keep = [u for u, c in vocab.items() if c >= 2]; vi = {u: i for i, u in enumerate(keep)}
    U = np.array([vi[u] for pg in train for w in pg for u in unit(w) if u in vi], np.int64)
    whole = np.mean([u.startswith('=') for pg in train for w in pg for u in unit(w)[:1]])
    key = solve(U, L, p1, ITERS, restarts=RESTARTS)
    ev = evaluate(key, vi, test, unit, L, dict_words); tr = evaluate(key, vi, train, unit, L, dict_words)
    print(f"{name:28}{lm_name:8} unit types {len(keep):5} one-letter words {whole:.0%} | train bits/char {tr['H']:.2f} | TEST bits/char {ev['H']:.2f}  word-order gain {ev['gain_word']:+.3f}"
          f"  dict hits/1000ch {ev['dict_per_k']:5.1f} (x{ev['dict_ratio']:.2f})", flush=True)
    print(f"{'':28}test sample: {ev['sample'][:150]}", flush=True)

naib_ita = paginate(naibbe_cipher(ita_w[cut_i:], N_TOK))
naib_lat = paginate(naibbe_cipher(lat_w[half_l:], N_TOK))
JOBS = [('KNOWN Italian Naibbe-style', naib_ita, 'Ita-70%'), ('KNOWN Latin Naibbe-style', naib_lat, 'Lat-1st'),
        ('NONSENSE self-citation', neg_sc, 'Italian'), ('NONSENSE grille', neg_gr, 'Italian')]
JOBS += [('VOYNICH B', vB, lm) for lm in ('Latin', 'Italian', 'German')] + [('VOYNICH A', vA, lm) for lm in ('Latin', 'Italian')]
JOBS += [('NONSENSE self-citation', neg_sc, 'Latin'), ('NONSENSE grille', neg_gr, 'Latin')]
if len(ARGS) > 3:                      # replication: same texts, different search seed
    R = np.random.default_rng(int(ARGS[3]))
for j, (name, pg, lm) in enumerate(JOBS):
    if j % NPARTS == PART:
        run_mix(name, pg, lm)
