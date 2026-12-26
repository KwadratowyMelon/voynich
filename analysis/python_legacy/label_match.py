"""Label test on plants drawn twice (Stolfi, 'Repeated plant drawings', note 091): does a pharma plant label
reappear in the text of the herbal page that shows the same plant? Usage: python label_match.py <data_dir>"""
import sys, random
import numpy as np
sys.argv = ['vms', sys.argv[1]]
exec(open(__file__.replace('label_match.py', 'vms.py')).read().split('# ---------------------------------------------------------------- run')[0])
rng = random.Random(3)
pages = parse_zl(f'{D}/ZL3b-n.txt')
by = {p['folio']: p for p in pages}
text = {f: [w for l in p['lines'] if l['type'] == 'P' for w in l['words'] if w] for f, p in by.items()}
plant_labels = lambda f: {w for l in by[f]['lines'] if l['type'] == 'L' for w in l['words'] if w}
herbal = [f for f, p in by.items() if p['v'].get('I') == 'H' and text[f]]

# herbal folio -> pharma panel (Stolfi's naming; f89v3 has no ZL panel of that name, so both f89v panels are used)
PAIRS = [('f1v', ['f102r1']), ('f18v', ['f102r2']), ('f19r', ['f102v1']), ('f23r', ['f102r2']), ('f37v', ['f102r1']),
         ('f32v', ['f102r2']), ('f47v', ['f102r2']), ('f48r', ['f89v1', 'f89v2']), ('f48v', ['f89v1', 'f89v2'])]
WHOLE = {'f102': ['f102r1', 'f102r2', 'f102v1', 'f102v2'], 'f89': ['f89r1', 'f89r2', 'f89v1', 'f89v2']}

def hits(labels, folio, fuzzy):
    ws = text[folio]
    return sum(any(w == x or (fuzzy and len(w) >= 4 and min(len(w), len(x)) >= 4 and lev(w, x) == 1) for x in ws) for w in labels)

for scope in ('panel', 'whole folio'):
    for fuzzy in (False, True):
        real, null = 0, []
        sets = []
        for h, panels in PAIRS:
            if scope == 'whole folio':
                panels = WHOLE['f102' if panels[0].startswith('f102') else 'f89']
            labs = set().union(*(plant_labels(p) for p in panels if p in by))
            sets.append(labs)
            real += hits(labs, h, fuzzy)
        table = [{f: hits(labs, f, fuzzy) for f in herbal} for labs in sets]   # every label set vs every herbal page
        for _ in range(5000):
            null.append(sum(t[rng.choice(herbal)] for t in table))
        null = np.array(null)
        print(f'{scope:12} {"exact" if not fuzzy else "exact or 1 edit":16}: matched herbal pages contain {real:2} label words; '
              f'random herbal pages {null.mean():.1f} on average; p(random >= matched) = {(null >= real).mean():.2f}  '
              f'[{sum(len(s) for s in sets)} labels tested]')
