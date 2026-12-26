"""Nulls-at-line-edges test with the four checks built in.
Hypothesis: some glyphs or words at line edges are padding that stands for nothing (line-final -m, line-initial and
paragraph-initial gallows, or whole filler words). The padding is removed by a FIXED rule before solving, then the
validated Round 4b solver runs as usual:
  N1 (edge glyphs): drop a leading gallows (p f t k cph cfh cth ckh) from line-first and paragraph-first words, and a
                    final m from line-last words
  N2 (edge words) : drop every line-first, paragraph-first and line-last word
Rules are chosen from the Round 1 line statistics before any solving; no freedom is left to the solver.
Known ciphers padded the same way are solved with and without the rule.
Usage: python nulls.py <data_dir> [k/n]"""
import sys
ARGS = sys.argv[:]
__file__ = __file__.replace('nulls.py', 'linepos.py')
exec(open(__file__).read().split("JOBS = [")[0])
evaluate = _evaluate                     # no tags after stripping: the ordinary within-page shuffle is the fair null
GALLOWS = ('ckh', 'cth', 'cph', 'cfh', 'k', 't', 'p', 'f')

def split_tag(w):
    return w.split('|', 1)

def rule_n1(tp):
    out = []
    for pg in tp:
        o = []
        for w in pg:
            c, b = split_tag(w)
            if c in '^F':
                g = next((g for g in GALLOWS if b.startswith(g) and len(b) > len(g)), '')
                b = b[len(g):]
            if c == '$' and b.endswith('m') and len(b) > 1:
                b = b[:-1]
            o.append(b)
        out.append(o)
    return out

def rule_n2(tp):
    return [[split_tag(w)[1] for w in pg if split_tag(w)[0] == 'm'] for pg in tp]

def no_rule(tp):
    return [[split_tag(w)[1] for w in pg] for pg in tp]

def padded_cipher(plain_words, layout, kind):
    """known-answer test in Voynich B's own lines. kind 'glyph': Latin-style glyph cipher, and each line-first or
    paragraph-first word gets a null leading gallows (p f t k) with chance 0.6, each line-last word a null final m with
    chance 0.6. kind 'verbose': 2-letter verbose cipher whose line-first, paragraph-first and line-last words are all
    filler (random Voynich B words that carry no letters)."""
    lt = letters(plain_words); fr = [c for c, _ in collections.Counter(lt).most_common()]
    gl = dict(zip(fr, GLYPH26)); P, S = homophone_table(fr, PRE, False), homophone_table(fr, SUFS, False)
    filler = [w for pg in vB for w in pg]
    out, i = [], 0
    for pg in layout:
        opg = []
        for ps_, ws in pg:
            for c in line_classes(ps_, len(ws)):
                if kind == 'verbose' and c != 'm':
                    w = filler[int(R.integers(len(filler)))]
                elif kind == 'verbose':
                    a, b = lt[i:i + 2]; i += 2
                    combos = [(p, q) for p in P[a] for q in S[b] if ps_units(p + q) == [p + '-', '-' + q]]
                    p, q = combos[0] if combos else (P[a][0], S[b][0]); w = p + q
                else:
                    k = int(R.integers(2, 6)); w = ''.join(gl[ch] for ch in lt[i:i + k]); i += k
                    if c in '^F' and R.random() < 0.6:
                        w = 'pftk'[int(R.integers(4))] + w
                    if c == '$' and R.random() < 0.6:
                        w += 'm'
                if w:
                    opg.append(c + '|' + w)
        out.append(opg)
        if i >= len(lt) - 10:
            break
    return out

pad_lat = padded_cipher(lat_w[half_l:], LB, 'glyph')
pad_ita = padded_cipher(ita_w[cut_i:], LB, 'verbose')
if PART == 0:
    for nm, tp in (('Voynich B', TB), ('Voynich A', TA)):
        n0 = sum(map(len, tp)); g0 = sum(len(w) for pg in no_rule(tp) for w in pg)
        g1 = sum(len(w) for pg in rule_n1(tp) for w in pg); n2 = sum(map(len, rule_n2(tp)))
        print(f"{nm}: N1 removes {g0 - g1} glyphs ({(g0 - g1) / g0:.1%} of all); N2 removes {n0 - n2} of {n0} words ({(n0 - n2) / n0:.0%})")
JOBS = [('CONTROL Latin glyph+edge nulls  N1', rule_n1(pad_lat), 'Lat-1st', 'glyph'),
        ('CONTROL Latin glyph+edge nulls  none', no_rule(pad_lat), 'Lat-1st', 'glyph'),
        ('CONTROL Italian 2-letter+fillers N2', rule_n2(pad_ita), 'Ita-70%', 'prefix+suffix'),
        ('CONTROL Italian 2-letter+fillers none', no_rule(pad_ita), 'Ita-70%', 'prefix+suffix'),
        ('NONSENSE self-citation N1', rule_n1(neg_lines), 'Latin', 'glyph'),
        ('NONSENSE self-citation N2', rule_n2(neg_lines), 'Latin', 'prefix+suffix')]
for nm, tp, lms in (('VOYNICH B', TB, ('Latin', 'Italian')), ('VOYNICH A', TA, ('Latin',))):
    JOBS += [(f'{nm} {r}', f(tp), lm, m) for lm in lms for r, f in (('N1', rule_n1), ('N2', rule_n2)) for m in ('glyph', 'prefix+suffix')]
for i, (name, pg, lm, m) in enumerate(JOBS):
    if i % NPARTS == PART:
        run(name, pg, lm, m, ITERS)
        pickle.dump(LAST_KEY, open(os.path.join(DATA, '..', f"nullkey_{i}.pkl"), 'wb'))
