"""Counting only. (1) Per scribe (Davis' hands, the transcription's $H): do the line-unit effect and the line-edge
forms hold for every hand? A habit of one scribe would point to scribal convention; a property of all hands points
to the system. (2) Zodiac labels' o-: is the remainder an ordinary word (article-like prefix)?
Usage: python hands.py <data_dir>"""
import sys, collections, math
import numpy as np
ARGS = sys.argv[:]
sys.argv = ['linepos.py', ARGS[1], '99/100']
__file__ = __file__.replace('hands.py', 'linepos.py')
exec(open(__file__).read().split("\nJOBS = [")[0])

def mi(ps):
    c = collections.Counter(ps); n = len(ps); a = collections.Counter(x for x, _ in ps); b = collections.Counter(y for _, y in ps)
    return sum(k / n * math.log2(k * n / (a[x] * b[y])) for (x, y), k in c.items())
def excess(ps, reps=30):
    xs = [x for x, _ in ps]; ys = [y for _, y in ps]
    return mi(ps) - np.mean([mi(list(zip(xs, R.permutation(ys)))) for _ in range(reps)])

print("1. per scribe (paragraph text only)")
print(f"{'hand':6}{'lang':5}{'words':>7}{'lines':>7} | {'junction inside':>16}{'across':>8} | {'line-first p-':>14}{'mid p-':>7} | {'line-last -am':>14}{'mid -am':>8}")
for h in '12345':
    for L in 'AB':
        lay = [[(l['pos'] == '@', [w for w in l['words'] if w]) for l in p['lines'] if l['type'] == 'P' and any(l['words'])]
               for p in pages if p['v'].get('H') == h and p['v'].get('L') == L]
        lines = [ws for pg in lay for _, ws in pg if ws]
        if sum(map(len, lines)) < 800:
            continue
        ins = [(glyph_units(a)[-1], glyph_units(b)[0]) for l in lines for a, b in zip(l, l[1:])]
        acr = []
        for pg in lay:
            for (p0, a), (p1, b) in zip(pg, pg[1:]):
                if a and b and not p1:
                    acr.append((glyph_units(a[-1])[-1], glyph_units(b[0])[0]))
        ins = [ins[i] for i in R.choice(len(ins), len(acr), replace=False)]
        long_ = [l for l in lines if len(l) >= 4]
        first = [l[0] for l in long_]; last = [l[-1] for l in long_]; mid = [w for l in long_ for w in l[1:-1]]
        print(f"{h:6}{L:5}{sum(map(len, lines)):7}{len(lines):7} | {excess(ins):16.3f}{excess(acr):8.3f} | "
              f"{np.mean([w.startswith('p') for w in first]):14.1%}{np.mean([w.startswith('p') for w in mid]):7.1%} | "
              f"{np.mean([w.endswith('am') for w in last]):14.1%}{np.mean([w.endswith('am') for w in mid]):8.1%}")

print("\n2. o- in zodiac labels: is what follows o- an ordinary paragraph word?")
import re
def clean(t):
    t = re.sub(r'<[^>]*>', '', t); t = re.sub(r'\[([^:\]]*):[^\]]*\]', r'\1', t); t = re.sub(r'[{}?!*]', '', t)
    return [w for w in re.split(r'[.,\s]+', t) if w and re.fullmatch('[a-z]+', w)]
info, cur, labs = {}, None, collections.defaultdict(list)
for raw in open(f'{DATA}/ZL3b-n.txt', encoding='latin-1'):
    m = re.match(r'<(f\w+)>\s+<!(.*)>', raw)
    if m:
        cur = m.group(1); info[cur] = dict(re.findall(r'\$(\w)=(\S)', m.group(2))); continue
    m = re.match(r'<(f\w+)\.(\d+),(.)(L\w*)>\s*(.*)', raw)
    if m and cur and clean(m.group(5)):
        labs['zodiac' if info[cur].get('I') == 'Z' else 'other'].append(clean(m.group(5))[0])
para = [w for p in pages for l in p['lines'] if l['type'] == 'P' for w in l['words'] if w]
vocab = collections.Counter(para)
for nm, ws in (('zodiac labels', labs['zodiac']), ('other labels', labs['other']), ('paragraph words', para)):
    o = [w for w in ws if w.startswith('o') and len(w) > 2]
    hit = np.mean([vocab[w[1:]] >= 3 for w in o]); whole = np.mean([vocab[w] >= 3 for w in o])
    print(f"  {nm:16} o-words {len(o):6}: remainder after o- is a paragraph word (seen 3+ times) {hit:.0%}; the o-word itself is {whole:.0%}")
