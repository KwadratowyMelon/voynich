"""Syllabic test with the four checks built in.
Hypothesis: the script is a syllabary. Each Voynich unit stands for one spoken syllable (several units may share one).
  1. fixed key   : a table unit -> syllable, fitted once on TRAIN pages, then frozen
  2. unseen pages: scored only on TEST pages (alternate pages)
  3. one language: a syllable-bigram model of Latin, Italian or German per run (word boundaries included)
  4. no free choices: the unit rule and the syllabification rule are fixed in advance
Scored on the decoded WORDS: share that are real words of the language, and word-order gain under the Round 5
word-bigram model (a syllable model with word boundaries cannot see word order, so it is used only to fit the key).
Two unit rules for Voynich: [chunks] = the word grammar's three zones (prefix / core / ending, from the slot regex),
[pre+suf] = the prefix+suffix split used in Rounds 4-6. Solver = the Round 5 heat-bath table solver.
Usage: python syllabic.py <data_dir> [k/n]"""
import sys, re, os, pickle, collections
import numpy as np
ARGS = sys.argv[:]
__file__ = __file__.replace('syllabic.py', 'codebook.py')
src = open(__file__).read().split("lat_n, ita_n, ger_n = norm")[0]
# the word boundary '#' is known on both sides: cipher token 0 always reads as syllable token 0, nothing else may
src = src.replace("        P = key[C].copy(); cnt", "        key[FIXC] = BOUND\n        P = key[C].copy(); cnt")
src = src.replace("            for t in R.permutation(KC):\n", "            for t in R.permutation(KC):\n                if t == FIXC:\n                    continue\n")
src = src.replace("tot[M] = -np.inf", "tot[M] = -np.inf; tot[BOUND] = -np.inf")
exec(src)
PART, NPARTS = (int(x) for x in ARGS[2].split('/')) if len(ARGS) > 2 else (0, 1)
FIXC = BOUND = 0

def syllables(w):
    """fixed rule: onset consonants + vowel group; a consonant cluster between vowels gives its last consonant to the next
    syllable (VC.CV; ch gh ph th count as one); word-final consonants close the last syllable"""
    parts = re.findall(r'[^aeiouy]*[aeiouy]+|[^aeiouy]+$', w)
    if len(parts) > 1 and not re.search('[aeiouy]', parts[-1]):
        tail = parts.pop(); parts[-1] += tail
    for i in range(1, len(parts)):
        on = re.match('[^aeiouy]*', parts[i]).end()
        keep = 2 if parts[i][max(0, on - 2):on] in ('ch', 'gh', 'ph', 'th') else 1      # digraphs stay together
        if on > keep:
            parts[i - 1] += parts[i][:on - keep]; parts[i] = parts[i][on - keep:]
    return parts

def syl_stream(words):
    return [s for w in words for s in syllables(w) + ['#']]

def syl_lm(words):
    st = syl_stream(words)
    vocab = ['#'] + [s for s, _ in collections.Counter(st).most_common(M) if s != '#'][:M - 1]
    ix = {s: i for i, s in enumerate(vocab)}
    ids = np.array([ix.get(s, M) for s in st])
    uni = np.bincount(ids, minlength=M + 1) + 0.5; p = uni / uni.sum()
    big = np.zeros((M + 1, M + 1)); np.add.at(big, (ids[:-1], ids[1:]), 1)
    row = big.sum(1, keepdims=True)
    cond = np.divide(big, row, out=np.zeros_like(big), where=row > 0)
    return np.log2(0.7 * cond + 0.3 * p[None, :]), p, vocab, ix

ZONES = [(1, 2, 3), (4, 5, 6, 7), (8, 9, 10)]
def chunk_units(w):
    m = SLOT.match(w)
    if not m:
        return [w]
    return [u for u in (''.join(m.group(g) or '' for g in z) for z in ZONES) if u] or [w]

def cipher_stream(pages, unit):
    return [u for pg in pages for w in pg for u in unit(w) + ['#']]

def run_syl(name, pages, unit, lm_name, plain_pages=None):
    LM, p, vocab, ix = LMS_S[lm_name]
    train, test = pages[0::2], pages[1::2]
    tr = cipher_stream(train, unit)
    cv = ['#'] + [u for u, _ in collections.Counter(tr).most_common(KC) if u != '#'][:KC - 1]
    ci = {u: i for i, u in enumerate(cv)}
    enc = lambda pgs: np.array([ci.get(u, KC) for u in cipher_stream(pgs, unit)])
    key = solve(enc(train), LM, p)
    tag = re.sub(r'\W+', '_', name) + '_' + lm_name
    pickle.dump((cv, key, vocab), open(os.path.join(KEYDIR, tag + '.pkl'), 'wb'))
    WLM, _, _, wix = LMS_W[lm_name]
    def words_of(Q):
        out, cur = [], ''
        for i in Q:
            if i == BOUND:
                out.append(cur); cur = ''
            else:
                cur += vocab[i] if i < M else '*'
        return out
    def score(words, shuffled):
        """word-bigram bits/word of the decoded words, and the share that are real words of the language"""
        W = np.array([wix.get(w, M) for w in words]); Ws = np.array([wix.get(w, M) for w in shuffled])
        h = -WLM[W[:-1], W[1:]].mean()
        return h, -WLM[Ws[:-1], Ws[1:]].mean() - h, np.mean([w in DICT[lm_name] for w in words])
    P = key[enc(test)]; Ps = key[enc([list(R.permutation(pg)) for pg in test])]
    dec = words_of(P); h, gain, hit = score(dec, words_of(Ps))
    upw = len(tr) / sum(map(len, train)) - 1
    line = (f"{name:36}{lm_name:9}units/word {upw:.2f} types {len(set(tr)) - 1:5} | TEST decoded words: real words {hit:.0%}"
            f"  word-order gain {gain:+.3f} bits/word")
    if plain_pages is not None:
        tp = plain_pages[1::2]
        truth = np.array([ix.get(s, M) for s in syl_stream([w for pg in tp for w in pg])])
        known = (truth < M) & (truth != BOUND)
        tw = [w for pg in tp for w in pg]; th, tgain, thit = score(tw, [w for pg in tp for w in R.permutation(pg)])
        line += (f" | true text: real {thit:.0%}, gain {tgain:+.3f} | syllables right {(P[known] == truth[known]).mean():.0%},"
                 f" words right {np.mean([a == b for a, b in zip(dec, tw)]):.0%}")
    print(line, flush=True)
    print(f"{'':36}test sample: " + ' '.join(dec[:30]), flush=True)

def syllabary_cipher(plain, homophonic):
    """known-answer test: every syllable type gets its own sign(s); homophonic: top 20 syllables 3 signs, next 40 two"""
    ranked = [s for s, _ in collections.Counter(s for w in plain for s in syllables(w)).most_common()]
    book, n = {}, 0
    for r, s in enumerate(ranked):
        k = 3 if homophonic and r < 20 else 2 if homophonic and r < 60 else 1
        book[s] = [f'u{n + j}' for j in range(k)]; n += k
    return ['.'.join(book[s][int(R.integers(len(book[s])))] for s in syllables(w)) for w in plain]

lat_n, ita_n, ger_n = norm(lat_w), norm(ita_w), norm(ger_w)
hl, ci_ = len(lat_n) // 2, int(len(ita_n) * .7)
LMS_S = {'Latin': syl_lm(lat_n), 'Italian': syl_lm(ita_n), 'German': syl_lm(ger_n),
         'Lat-1st': syl_lm(lat_n[:hl]), 'Ita-70%': syl_lm(ita_n[:ci_])}
LMS_W = {'Latin': word_lm(lat_n), 'Italian': word_lm(ita_n), 'German': word_lm(ger_n),
         'Lat-1st': word_lm(lat_n[:hl]), 'Ita-70%': word_lm(ita_n[:ci_])}
DICT = {'Latin': set(lat_n), 'Italian': set(ita_n), 'German': set(ger_n), 'Lat-1st': set(lat_n[:hl]), 'Ita-70%': set(ita_n[:ci_])}
KEYDIR = os.path.join(DATA, '..', 'sylkeys'); os.makedirs(KEYDIR, exist_ok=True)
ita_plain, lat_plain = ita_n[ci_:][:N_TOK], lat_n[hl:][:N_TOK]
assert syllables('perche') == ['per', 'che'] and syllables('questo') == ['ques', 'to'] and syllables('quod') == ['quod']
if PART == 0:
    for lang, ws in (('Latin', lat_n), ('Italian', ita_n), ('German', ger_n)):
        st = syl_stream(ws); print(f"{lang:8} syllables/word {len(st) / len(ws) - 1:.2f}, syllable types {len(set(st)) - 1}")
CHK, PS, LAB = chunk_units, ps_units, lambda w: w.split('.')
JOBS = [('KNOWN Italian syllabary', lambda: (paginate(syllabary_cipher(ita_plain, False)), LAB, 'Ita-70%', paginate(ita_plain))),
        ('KNOWN Italian homophonic syllabary', lambda: (paginate(syllabary_cipher(ita_plain, True)), LAB, 'Ita-70%', paginate(ita_plain))),
        ('KNOWN Latin syllabary', lambda: (paginate(syllabary_cipher(lat_plain, False)), LAB, 'Lat-1st', paginate(lat_plain))),
        ('NONSENSE self-citation [chunks]', lambda: (neg_sc, CHK, 'Italian', None)),
        ('NONSENSE grille [chunks]', lambda: (neg_gr, CHK, 'Italian', None)),
        ('NONSENSE self-citation [pre+suf]', lambda: (neg_sc, PS, 'Italian', None))]
JOBS += [('NONSENSE self-citation [chunks]', (lambda lm: lambda: (neg_sc, CHK, lm, None))(lm)) for lm in ('Latin', 'German')]
JOBS += [('NONSENSE grille [chunks]', lambda: (neg_gr, CHK, 'Latin', None)), ('NONSENSE self-citation [pre+suf]', lambda: (neg_sc, PS, 'Latin', None))]
JOBS += [('VOYNICH B [chunks]', (lambda lm: lambda: (vB, CHK, lm, None))(lm)) for lm in ('Latin', 'Italian', 'German')]
JOBS += [('VOYNICH A [chunks]', (lambda lm: lambda: (vA, CHK, lm, None))(lm)) for lm in ('Latin', 'Italian')]
JOBS += [('VOYNICH B [pre+suf]', (lambda lm: lambda: (vB, PS, lm, None))(lm)) for lm in ('Latin', 'Italian')]
for i, (name, make) in enumerate(JOBS):
    if i % NPARTS == PART:
        pg, unit, lm, plain = make()
        run_syl(name, pg, unit, lm, plain)
