"""Decipher with line-final -am read as an a-ending (follows Round 11), four checks built in.
Round 11 found that line-final -am stands in for -ar / -aiin / -al on the same stems. Rule, fixed in advance and
learned on TRAIN pages only: every line-last word ending in -am gets back the a-ending its stem takes most often
mid-line on train pages (the commonest of the three overall when the stem never appears). Then the Round 4b solver
runs unchanged, and is scored on TEST pages.
Known-answer check: a two-letter Italian cipher in Voynich B's lines whose line-last words merge the three letters
written -ar / -aiin / -al into -am; solved raw and with the rule.
Usage: python amfix.py <data_dir> [k/n]"""
import sys
ARGS0 = sys.argv[:]
__file__ = __file__.replace('amfix.py', 'linepos.py')
exec(open(__file__).read().split("\nJOBS = [")[0])
evaluate, solve = _evaluate, _solve       # untagged text after the rule: the ordinary shuffle is the fair null
AEND = ('ar', 'aiin', 'al')

def expand_am(tp):
    mid = collections.Counter(w.split('|', 1)[1] for pg in tp[0::2] for w in pg if w.split('|', 1)[0] != '$')
    glob = max(AEND, key=lambda e: sum(c for w, c in mid.items() if w.endswith(e)))
    out, n = [], 0
    for pg in tp:
        o = []
        for w in pg:
            c, b = w.split('|', 1)
            if c == '$' and b.endswith('am') and len(b) > 2:
                st = b[:-2]; best = max(AEND, key=lambda e: mid[st + e])
                b = st + (best if mid[st + best] else glob); n += 1
            o.append(b)
        out.append(o)
    return out, n

def raw(tp):
    return [[w.split('|', 1)[1] for w in pg] for pg in tp]

def merged_cipher(plain_words, layout):
    lt = letters(plain_words); fr = [c for c, _ in collections.Counter(lt).most_common()]
    P, S = homophone_table(fr, PRE, False), homophone_table(fr, SUFS, False)
    out, i, merged = [], 0, 0
    for pg in layout:
        opg = []
        for ps_, ws in pg:
            for c in line_classes(ps_, len(ws)):
                a, b = lt[i:i + 2]; i += 2
                combos = [(p, q) for p in P[a] for q in S[b] if ps_units(p + q) == [p + '-', '-' + q]]
                p, q = combos[0] if combos else (P[a][0], S[b][0])
                if c == '$' and q in AEND:
                    q = 'am'; merged += 1
                opg.append(c + '|' + p + q)
        out.append(opg)
        if i >= len(lt) - 10:
            break
    return out, merged

ctl, n_merged = merged_cipher(ita_w[cut_i:], LB)
ctl_fix, n_ctl = expand_am(ctl)
eB, nB = expand_am(TB); eA, nA = expand_am(TA)
if PART == 0:
    print(f"known cipher: {n_merged} line-last words merged into -am, rule rewrote {n_ctl}; "
          f"Voynich B: rule rewrote {nB} words ({nB / sum(map(len, TB)):.1%}); Voynich A: {nA} ({nA / sum(map(len, TA)):.1%})")
    ex = [(a.split('|')[1], b) for pa, pb in zip(TB, eB) for a, b in zip(pa, pb) if a.split('|')[1] != b][:12]
    print('examples (B): ' + '  '.join(f'{a}->{b}' for a, b in ex))
JOBS = [('CONTROL Ita 2-letter, -am merge, raw', raw(ctl), 'Ita-70%', 'prefix+suffix'),
        ('CONTROL Ita 2-letter, -am merge, rule', ctl_fix, 'Ita-70%', 'prefix+suffix')]
JOBS += [('VOYNICH B, -am rule', eB, lm, m) for lm in ('Latin', 'Italian', 'German') for m in ('glyph', 'prefix+suffix')]
JOBS += [('VOYNICH A, -am rule', eA, lm, m) for lm in ('Latin', 'Italian') for m in ('glyph', 'prefix+suffix')]
for i, (name, pg, lm, m) in enumerate(JOBS):
    if i % NPARTS == PART:
        run(name, pg, lm, m, ITERS)
