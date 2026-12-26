"""Zodiac labels (counting only): do the ~30 nymph labels per month behave like day names or numbers?
If they named days 1..30 (in any notation), the same few forms would recur month after month at the same place in
the ring sequence. Tests:
  1. recurrence: how many label forms occur on 2+ zodiac pages, against labels from the other sections
  2. alignment: are labels at the same relative position in two different months more alike (1 - normalized edit
     distance) than labels at different positions? Null: shuffle labels within each page (1000 times)
Usage: python zodiac.py <data_dir>"""
import sys, re, collections
import numpy as np
DATA = sys.argv[1]
rng = np.random.default_rng(3)

def clean(t):
    t = re.sub(r'<[^>]*>', '', t); t = re.sub(r'\[([^:\]]*):[^\]]*\]', r'\1', t); t = re.sub(r'[{}?!*]', '', t)
    return [w for w in re.split(r'[.,\s]+', t) if w and re.fullmatch('[a-z]+', w)]

pages, cur, info = collections.defaultdict(list), None, {}
for raw in open(f'{DATA}/ZL3b-n.txt', encoding='latin-1'):
    m = re.match(r'<(f\w+)>\s+<!(.*)>', raw)
    if m:
        cur = m.group(1); info[cur] = dict(re.findall(r'\$(\w)=(\S)', m.group(2))); continue
    m = re.match(r'<(f\w+)\.(\d+),(.)(L\w*)>\s*(.*)', raw)
    if m and cur:
        ws = clean(m.group(5))
        if ws:
            pages[cur].append(ws[0])
zod = {p: ls for p, ls in pages.items() if info.get(p, {}).get('I') == 'Z'}
other = [w for p, ls in pages.items() if info.get(p, {}).get('I') != 'Z' for w in ls]
allz = [w for ls in zod.values() for w in ls]
print(f"zodiac pages {len(zod)}, labels per page: " + ' '.join(f"{p}:{len(ls)}" for p, ls in zod.items()))
for nm, ws in (('zodiac labels', allz), ('other labels', other)):
    print(f"  {nm:14} n={len(ws):4}  start ot- {np.mean([w.startswith('ot') for w in ws]):.0%}  ok- {np.mean([w.startswith('ok') for w in ws]):.0%}"
          f"  o- {np.mean([w.startswith('o') for w in ws]):.0%}  distinct forms {len(set(ws)) / len(ws):.0%}")

# 1. recurrence across pages
cnt_pages = collections.Counter(w for ls in zod.values() for w in set(ls))
rec = [w for w, c in cnt_pages.items() if c >= 2]
print(f"\n1. label forms on 2+ zodiac pages: {len(rec)} of {len(cnt_pages)} forms: " + ', '.join(f"{w}({cnt_pages[w]})" for w in sorted(rec, key=lambda w: -cnt_pages[w])[:15]))

# 2. position alignment across months
def sim(a, b):
    n, m = len(a), len(b); d = list(range(m + 1))
    for i in range(1, n + 1):
        prev, d[0] = d[0], i
        for j in range(1, m + 1):
            prev, d[j] = d[j], min(d[j] + 1, d[j - 1] + 1, prev + (a[i - 1] != b[j - 1]))
    return 1 - d[m] / max(n, m)
P = [ls for ls in zod.values() if len(ls) >= 8]
def alignment(P):
    same, diff = [], []
    for i in range(len(P)):
        for j in range(i + 1, len(P)):
            a, b = P[i], P[j]
            for x, wa in enumerate(a):
                for y, wb in enumerate(b):
                    d = abs(x / len(a) - y / len(b)); d = min(d, 1 - d)
                    (same if d < 0.5 / max(len(a), len(b)) else diff).append(sim(wa, wb))
    return np.mean(same) - np.mean(diff)
obs = alignment(P)
null = [alignment([list(rng.permutation(ls)) for ls in P]) for _ in range(200)]
print(f"2. same-position minus other-position similarity: {obs:+.4f}; shuffled null mean {np.mean(null):+.4f} sd {np.std(null):.4f};"
      f" p = {np.mean(np.array(null) >= obs):.3f}")
