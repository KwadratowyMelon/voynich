"""Round 19: does the word-junction habit explain the decipherment residue (+0.08 on Voynich, +0.004 on nonsense)?
Runs the Round 4b solver (now the Rust port) on the best-fitting Round 18 generator text with the junction
habit (the no-habit copy generator already scored +0.004 in Round 16), and on Voynich B again for a same-solver reference. Glue only; the search runs in rust/solver.
Usage: python residue.py <data_dir> <text_prefix> k/n   (text_prefix as given to rust/junction)"""
import sys
ARGS = sys.argv[:]
sys.argv = ['decipher.py', ARGS[1]]
__file__ = __file__.replace('residue.py', 'decipher.py')
exec(open(__file__).read().split("JOBS = ")[0])
PART, NPARTS = (int(x) for x in ARGS[3].split('/'))
gen = {h: paginate([w for l in open(f'{ARGS[2]}_{h}.txt') for w in l.split()][:N_TOK]) for h in ('junction',)}
JOBS = [(f'GENERATOR {h}', gen[h], m, s) for h in gen for m in ('glyph', 'prefix+suffix') for s in (101, 102, 103)]
JOBS += [('VOYNICH B', vB, m, s) for m in ('glyph', 'prefix+suffix') for s in (101, 102, 103)]
for i, (name, pg, m, seed) in enumerate(JOBS):
    if i % NPARTS == PART:
        R = np.random.default_rng(seed)
        run(f'{name} seed {seed}', pg, 'Latin', m, ITERS)
