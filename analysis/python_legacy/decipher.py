"""Fixed-key decipherment attempt with the four checks built in.
  1. fixed key   : a key is a table unit -> letter, found once on TRAIN pages, then frozen
  2. unseen pages: the frozen key is scored only on TEST pages (alternate pages, never used for fitting)
  3. one language: each run uses one language model (Latin, Italian or German, 4-gram letters)
  4. no free choices: the unit rule (glyph / word / prefix+suffix) is fixed before solving; no anagrams, no nulls
Positive controls (known Latin/Italian verbose ciphers) show the machine can break a cipher of this kind.
Usage: python decipher.py <data_dir> [quick]"""
import sys, re, math, random, collections, unicodedata
import numpy as np
DATA = sys.argv[1]
PART, NPARTS = (int(x) for x in sys.argv[2].split('/')) if len(sys.argv) > 2 else (0, 1)
sys.argv = ['vms', DATA]
exec(open(__file__.replace('decipher.py', 'vms.py')).read().split('# ---------------------------------------------------------------- run')[0])
R = np.random.default_rng(5)
K = 26
LAMBDA = 1.0
ILS = 30
TSTART = 50
AB = 'abcdefghijklmnopqrstuvwxyz'

# ---------------------------------------------------------------- language models
def letters(words):
    s = unicodedata.normalize('NFKD', ''.join(words))
    return ''.join(c for c in s if 'a' <= c <= 'z')

def build_lm(text):
    c = np.frombuffer(text.encode(), np.uint8).astype(np.int64) - 97
    cnt = [np.bincount(sum(c[i:len(c) - k + 1 + i] * K ** (k - 1 - i) for i in range(k)), minlength=K ** k).astype(float) for k in (1, 2, 3, 4)]
    p1 = (cnt[0] + .5) / (cnt[0] + .5).sum()
    def cond(k):   # P(x_k | x_1..x_{k-1}) as flat array over K**k
        num = cnt[k - 1]; ctx = np.repeat(cnt[k - 2] if k > 1 else np.array([cnt[0].sum()]), K)
        return np.divide(num, ctx, out=np.zeros_like(num), where=ctx > 0), ctx
    p2, c2 = cond(2); p3, c3 = cond(3); p4, c4 = cond(4)
    # Witten-Bell-ish fixed interpolation, falling back when the context was never seen
    P = np.tile(p1, K ** 3) * .05
    P += np.tile(p2, K ** 2) * .15
    P += np.tile(p3, K) * .30
    P += p4 * .50
    return np.log2(P + 1e-9).astype(np.float64), p1

# ---------------------------------------------------------------- unit rules (fixed in advance)
GLYPHS = ['ckh', 'cth', 'cph', 'cfh', 'ch', 'sh', 'iiin', 'iin', 'in', 'ee']
def glyph_units(w):
    out, i = [], 0
    while i < len(w):
        g = next((g for g in GLYPHS if w.startswith(g, i)), w[i]); out.append(g); i += len(g)
    return out
SUF = sorted(['aiiin', 'aiin', 'ain', 'iin', 'in', 'eedy', 'edy', 'eody', 'ody', 'dy', 'eey', 'ey', 'y', 'ol', 'al', 'or', 'ar',
              'am', 'om', 'an', 'ir', 'air', 'es', 'eol', 'eo', 'chy', 'o', 's', 'l', 'r', 'd', 'm',
              'eeedy', 'oly', 'aly', 'ary', 'ory', 'oiin', 'eeey', 'eeol'], key=len, reverse=True)
def ps_units(w):
    s = next((s for s in SUF if w.endswith(s) and len(w) > len(s)), None)
    return [w[:-len(s)] + '-', '-' + s] if s else [w]
MODELS = {'glyph': glyph_units, 'word': lambda w: [w], 'prefix+suffix': ps_units}

# ---------------------------------------------------------------- solver
SOLVER_EXE = 'D:/rust/target/release/solver.exe'
def solve(U, L, p1, iters, restarts=3):
    """Rust port of solve_py (rust/solver); same search, ~much faster. Seed drawn from R."""
    import os, subprocess, tempfile
    U = np.asarray(U, np.int64); T = int(U.max()) + 1
    d = tempfile.mkdtemp(); fi, fo = f'{d}/in.bin', f'{d}/out.bin'
    with open(fi, 'wb') as f:
        f.write(np.array([len(U), T, iters, restarts, int(R.integers(2 ** 62)), ILS], '<i8').tobytes())
        f.write(np.array([LAMBDA, TSTART], '<f8').tobytes()); f.write(U.astype('<i8').tobytes())
        f.write(np.asarray(L, '<f8').tobytes()); f.write(np.asarray(p1, '<f8').tobytes())
    subprocess.run([SOLVER_EXE, fi, fo], check=True)
    out = np.fromfile(fo, '<i8'); os.remove(fi); os.remove(fo); os.rmdir(d)
    return out[:T].astype(np.int64)

def solve_py(U, L, p1, iters, restarts=3):
    """homophonic substitution by simulated annealing: unit types -> letters, maximise 4-gram log-likelihood"""
    T = U.max() + 1; n = len(U)
    freq = np.bincount(U, minlength=T)
    order = np.argsort(U, kind='stable'); starts = np.r_[0, np.cumsum(freq)]
    aff = []
    for t in range(T):
        p = order[starts[t]:starts[t + 1]]
        e = np.unique((p[:, None] + np.arange(4)).ravel()); aff.append(e[(e >= 3) & (e < n)])
    pos = [order[starts[t]:starts[t + 1]] for t in range(T)]
    movable = np.flatnonzero(freq > 0)
    def sc(P, e):
        return L[((P[e - 3] * K + P[e - 2]) * K + P[e - 1]) * K + P[e]].sum()
    best = (-1e18, None)
    for r in range(restarts):
        # start: frequency-proportional assignment (most frequent types to most frequent letters, homophones allowed)
        key = np.zeros(T, np.int64); load = np.zeros(K)
        for t in movable[np.argsort(-freq[movable])]:
            c = int(np.argmax(p1 * n - load)) if r == 0 else int(R.integers(K)); key[t] = c; load[c] += freq[t]
        P = key[U]; tot = sc(P, np.arange(3, n))
        cnt = np.bincount(P, minlength=K).astype(float)
        def kl(c):   # letter-frequency penalty: stops degenerate 'erererer' keys
            q = c / n; m = q > 0
            return LAMBDA * n * (q[m] * np.log2(q[m] / p1[m])).sum()
        pen = kl(cnt); tot -= pen
        temps = np.geomspace(n / TSTART, 0.5, iters)
        picks = R.choice(movable, iters, p=np.sqrt(freq[movable]) / np.sqrt(freq[movable]).sum())
        newc = R.integers(K, size=iters); rnd = np.log(R.random(iters))
        for it in range(iters):
            t = picks[it]; c = newc[it]
            if c == key[t]:
                continue
            e = aff[t]; old = sc(P, e); P[pos[t]] = c
            cnt[key[t]] -= freq[t]; cnt[c] += freq[t]; npen = kl(cnt)
            d = sc(P, e) - old - (npen - pen)
            if d >= 0 or rnd[it] < d / temps[it]:
                key[t] = c; tot += d; pen = npen
            else:
                P[pos[t]] = key[t]; cnt[c] -= freq[t]; cnt[key[t]] += freq[t]
        def polish(tot, pen):
            """for every unit type try every letter, keep the best, until nothing improves"""
            improved = True
            while improved:
                improved = False
                for t in movable:
                    e = aff[t]; cur = key[t]; base = sc(P, e) - pen; bc, bd = cur, 0.0
                    for c in range(K):
                        if c == cur:
                            continue
                        P[pos[t]] = c; cnt[cur] -= freq[t]; cnt[c] += freq[t]
                        d = sc(P, e) - kl(cnt) - base
                        cnt[c] -= freq[t]; cnt[cur] += freq[t]
                        if d > bd + 1e-9:
                            bc, bd = c, d
                    P[pos[t]] = bc
                    if bc != cur:
                        cnt[cur] -= freq[t]; cnt[bc] += freq[t]; key[t] = bc; pen = kl(cnt); tot += bd; improved = True
            return tot, pen
        def swaps(tot, pen):
            """try exchanging two letters everywhere (escapes 'right vowel/consonant pattern, wrong letters' traps)"""
            allpos = np.arange(3, n); improved = True
            while improved:
                improved = False; best_s = (0.0, None)
                for a in range(K):
                    for b in range(a + 1, K):
                        if cnt[a] == 0 and cnt[b] == 0:
                            continue
                        perm = np.arange(K); perm[a], perm[b] = b, a
                        Q = perm[P]; c2 = cnt.copy(); c2[a], c2[b] = cnt[b], cnt[a]
                        d = sc(Q, allpos) - kl(c2) - tot
                        if d > best_s[0] + 1e-9:
                            best_s = (d, (a, b))
                if best_s[1]:
                    a, b = best_s[1]; perm = np.arange(K); perm[a], perm[b] = b, a
                    key[:] = perm[key]; P[:] = perm[P]; cnt[a], cnt[b] = cnt[b], cnt[a]
                    pen = kl(cnt); tot = sc(P, allpos) - pen
                    tot, pen = polish(tot, pen); improved = True
            return tot, pen
        tot, pen = polish(tot, pen)
        tot, pen = swaps(tot, pen)
        # iterated local search: kick 1/8 of the key at random, re-polish, keep only if better
        for _ in range(ILS):
            saved = (key.copy(), P.copy(), cnt.copy(), tot, pen)
            for t in R.choice(movable, max(2, len(movable) // 8), replace=False):
                c = int(R.integers(K)); cnt[key[t]] -= freq[t]; cnt[c] += freq[t]; key[t] = c; P[pos[t]] = c
            pen = kl(cnt); tot = sc(P, np.arange(3, n)) - pen
            tot, pen = polish(tot, pen); tot, pen = swaps(tot, pen)
            if tot < saved[3]:
                key[:], P[:], cnt[:] = saved[0], saved[1], saved[2]; tot, pen = saved[3], saved[4]
        if tot > best[0]:
            best = (tot, key.copy())
    return best[1]

def evaluate(key, vocab_index, pages_test, unit, L, dict_words):
    def stream(pgs):
        U = [vocab_index[u] for pg in pgs for w in pg for u in unit(w) if u in vocab_index]
        return key[np.array(U, np.int64)]
    def H(P):
        e = np.arange(3, len(P)); return -L[((P[e - 3] * K + P[e - 2]) * K + P[e - 1]) * K + P[e]].mean()
    P = stream(pages_test)
    shuffled_words = [list(R.permutation(pg)) for pg in pages_test]
    Pw = stream(shuffled_words)
    Pu = R.permutation(P)
    txt = ''.join(AB[i] for i in P); txt_u = ''.join(AB[i] for i in Pu)
    hits = sum(txt.count(w) for w in dict_words); hits_u = sum(txt_u.count(w) for w in dict_words)
    return dict(H=H(P), gain_word=H(Pw) - H(P), gain_unit=H(Pu) - H(P), dict_ratio=(hits + 1) / (hits_u + 1),
                dict_per_k=1000 * hits / len(txt), sample=txt[:160])

def run(name, pages, lm_name, model, iters):
    L, p1, dict_words = LMS[lm_name]
    unit = MODELS[model]
    train = pages[0::2]; test = pages[1::2]
    vocab = collections.Counter(u for pg in train for w in pg for u in unit(w))
    keep = [u for u, c in vocab.items() if c >= 2]
    vi = {u: i for i, u in enumerate(keep)}
    U = np.array([vi[u] for pg in train for w in pg for u in unit(w) if u in vi], np.int64)
    key = solve(U, L, p1, iters, restarts=RESTARTS)
    ev_tr = evaluate(key, vi, train, unit, L, dict_words)
    ev = evaluate(key, vi, test, unit, L, dict_words)
    print(f"{name:28}{lm_name:8}{model:14}{len(keep):6} | train H {ev_tr['H']:.2f} | TEST H {ev['H']:.2f}  gain(word order) {ev['gain_word']:+.3f}"
          f"  gain(all order) {ev['gain_unit']:+.3f}  dict hits/1000ch {ev['dict_per_k']:5.1f} (x{ev['dict_ratio']:.2f} vs shuffled)", flush=True)
    print(f"{'':28}test sample: {ev['sample']}", flush=True)
    return ev

# ---------------------------------------------------------------- data
lat_w = gutenberg_words(f'{DATA}/pg218.txt'); ita_w = gutenberg_words(f'{DATA}/pg1012.txt'); ger_w = gutenberg_words(f'{DATA}/pg2229.txt')
def lm_entry(words):
    L, p1 = build_lm(letters(words))
    top = [w for w, c in collections.Counter(w for w in (letters([x]) for x in words) if len(w) >= 5).most_common(400)]
    return L, p1, top
half_l = len(lat_w) // 2; cut_i = int(len(ita_w) * .7)
LMS = {'Latin': lm_entry(lat_w), 'Italian': lm_entry(ita_w), 'German': lm_entry(ger_w),
       'Lat-1st': lm_entry(lat_w[:half_l]), 'Ita-70%': lm_entry(ita_w[:cut_i])}

pages = parse_zl(f'{DATA}/ZL3b-n.txt')
vB = [[w for l in p['lines'] if l['type'] == 'P' for w in l['words'] if w] for p in pages if p['v'].get('L') == 'B']
vA = [[w for l in p['lines'] if l['type'] == 'P' for w in l['words'] if w] for p in pages if p['v'].get('L') == 'A']
vB = [p for p in vB if p]; vA = [p for p in vA if p]
PG = 278
def paginate(tokens):
    return [tokens[i:i + PG] for i in range(0, len(tokens), PG)]

PRE = ['qo', 'o', 'ch', 'sh', 'qok', 'ok', 'ot', 'd', 's', 'y', 'cth', 'ckh', 'qot', 'l', 'r', 'k', 't', 'p', 'chk', 'f', 'cph', 'yk', 'yt', 'sch', 'lch', 'dch',
       'qokch', 'okch', 'otch', 'qotch', 'ych', 'tch', 'qoch', 'olk', 'olch', 'sk', 'st', 'sp', 'dk', 'yp', 'op', 'of']
SUFS = ['edy', 'dy', 'aiin', 'ar', 'ol', 'y', 'eey', 'al', 'or', 'ain', 'eedy', 'ey', 'iin', 'am', 'eody', 'ody', 'chy', 'air', 'es', 'om', 'an', 'eo', 'ir', 'eol', 'aiiin', 'd',
        'in', 's', 'l', 'r', 'm', 'o', 'eeedy', 'oly', 'aly', 'ary', 'ory', 'oiin', 'eeey', 'eeol']
def homophone_table(freq, pool, hom):
    """letter -> list of units; with hom=True the 4 commonest letters get 3 units, the next 6 get 2 (Naibbe-like dice choice)"""
    n_units = [3 if hom and k < 4 else 2 if hom and k < 10 else 1 for k in range(len(freq))]
    it = iter(pool[:26] + pool[26:]); tab = {}
    first = {c: pool[k] for k, c in enumerate(freq)}
    extra = iter(pool[26:])
    for k, c in enumerate(freq):
        tab[c] = [first[c]] + [next(extra) for _ in range(n_units[k] - 1)]
    return tab

def verbose2(plain_words, n, homophones=False):
    """test cipher: every cipher word = 2 plaintext letters (prefix unit + suffix unit); each unit = exactly one letter.
    Tokens are kept only in forms the fixed unit rule splits back correctly."""
    lt = letters(plain_words); freq = [c for c, _ in collections.Counter(lt).most_common()]
    P, S = homophone_table(freq, PRE, homophones), homophone_table(freq, SUFS, homophones)
    out = []
    for i in range(0, min(len(lt) - 1, 2 * n), 2):
        a, b = lt[i], lt[i + 1]
        combos = [(p, q) for p in P[a] for q in S[b] if ps_units(p + q) == [p + '-', '-' + q]]
        p, q = combos[int(R.integers(len(combos)))] if combos else (P[a][0], S[b][0])
        out.append(p + q)
    return out

def word_cipher(plain_words, n, voy_words):
    """test cipher for the word model: every cipher word = 1 plaintext letter, homophonic (3/2/1 words per letter)"""
    lt = letters(plain_words)[:n]; freq = [c for c, _ in collections.Counter(lt).most_common()]
    T = homophone_table(freq, voy_words, True)
    return [T[c][int(R.integers(len(T[c])))] for c in lt]

N_TOK = sum(map(len, vB))
pos_lat = paginate(verbose2(lat_w[half_l:], N_TOK))
pos_ita = paginate(verbose2(ita_w[cut_i:], N_TOK))
homo_ita = paginate(verbose2(ita_w[cut_i:], N_TOK, homophones=True))
homo_lat = paginate(verbose2(lat_w[half_l:], N_TOK, homophones=True))
_topB = [w for w, _ in collections.Counter(w for pg in vB for w in pg).most_common(60)]
word_ita = paginate(word_cipher(ita_w[cut_i:], N_TOK, _topB))
word_lat = paginate(word_cipher(lat_w[half_l:], N_TOK, _topB))
def glyph_cipher(plain_words, n):
    """test cipher for the glyph model: Latin letters written one-for-one as Voynich glyph groups, random word breaks"""
    units = ['ckh', 'cth', 'cph', 'cfh', 'ch', 'sh', 'iiin', 'iin', 'in', 'ee', 'a', 'o', 'd', 'y', 'k', 't', 'p', 'f', 'l', 'r', 's', 'q', 'm', 'g', 'x', 'v']
    lt = letters(plain_words); fr = [c for c, _ in collections.Counter(lt).most_common()]
    mp = {c: units[i] for i, c in enumerate(fr)}; toks, i = [], 0
    while i < len(lt) and len(toks) < n:
        k = int(R.integers(2, 6)); toks.append(''.join(mp[c] for c in lt[i:i + k])); i += k
    return toks
glyph_lat = paginate(glyph_cipher(lat_w[half_l:], N_TOK))

ITERS, RESTARTS = 60000, 8   # upgraded: 8 annealing starts, each followed by 30 rounds of kick + polish + letter swaps (breaks the homophonic Latin test)

# negative controls: meaningless but Voynich-like text through the identical pipeline
exec('\n'.join(l for l in open(__file__.replace('decipher.py', 'generator.py')).read().split('N = 20000')[0].splitlines() if not l.startswith('exec(')))
neg_sc = paginate([w for l in generate(N_TOK, 8, 0.7, 0.15, 0.03, Blines[:40]) for w in l][:N_TOK])
neg_gr = paginate(grille_gen(B, N_TOK))

JOBS = [('CONTROL Latin 2-letter', pos_lat, 'Lat-1st', 'prefix+suffix'),
        ('CONTROL Italian 2-letter', pos_ita, 'Ita-70%', 'prefix+suffix'),
        ('CONTROL Latin homophonic', homo_lat, 'Lat-1st', 'prefix+suffix'),
        ('CONTROL Italian homophonic', homo_ita, 'Ita-70%', 'prefix+suffix'),
        ('CONTROL Latin word-homoph', word_lat, 'Lat-1st', 'word'),
        ('CONTROL Italian word-homoph', word_ita, 'Ita-70%', 'word'),
        ('CONTROL Latin glyph-subst', glyph_lat, 'Lat-1st', 'glyph')]
JOBS += [('NONSENSE self-citation', neg_sc, 'Latin', m) for m in ('glyph', 'prefix+suffix', 'word')]
JOBS += [('NONSENSE grille', neg_gr, 'Latin', 'prefix+suffix')]
JOBS += [('VOYNICH B', vB, lm, m) for lm in ('Latin', 'Italian', 'German') for m in ('glyph', 'prefix+suffix', 'word')]
JOBS += [('VOYNICH A', vA, lm, m) for lm in ('Latin', 'Italian') for m in ('glyph', 'prefix+suffix', 'word')]
print(f'{"text":28}{"LM":8}{"units":14}{"types":>6} | bits/char under the LM (lower = more language-like); gains = how much worse the SAME key scores once order is shuffled')
for i, (name, pg, lm, m) in enumerate(JOBS):
    if i % NPARTS == PART:
        run(name, pg, lm, m, ITERS)
