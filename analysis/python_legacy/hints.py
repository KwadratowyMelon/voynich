"""Is any single glyph -> letter assignment stable? And which glyphs behave like vowels (Sukhotin's algorithm, no language assumed)?
Usage: python hints.py <data_dir>"""
import sys, collections
import numpy as np
ARGS = sys.argv[:]
ONLY = ARGS[2] if len(ARGS) > 2 else None
sys.argv = ['decipher.py', ARGS[1]]
__file__ = __file__.replace('hints.py', 'decipher.py')
exec(open(__file__).read().split("JOBS = ")[0])

def sukhotin(words, unit):
    """classic vowel finder: vowels are the symbols that most often stand next to other (consonant) symbols"""
    seqs = [unit(w) for w in words]
    syms = sorted({u for s in seqs for u in s})
    ix = {u: i for i, u in enumerate(syms)}; M = np.zeros((len(syms), len(syms)))
    for s in seqs:
        for a, b in zip(s, s[1:]):
            if a != b:
                M[ix[a], ix[b]] += 1; M[ix[b], ix[a]] += 1
    sums = M.sum(1); vowel = np.zeros(len(syms), bool)
    while True:
        cand = np.where(~vowel, sums, -np.inf); i = int(np.argmax(cand))
        if cand[i] <= 0:
            break
        vowel[i] = True; sums -= 2 * M[:, i]
    freq = collections.Counter(u for s in seqs for u in s)
    return sorted([u for u in syms if vowel[ix[u]]], key=lambda u: -freq[u])

flat = lambda pages_: [w for pg in pages_ for w in pg]
if not ONLY:
  print('1. Sukhotin vowels (most frequent first):')
  for name, ws, unit in [('Latin (letters)', lat_w[:30000], lambda w: list(letters([w]))), ('Italian (letters)', ita_w[:30000], lambda w: list(letters([w]))),
                         ('Voynich B (glyph groups)', flat(vB), glyph_units), ('Voynich A (glyph groups)', flat(vA), glyph_units),
                         ('nonsense self-citation', flat(neg_sc), glyph_units), ('nonsense grille', flat(neg_gr), glyph_units)]:
      print(f'   {name:26} {" ".join(sukhotin(ws, unit))}')

print('\n2. Is any glyph -> letter assignment stable? (glyph model, 6 independent solves per text)')
VOW = set('aeiouy')
def keys_for(pages_, lm, runs=6):
    L, p1, _ = LMS[lm]; train = pages_[0::2]
    vocab = collections.Counter(u for pg in train for w in pg for u in glyph_units(w))
    keep = [u for u, c in vocab.items() if c >= 2]; vi = {u: i for i, u in enumerate(keep)}
    U = np.array([vi[u] for pg in train for w in pg for u in glyph_units(w) if u in vi], np.int64)
    out = []
    for r in range(runs):
        globals()['R'] = np.random.default_rng(1000 + r)
        out.append(solve(U, L, p1, 60000, restarts=1))
    return keep, vocab, np.array(out)
for name, pg, lm in [('KNOWN Latin glyph cipher', glyph_lat, 'Lat-1st'), ('Voynich B', vB, 'Latin'), ('Voynich B', vB, 'Italian'),
                     ('nonsense self-citation', neg_sc, 'Latin'), ('nonsense grille', neg_gr, 'Latin')]:
    if ONLY and ONLY not in name:
        continue
    keep, vocab, K_ = keys_for(pg, lm)
    top = sorted(range(len(keep)), key=lambda i: -vocab[keep[i]])[:12]
    letter_agree = np.mean([collections.Counter(K_[:, i]).most_common(1)[0][1] / len(K_) for i in top])
    vc_agree = np.mean([max(np.mean([AB[k] in VOW for k in K_[:, i]]), 1 - np.mean([AB[k] in VOW for k in K_[:, i]])) for i in top])
    print(f'   {name:26}{lm:8} same letter in {letter_agree:.0%} of runs, same vowel/consonant class in {vc_agree:.0%} (12 commonest units)')
    print('      ' + '  '.join(f"{keep[i]}={''.join(AB[k] for k in K_[:, i])}" for i in top))
