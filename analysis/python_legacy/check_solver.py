"""Check rust/solver against decipher.solve_py: same objective, same or better keys, much faster.
Usage: python check_solver.py <data_dir>"""
import sys, time, subprocess, os
DATA = sys.argv[1]
src = open(__file__.replace('check_solver.py', 'decipher.py')).read().split("\nJOBS = [")[0]
sys.argv = ['decipher.py', DATA]; __file__ = __file__.replace('check_solver.py', 'decipher.py')
exec(src)

def setup(pages, lm, model):
    L, p1, dw = LMS[lm]; unit = MODELS[model]; train = pages[0::2]
    vocab = collections.Counter(u for pg in train for w in pg for u in unit(w))
    vi = {u: i for i, u in enumerate(u for u, c in vocab.items() if c >= 2)}
    U = np.array([vi[u] for pg in train for w in pg for u in unit(w) if u in vi], np.int64)
    return U, L, p1, vi, unit, dw

def objective(key, U, L, p1):   # exactly what solve_py maximises
    P = key[U]; e = np.arange(3, len(P)); n = len(P)
    q = np.bincount(P, minlength=K) / n; m = q > 0
    return L[((P[e-3]*K+P[e-2])*K+P[e-1])*K+P[e]].sum() - LAMBDA * n * (q[m]*np.log2(q[m]/p1[m])).sum()

def rust(U, L, p1, iters, restarts, seed):
    T = int(U.max()) + 1
    with open('chk_in.bin', 'wb') as f:
        f.write(np.array([len(U), T, iters, restarts, seed, ILS], '<i8').tobytes()); f.write(np.array([LAMBDA, TSTART], '<f8').tobytes())
        f.write(U.astype('<i8').tobytes()); f.write(np.asarray(L, '<f8').tobytes()); f.write(np.asarray(p1, '<f8').tobytes())
    subprocess.run([SOLVER_EXE, 'chk_in.bin', 'chk_out.bin'], check=True)
    raw = open('chk_out.bin', 'rb').read(); os.remove('chk_in.bin'); os.remove('chk_out.bin')
    return np.frombuffer(raw[:8*T], '<i8').astype(np.int64), np.frombuffer(raw[8*T:], '<f8')[0]

for name, pg, lm, model in [('CONTROL Latin homophonic', homo_lat, 'Lat-1st', 'prefix+suffix'),
                            ('CONTROL Latin glyph-subst', glyph_lat, 'Lat-1st', 'glyph'),
                            ('VOYNICH B', vB, 'Latin', 'prefix+suffix')]:
    U, L, p1, vi, unit, dw = setup(pg, lm, model)
    t = time.time(); kr, sr = rust(U, L, p1, ITERS, RESTARTS, 1); tr = time.time() - t
    assert abs(sr - objective(kr, U, L, p1)) < 1e-6 * abs(sr), (sr, objective(kr, U, L, p1))   # Rust scores keys exactly as Python does
    ev = evaluate(kr, vi, pg[1::2], unit, L, dw)
    print(f"{name:26} RUST full ({ITERS}x{RESTARTS}): {tr:6.1f}s  objective {sr:12.1f}  TEST H {ev['H']:.2f} gain(word) {ev['gain_word']:+.3f}  {ev['sample'][:60]}", flush=True)
    t = time.time(); kp = solve_py(U, L, p1, ITERS, restarts=1); tp = time.time() - t
    print(f"{'':26} PY   1 restart        : {tp:6.1f}s  objective {objective(kp, U, L, p1):12.1f}  -> Python full ~{tp*RESTARTS/60:.0f} min, speed-up ~{tp*RESTARTS/tr:.0f}x", flush=True)
