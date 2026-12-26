"""Run-to-run spread of the Round 4b solver: same text, same train/test split, different search seeds.
Voynich B as Latin under the glyph and start+ending rules, 5 seeds each; self-citation nonsense, 3 seeds each.
Usage: python spread.py <data_dir> k/16"""
import sys
ARGS = sys.argv[:]
sys.argv = ['decipher.py', ARGS[1]]
__file__ = __file__.replace('spread.py', 'decipher.py')
exec(open(__file__).read().split("JOBS = ")[0])
PART, NPARTS = (int(x) for x in ARGS[2].split('/'))
JOBS = [('VOYNICH B', vB, 'Latin', m, s) for m in ('glyph', 'prefix+suffix') for s in (101, 102, 103, 104, 105)]
JOBS += [('NONSENSE self-citation', neg_sc, 'Latin', m, s) for m in ('glyph', 'prefix+suffix') for s in (101, 102, 103)]
for i, (name, pg, lm, m, seed) in enumerate(JOBS):
    if i % NPARTS == PART:
        R = np.random.default_rng(seed)          # only the search (and the test shuffle) changes; data and split do not
        run(f'{name} seed {seed}', pg, lm, m, ITERS)
