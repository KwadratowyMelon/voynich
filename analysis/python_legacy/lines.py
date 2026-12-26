import sys, collections, random
sys.argv = ['vms', sys.argv[1]]
src = open('vms.py').read().split('# ---------------------------------------------------------------- run')[0]
exec(src)
rng = random.Random(1)
pages = parse_zl(f'{D}/ZL3b-n.txt')
body = []   # (page, words) for paragraph lines that do NOT start a paragraph
for p in pages:
    for l in p['lines']:
        ws = [w for w in l['words'] if w]
        if l['type'] == 'P' and l['pos'] not in '@*' and len(ws) >= 3:
            body.append((p['folio'], ws))
real = line_effect([ws for _, ws in body])
# null: shuffle words among the non-first lines of the same page, keeping line lengths
nulls = []
for _ in range(20):
    out = []
    bypage = collections.defaultdict(list)
    for f, ws in body: bypage[f].append(ws)
    for f, ls in bypage.items():
        pool = [w for l in ls for w in l]; rng.shuffle(pool); i = 0
        for l in ls: out.append(pool[i:i+len(l)]); i += len(l)
    nulls.append(line_effect(out))
import numpy as np
n = np.array(nulls)
print(f'non-paragraph-initial lines: {len(body)}; Cramer V first-letter {real[0]:.3f} last-letter {real[1]:.3f}')
print(f'within-page shuffle null: first {n[:,0].mean():.3f} (max {n[:,0].max():.3f}), last {n[:,1].mean():.3f} (max {n[:,1].max():.3f})')
fst = collections.Counter(ws[0][0] for _, ws in body); mid = collections.Counter(w[0] for _, ws in body for w in ws[1:-1]); lst = collections.Counter(ws[-1][-1] for _, ws in body); midl = collections.Counter(w[-1] for _, ws in body for w in ws[1:-1])
F, M, L, ML = sum(fst.values()), sum(mid.values()), sum(lst.values()), sum(midl.values())
print('line-initial over-representation (first glyph: share at line start vs mid-line):')
for c, _ in sorted(fst.items(), key=lambda kv: -(kv[1]/F)/max(mid[kv[0]]/M, 1e-4))[:6]:
    print(f'   {c}: {fst[c]/F:.1%} vs {mid[c]/M:.1%}')
print('line-final over-representation (last glyph):')
for c, _ in sorted(lst.items(), key=lambda kv: -(kv[1]/L)/max(midl[kv[0]]/ML, 1e-4))[:6]:
    print(f'   {c}: {lst[c]/L:.1%} vs {midl[c]/ML:.1%}')
wl = [len(ws[0]) for _, ws in body], [len(w) for _, ws in body for w in ws[1:-1]], [len(ws[-1]) for _, ws in body]
print('mean word length first/mid/last in line: ' + ' / '.join(f'{np.mean(x):.2f}' for x in wl))
