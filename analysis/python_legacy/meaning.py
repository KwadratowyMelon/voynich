"""Tests that separate 'meaningful text' from 'self-citation nonsense'. Usage: python meaning.py <data_dir>"""
import sys, collections, random
import numpy as np
sys.argv = ['vms', sys.argv[1]]
exec(open(__file__.replace('meaning.py', 'vms.py')).read().split('# ---------------------------------------------------------------- run')[0])
rng = random.Random(7)
pages = parse_zl(f'{D}/ZL3b-n.txt')
SEC = {'H': 'herbal', 'P': 'pharma', 'B': 'balneo', 'S': 'stars', 'Z': 'zodiac', 'A': 'astro', 'C': 'cosmo', 'T': 'text'}
sec = lambda p: f"{SEC.get(p['v'].get('I'), '?')}-{p['v'].get('L', '?')}"

def near(a, b):
    return a == b or (min(len(a), len(b)) >= 3 and lev(a, b) == 1)

# ---------------------------------------------------------------- 1. copy-from-above
def alignment(line_pairs):
    """Interior words only (first/last word of a line excluded: they have their own line-position rules).
    Returns P(near-match with the word at the same relative place in the line above) / P(near-match with other words of that line)."""
    al = [0, 0]; nal = [0, 0]
    for up, lo in line_pairs:
        U = up[1:-1]; L = lo[1:-1]
        if len(U) < 3 or len(L) < 3:
            continue
        for i, w in enumerate(L):
            ri = (i + .5) / len(L)
            j0 = min(range(len(U)), key=lambda j: abs((j + .5) / len(U) - ri))
            for j, u in enumerate(U):
                m = near(w, u)
                if j == j0:
                    al[0] += m; al[1] += 1
                elif abs(j - j0) >= 2:
                    nal[0] += m; nal[1] += 1
    return (al[0] / al[1]) / (nal[0] / nal[1]), al[0] / al[1], nal[0] / nal[1]

vpairs = []
for p in pages:
    ls = [[w for w in l['words'] if w] for l in p['lines'] if l['type'] == 'P']
    vpairs += list(zip(ls, ls[1:]))
r, a, n = alignment(vpairs)
print(f'1. Copy-from-above: Voynich near-match with word directly above {a:.2%}, with words elsewhere in that line {n:.2%}  -> ratio {r:.2f}')
# null: same lines, but the line above is reversed (keeps vocabulary, breaks position)
rn = alignment([(u[::-1], l) for u, l in vpairs])[0]
print(f'   null (line above reversed): ratio {rn:.2f}')
lat = gutenberg_words(f'{D}/pg218.txt'); ger = gutenberg_words(f'{D}/pg2229.txt')
lens = [len(l) for _, l in vpairs if len(l) >= 3]
for name, ws in [('Latin', lat), ('German', ger)]:
    ls = reflow(ws, lens * 3)
    print(f'   {name} (re-lined) ratio {alignment(list(zip(ls, ls[1:])))[0]:.2f}')
sc = self_citation_gen([l for l, _ in vpairs[:3]], 30000, lens)
print(f'   self-citation generator (copies from last 3 lines, no position bias) ratio {alignment(list(zip(sc, sc[1:])))[0]:.2f}')

# ---------------------------------------------------------------- 2. labels: local copy or distant name?
text_occ = collections.defaultdict(list)          # word -> list of (folio, section) of running-text occurrences
page_words = {}
for p in pages:
    ws = [w for l in p['lines'] if l['type'] == 'P' for w in l['words'] if w]
    page_words[p['folio']] = set(ws)
    for w in ws:
        text_occ[w].append((p['folio'], sec(p)))
tot_sec = collections.Counter(s for occ in text_occ.values() for _, s in occ)
T = sum(tot_sec.values())

def where(words, folio):
    """for rare words (1-6 running-text occurrences) report share of occurrences in herbal-A vs expectation"""
    hits = collections.Counter()
    for w in words:
        occ = [s for f, s in text_occ.get(w, []) if f != folio]
        if 1 <= len(occ) <= 6:
            hits.update(occ)
    return hits

lab_hits = collections.Counter(); par_hits = collections.Counter(); lab_local = [0, 0]; rnd_local = [0, 0]
folios = [p['folio'] for p in pages if page_words[p['folio']]]
for p in pages:
    if p['v'].get('I') != 'P':
        continue
    labs = [w for l in p['lines'] if l['type'] == 'L' for w in l['words'] if w]
    pars = [w for l in p['lines'] if l['type'] == 'P' for w in l['words'] if w]
    lab_hits += where(labs, p['folio'])
    par_hits += where(pars, p['folio'])
    for w in labs:                                  # is the label a near-variant of a word on its own page?
        own = page_words[p['folio']]; other = page_words[rng.choice(folios)]
        lab_local[0] += any(near(w, x) for x in own); lab_local[1] += 1
        rnd_local[0] += any(near(w, x) for x in other); rnd_local[1] += 1

print('\n2. Pharma-section labels (jars / plant parts): where do their rare text occurrences fall?')
print(f"   {'section':10}{'labels':>9}{'pharma text':>13}{'expected':>10}")
for s in sorted(tot_sec, key=lambda s: -tot_sec[s]):
    L, P_ = sum(lab_hits.values()), sum(par_hits.values())
    print(f"   {s:10}{lab_hits[s]/L:9.1%}{par_hits[s]/P_:13.1%}{tot_sec[s]/T:10.1%}")
print(f'   labels with a near-variant in their own page text {lab_local[0]/lab_local[1]:.1%} vs a random page {rnd_local[0]/rnd_local[1]:.1%}')

# herbal-page concentration: do label words that reach herbal pages land on ONE page (a plant's name) or scatter?
conc = []; null = []
herbal_folios = [p['folio'] for p in pages if p['v'].get('I') == 'H']
for p in pages:
    if p['v'].get('I') != 'P':
        continue
    for w in {w for l in p['lines'] if l['type'] == 'L' for w in l['words'] if w}:
        hf = [f for f, s in text_occ.get(w, []) if s.startswith('herbal')]
        if len(hf) >= 2:
            conc.append(len(set(hf)) / len(hf))
print(f'   label words found >=2x on herbal pages: {len(conc)}; mean distinct-pages/occurrences {np.mean(conc):.2f} (1.0 = fully scattered)')

# ---------------------------------------------------------------- 3. does the same word keep its neighbours across distant sections?
grp = collections.defaultdict(list)
for p in pages:
    grp[sec(p)] += [w for l in p['lines'] if l['type'] == 'P' for w in l['words'] if w]
print('\n3. Word-order consistency: right-neighbour profile of the same word in two sections (same word vs random other word)')
for a_, b_ in [('herbal-A', 'pharma-A'), ('balneo-B', 'stars-B'), ('herbal-B', 'stars-B'), ('herbal-A', 'stars-B')]:
    s, d, k = context_consistency(grp[a_], grp[b_])
    print(f'   {a_} vs {b_}: same word r={s:.2f}, different word r={d:.2f}  ({k} shared words)')
half = len(lat) // 2
s, d, k = context_consistency(lat[:half], lat[half:])
print(f'   Latin first half vs second half: same word r={s:.2f}, different word r={d:.2f}  ({k} shared words)')

# controls for test 3: is the carried-over word order more than the glyph rule "word ending X -> next word starts with Y"?
B = grp['balneo-B'] + grp['stars-B'] + grp['herbal-B'] + grp['text-B']
nxt = collections.defaultdict(collections.Counter)
for x, y in zip(B, B[1:]):
    nxt[x[-1]][y[0]] += 1
by_first = collections.defaultdict(list)
for w in B:
    by_first[w[0]].append(w)
def boundary_only(n):
    out = [rng.choice(B)]
    while len(out) < n:
        c = nxt[out[-1][-1]]
        g = rng.choices(list(c), list(c.values()))[0] if c else rng.choice(B)[0]
        out.append(rng.choice(by_first[g]))
    return out
ctrl = {'boundary-glyph rule only (from Voynich B)': boundary_only(len(B)),
        'self-citation generator': [w for l in self_citation_gen([l for l, _ in vpairs[:3]], len(B), lens) for w in l],
        'verbose cipher of Latin': verbose_cipher(lat, len(B))}
for name, ws in ctrl.items():
    h = len(ws) // 2
    s, d, k = context_consistency(ws[:h], ws[h:])
    print(f'   control, {name}: same word r={s:.2f}, different word r={d:.2f}  ({k} shared words)')
h = len(B) // 2
s, d, k = context_consistency(B[:h], B[h:])
print(f'   Voynich B first half vs second half: same word r={s:.2f}, different word r={d:.2f}  ({k} shared words)')
