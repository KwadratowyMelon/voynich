# Beinecke MS 408: what the numbers prove

**Source.** `Voynich_Manuscript.pdf` is 209 scanned page images with no text layer. I checked page 150, which is folio 83r, a balneological page. The measurements below come from the Zandbergen–Landini EVA transcription of the same pages (ZL3b-n.txt, voynich.nu, v3b of 13 May 2025). That gives 34,857 running-text words, 7,025 distinct words and 4,130 lines.

**Controls.**
- Latin: Caesar, *De Bello Gallico* I–IV.
- Italian: Dante, *Commedia*.
- German: Goethe, *Faust I*.
- Four synthetic texts that I built for this test (`analysis/python_legacy/vms.py`).

All texts are cut to the same 20,545-word sample, except Voynich A, which has only 11,231 words.

## Results

| text | h1 | **h2** | word len (sd) | Zipf | **near-variant %** | word-pair MI | topic clustering | **line effect V** |
|---|---|---|---|---|---|---|---|---|
| **Voynich (all)** | 3.87 | **2.12** | 4.86 (1.76) | −1.05 | **18.4** | 0.157 | 0.279 | **0.282** |
| Voynich A / B | 3.83 / 3.87 | 2.15 / 1.99 | 4.8 / 5.1 | −0.96 / −1.09 | 16.9 / 17.9 | 0.09 / 0.18 | 0.14 / 0.22 | – |
| Latin | 4.01 | 3.30 | 6.00 (2.90) | −0.86 | 1.2 | 0.278 | 0.083 | 0.033 |
| Italian | 4.01 | 3.15 | 3.95 (2.23) | −1.02 | 2.3 | 0.405 | 0.042 | 0.033 |
| German | 4.13 | 3.19 | 4.80 (2.47) | −0.98 | 6.0 | 0.225 | 0.098 | 0.030 |
| Latin, letters substituted | 4.01 | 3.30 | identical to Latin | | | | | |
| Latin, verbose cipher (Naibbe-type) | 3.78 | 1.77 | 4.00 (1.17) | −1.42 | 25.7 | 0.094 | 0.005 | 0.019 |
| Gibberish, grille tables (Rugg-type) | 3.84 | 2.73 | 4.64 (1.98) | −0.66 | 4.1 | 0.000 | 0.000 | 0.030 |
| Gibberish, self-citation (Timm-type) | 3.37 | 2.48 | 6.86 (1.18) | −0.43 | 37.7 | 0.057 | 0.556 | 0.027 |
| Random (characters shuffled) | 3.87 | 3.81 | 4.86 (1.76) | −0.59 | 0.5 | 0.000 | 0.002 | 0.029 |

What the columns mean:
- **h2:** how unpredictable the next character is, in bits. It is the conditional entropy of the next character given the current one.
- **Near-variant %:** the share of words that differ by exactly one letter from one of the previous 10 words.
- **Word-pair MI:** how much one word predicts the next. It is the mutual information of adjacent words, minus a shuffled baseline.
- **Topic clustering:** how much words bunch together in parts of the text. It is the Montemurro–Zanette measure, in bits per word.
- **Line effect V:** how strongly a word's first letter depends on its place in the line (first, middle or last). It is Cramér's V. The control texts were re-broken into lines of Voynich length.

More results:
- **h2 is not an artefact of the transcription.** Merging EVA's multi-stroke glyphs (ch, sh, cth, ckh, iin, ee …) into single symbols only raises h2 from 2.12 to 2.38. That is still far below every language tested.
- **Line effect without paragraph openings** (3,304 lines that do not start a paragraph; corrected in Round 53): V = 0.245 for first letters and 0.243 for last letters. When the words are shuffled among the lines of the same page, V is at most 0.038 in 20 runs.
  - 15.3% of line-final words end in *m*, against 1.0% mid-line.
  - Line-initial words favour *y* (17.5% against 3.7% mid-line), *d* (18.4% against 7.6%) and *t* (6.7% against 1.9%).
  - *p* marks paragraphs, not lines: it opens only 1.3% of these lines (0.2% mid-line), while *p* or *f* opens 48% of paragraph-first lines.
  - 82% of paragraph-first lines open with a gallows glyph, against 9% of other lines.
- **Word grammar:** one 10-slot regular expression accounts for 83% of all word tokens.
- **Sections:** vocabulary splits first by Currier language A/B, and only second by subject. Herbal-B is closer to balneo-B (JSD 0.50) and to text-B (0.44) than to herbal-A (0.64). Within one scribe and one dialect (hand 1, Currier A), herbal and pharma differ (0.55) more than early and late herbal pages do (0.45).
- **Labels:** 431 of the 837 label words occur nowhere else in the manuscript.

## What is proven

1. **It is not random noise.** Its h2 is 2.1, against 3.8 for the same characters shuffled. Its Zipf slope is −1.05, and its words follow a strict grammar.
2. **It is not a simple substitution cipher of Latin, Italian or German, and not one of these languages written in an invented alphabet.** Swapping letters one-for-one changes none of these statistics. The substituted-Latin row matches plain Latin to the second decimal. The three languages sit at h2 = 3.15–3.30, and MS 408 sits at 2.1–2.4 however its glyphs are grouped. No one-for-one key can bridge that gap.
3. **It is not a polyalphabetic cipher (Vigenère or Alberti type).** Those ciphers flatten the character statistics and break up repeated words. MS 408 does the opposite. It has extreme repetition: *daiin* occurs 816 times, and runs such as *qokedy qokedy* are visible on f83r.
4. **It is not ordinary prose written line by line.** The form of a word depends on where it falls in the line and in the paragraph, at about ten times the level expected by chance. Words are also one-letter variants of their neighbours 3 to 15 times more often than in the three languages. Both are signatures of a system working on lines, or of a word-forming procedure, not of free natural writing. A caveat: some of the line-end effect could be scribal habit, such as line-final abbreviations and decorated initials.

## What is not proven, and cannot yet be proven

There are two surviving explanations, and the statistics fit both:

- **A verbose cipher of a real language.** This is a Naibbe-type cipher, where each word stands for one or two plaintext letters. My crude version reproduces the low h2, the narrow word lengths and the high near-variant rate. It fails on vocabulary richness (TTR 0.02) and on topic clustering (0.005, against Voynich's 0.28). It would need the encipherer's habits to drift over time to fit. Greshko (2025) reports the same gap for Currier B.
- **Structured meaningless text.** This is a self-citation procedure, where each word is copied from a recent word and mutated. It reproduces the near-variants and the clustering. My crude version fails Zipf's law, though tuned versions do better. It has no natural explanation for 431 one-off labels, or for the line and paragraph rules.

A third explanation, an unknown natural language written in plain letters, does worst. No ordinary language tested shows word forms that depend on line position, or neighbour variants at this rate.

## Round 2: tests aimed at "message or nonsense" (`analysis/python_legacy/meaning.py`)

| test | Voynich | controls | reading |
|---|---|---|---|
| **Copy-from-above.** Is a word a near-copy of the word directly above it, more than of other words in that line? (first and last words excluded) | ratio 1.02 | null with the upper line reversed: 1.02 | No vertical copying. A self-citation scribe copying from the line above is ruled out. Copying from recent words in general is not. |
| **Pharma labels.** Do their rare words point to herbal pages (plant names reused)? | 28% herbal-A, 17% herbal-B | ordinary pharma text: 31% / 11%; section size: 23% / 10% | No specific link beyond the shared dialect. Label words that recur on herbal pages are scattered (0.85, where 1.0 means fully scattered). No sign of names. |
| **Labels vs their own page** | 29.9% have a near-variant in their own page text | random page: 24.9% | Weak locality. Fits both explanations. |
| **Word order carried across the text.** The same word keeps its following-word profile in both halves of Currier B. | gap 0.21 (r 0.27 vs 0.06) | Latin 0.37 · glyph-boundary rule only 0.11 · self-citation 0.10 · verbose letter cipher 0.11 | Word-level sequencing rules exist beyond the "word ending X → next word starts with Y" rule and beyond my generators. They are weaker than in Latin. |

Round 2 leans slightly toward structure at the word level, the kind syntax produces or that a word- or syllable-level code would preserve. It does not lean toward a letter-level cipher or toward simple copying. My generators are crude, though, and a tuned generator could close the gap. This is evidence, not proof.

## Round 3: tuned nonsense generator and the repeated-plant label test

**Tuned copy-and-mutate generator** (`analysis/python_legacy/generator.py`). Each new word is copied from a recent line and mutated. The mutations are learned from Voynich B's own one-letter variant pairs, and Voynich's word grammar is enforced. I tried 144 settings of four knobs: how many lines back it copies from, how often it mutates, whether it copies runs of words, and how often it adds fresh words.
- The 67 settings that match Voynich B's other statistics closely (fit < 2.0) all have a word-order gap of −0.02 to 0.10. Voynich B's is 0.18.
- Gaps of 0.18 or more appear only in settings that badly miss the rest. They repeat words 3–5 times too often and cluster words by section 4–6 times too much.

The Round 2 word-order result therefore survives a tuned generator: copying alone does not produce it. Caveat: this is one generator family, not Timm and Schinner's exact algorithm.

**Plants drawn twice** (`analysis/python_legacy/label_match.py`). Stolfi lists nine herbal pages whose plant is redrawn in the pharma section (note 091: f1v, f18v, f19r, f23r, f32v, f37v, f47v ↔ f102; f48r, f48v ↔ f89). For each pair I checked whether the pharma labels occur in the text of the matched herbal page, compared with a random herbal page (5,000 draws).

| scope | exact match: matched page vs random page | one-letter variant: matched vs random |
|---|---|---|
| labels on the named panel | 3 vs 1.3 (p = 0.14) | 8 vs 7.9 (p = 0.59) |
| labels anywhere on the folio | 19 vs 14.9 (p = 0.13) | 50 vs 54.3 (p = 0.78) |

The three exact hits are common words (*chody* 87×, *olaiin* 43×, *okam* 29×). None of the seven f102 pairs has a hit. A plant drawn twice does not carry its pharma label into its herbal text. Real medieval herbals usually name the plant at the head of its text. This counts against the labels being plant names. The ceiling: the matches are informal, and the panel naming differs between Stolfi and ZL.

## Round 4: a decipherment built to pass all four checks (`analysis/python_legacy/decipher.py`)

How it works:
- **The key.** It maps cipher units to letters. The unit rule is fixed before solving, in one of three ways:
  - one glyph group = one letter;
  - one word = one letter;
  - word start + word ending = two letters, as in a Naibbe-type cipher.
- **Training.** The key is found on alternate pages by simulated annealing, exhaustive polishing and whole-letter swaps, with 16 independent tries. It is scored against a 4-gram language model of one language, with a letter-frequency constraint.
- **Testing.** The key is then frozen and scored only on the other pages.

No anagrams, nulls, per-page keys or language switching are possible.

**Proof the machine works.** Known ciphers are broken on unseen pages:

| known cipher | test bits/char | word-order gain | dictionary hits /1000 ch | unseen-page decode |
|---|---|---|---|---|
| Latin, 2 letters per word | 2.82 (true text 2.78) | +1.93 | 49.1 | *acclivitate collis nascebatur adversus huic…* (Caesar BG II.18) |
| Latin in Voynich glyphs | 2.77 | +1.22 | 50.8 | *…caesar vi legiones expeditas ducebat post eas totius exercitus impedimenta…* |
| Italian, 2 letters per word | 2.96 (true 2.92) | +1.64 | 49.6 | *…colui che piu s'india Moises Samuel e quel Giovanni…* (Paradiso IV) |
| Italian, homophonic, 2 letters per word | 3.27 | +0.06 | 0.3 | **not broken**: the machine's blind spot |

**Voynich and the nonsense controls, same machine** (test pages only):

| text | key model | language | test bits/char | word-order gain | dict hits /1000 | sample |
|---|---|---|---|---|---|---|
| Voynich B | glyph | Latin / Italian / German | 3.45 / 3.48 / 3.42 | +0.07 / +0.14 / +0.03 | 0.8 / 2.8 / 9.0 | *scitustetusatumsciratuosdita…* |
| Voynich B | prefix+suffix | Latin / Italian / German | 3.31 / 3.46 / 3.58 | +0.02 / +0.01 / +0.00 | 3.0 / 0.6 / 6.6 | *laecaentusisisiresiusirinicar…* |
| Voynich B | word | Latin / Italian / German | 4.55 / 4.67 / 4.53 | +0.07 / +0.11 / +0.07 | 0.1 / 0.3 / 2.2 | *nramimiceaueeeiuaset…* |
| Voynich A | glyph | Latin / Italian | 3.42 / 3.47 | +0.08 / +0.05 | 1.4 / 2.1 | *rtsatatisenenrtuatisvisimar…* |
| Voynich A | prefix+suffix | Latin / Italian | 3.59 / 3.56 | +0.04 / −0.01 | 1.0 / 1.2 | *eadinevesavadirosadideroe…* |
| nonsense, self-citation | glyph / prefix+suffix / word | Latin | 3.48 / 3.50 / 4.63 | −0.00 / +0.02 / +0.04 | 1.9 / 1.5 / 0.4 | *teracituneritalaslateria…* |
| nonsense, grille | prefix+suffix | Latin | 3.84 | +0.01 | 0.4 | *eteteeiituhesecitanerirte…* |

Note: German's higher dictionary counts come from short, common German words such as *ein*, *sehen* and *dein* turning up by chance in pronounceable letter strings. The word-order gain stays near zero.

**Result: no decipherment.** Under every key model and every language, Voynich decodes on unseen pages the way meaningless text does:
- pronounceable syllable strings with no sentences;
- a word-order gain of 0.00–0.14, against 0.00–0.04 for nonsense and 1.2–1.9 for real ciphers;
- 0.1–9 dictionary hits per 1,000 characters, against about 50 for a real break.

### Round 4b: upgraded solver, homophonic ciphers included (`analysis/python_legacy/decipher.py`, `analysis/results/decipher_runs_upgraded.txt`)

What changed:
- **The homophonic test cipher was flawed.** Its extra endings were not in the fixed unit rule, so it split into 182 tangled units. I rebuilt it properly: the 4 commonest letters get 3 symbols each and the next 6 get 2, chosen at random each time, as in Naibbe.
- **The solver now runs 8 annealing starts**, each followed by 30 rounds of local re-search (scramble an eighth of the key, re-optimise, swap whole letters) and keeps the best training score.

Known ciphers, unseen pages:

| known cipher | unit rule | result |
|---|---|---|
| Latin, 2 letters per word | prefix+suffix | **broken** (2.82 bits/char; word-order gain +1.93) |
| Italian, 2 letters per word | prefix+suffix | **broken** (2.97; +1.66) |
| Italian, homophonic, 2 letters per word | prefix+suffix | **broken** (2.93; +1.69) |
| Latin, homophonic, 2 letters per word | prefix+suffix | broken in 1 of 2 independent attempts (tuning run 2.80 / +1.95; final batch 3.13 / +0.18) |
| Latin, homophonic, 1 Voynich word per letter | word | **broken** (2.82; +2.61) |
| Italian, homophonic, 1 Voynich word per letter | word | **broken** (2.93; +2.46) |
| Latin written in Voynich glyphs | glyph | **broken** (2.76; +1.23) |

Voynich with the upgraded solver (all 26 runs):
- **Word-order gain:** 0.004 to 0.113 for Voynich, against 1.2 to 2.6 for broken ciphers and −0.01 to +0.003 for nonsense.
- **Samples:** *steroldirolaronstesamogl…* (B, Italian, glyph), *poattisniseeiatnenlrsctrei…* (B, Latin, word).

Still no decipherment.

### Round 4c: is any single letter deciphered? (`analysis/python_legacy/hints.py`)

I solved the glyph model six independent times per text and checked whether the 12 commonest glyphs get the same letter each time.

| text | same letter in | same vowel/consonant class in |
|---|---|---|
| the cipher I built (glyph-substituted Latin) | 100% of runs | 100% |
| Voynich B, Latin model | 46% | 93% |
| Voynich B, Italian model | 53% | 92% |
| nonsense, self-citation | 60% | 100% |

**No glyph has a stable value.** Voynich is no more stable than nonsense.

The vowel/consonant split is stable, and Sukhotin's language-free vowel finder agrees that *o, y, a, e, ee* behave like vowels in Voynich A and B. But it finds the same vowels (*o y e a ee*) in gibberish generated from Voynich's word grammar. The vowel-like alternation belongs to the word grammar and is not evidence of a message.

## Round 5: word-level codebook test (`analysis/python_legacy/codebook.py`, `analysis/results/codebook_runs.txt`)

The hypothesis is a nomenclator: every Voynich word stands for one plaintext word, and several Voynich words may share one.
- **The key** is a table from the 300 commonest Voynich words (train pages) to the 300 commonest plaintext words.
- **It is found** by heat-bath annealing against a word-pair model of one language, with a word-frequency constraint. Mapping a common word to "unknown" is forbidden, because otherwise the solver cheats that way.
- **It is scored** on unseen pages by the word-order gain: bits per word lost when the decoded words are shuffled. Currier A and B are never mixed.

| text | language | word-order gain on unseen pages | words decoded right |
|---|---|---|---|
| known Italian codebook (Voynich words as codewords) | Italian | **+0.441** (true text +0.883) | 35% |
| known Italian homophonic codebook (3/2 codewords for the top 100 words) | Italian | **+0.404** (true +0.877) | 46% |
| known Latin codebook | Latin | **+0.193** (true +0.376) | 20% |
| nonsense, self-citation | Italian | +0.001 | – |
| nonsense, grille | Italian | +0.008 | – |
| **Voynich B** | Latin / Italian / German | **+0.048 / +0.059 / +0.042** | – |
| **Voynich A** | Latin / Italian | **+0.027 / +0.016** | – |

The known-codebook decodes read like their source. Examples: *"…e poi che come a noi si che le…"* and *"a colui che non si parte pero che…"* (Dante), *"in his neque sibi cum erant…"* (Caesar). Voynich B "as Latin" gives *"et ex ad nostris … et non etiam in … esse"*: frequent function words placed by frequency, not syntax.

Voynich's gain is slightly above nonsense. That matches its weak word-order consistency from Rounds 2 and 3. It is 4 to 25 times below what a real codebook of the same size leaves. **Not a word-for-word codebook of Latin, Italian or German**, at a sensitivity where a real one keeps half of its language's word-order signal.

## Round 6: heavier Naibbe-style mixture (`analysis/python_legacy/naibbe.py`, `analysis/results/naibbe_runs.txt`, `naibbe_replications.txt`)

The hypothesis follows Greshko 2025. The plaintext is cut at random into 1- and 2-letter pieces:
- a 1-letter piece becomes a whole cipher word, with 1 to 3 homophones per letter;
- a 2-letter piece becomes a word start (letter 1) plus a word ending (letter 2), also homophonic.

**My known-answer test cipher** has 40% one-letter words.

**Which words are 1-letter is decided before solving, by a fixed rule.** A word is read as start plus ending only if both parts combine with at least 4 different partners on the training pages; otherwise it is one whole unit. Two reasons:
- **The rule works on the test cipher.** It gets 84% of one-letter words right and misreads only 2–3% of two-letter words.
- **Letting the solver choose fails.** It turns words into one-letter words to buy free fits: 20–29% instead of the true 4% of word types. Both known-answer tests failed that way.

The units then go to the same homophonic solver as Round 4b. The solver does not reach the correct key: its training score is 3.34–3.38 bits/char against 3.14–3.24 for the true key under the same rule. So the known ciphers are only partly broken. The test is calibrated, like Round 5, by how much word-order signal a partial break still leaves.

| text | model | word-order gain, unseen pages (3 search seeds where given) |
|---|---|---|
| known Latin Naibbe-style cipher | Latin | **+0.239, +0.306, +0.294** |
| known Italian Naibbe-style cipher | Italian | **+0.319** |
| nonsense, self-citation | Latin | −0.006, −0.004, −0.006 |
| nonsense, grille | Latin | −0.017, −0.001, +0.005 |
| nonsense, self-citation / grille | Italian | +0.013 / −0.032 |
| **Voynich B** | **Latin** | **+0.104, +0.018, +0.020** |
| Voynich B | Italian / German | +0.026 / +0.011 |
| Voynich A | Latin / Italian | +0.060 / +0.021 |

The first Voynich B Latin run gave +0.104, the highest Voynich score in any test. It did not hold up: the two replications found better-fitting keys (training 3.13 against 3.22 bits/char), and those give +0.02. The two replications converged on almost the same decode, *"…culistitesesesatiesumismatatin…"*: syllable soup with no words.

Dictionary hits do not separate anything in this test. Short Latin endings such as *-sum*, *-tis*, *-cum* score just as often in nonsense (1.2–2.9 per 1,000 characters) as in the known cipher (2.0–3.7).

**Result: no decipherment.** Voynich's best-fitting keys leave +0.01 to +0.06 of word-order signal. That is near nonsense (−0.03 to +0.01) and 5 to 25 times below the partly broken known ciphers (+0.24 to +0.32). Because the machine never fully breaks a known Naibbe-style cipher, I count this design as **disfavoured, not ruled out**.

## Round 7: syllabary (`analysis/python_legacy/syllabic.py`, `analysis/results/syllabic_runs.txt`)

The hypothesis: each Voynich unit stands for one spoken syllable, and several units may share one.
- **Syllables come from a fixed rule:** a consonant onset plus a vowel group. A consonant cluster between vowels gives its last consonant to the next syllable, and *ch gh ph th* count as one consonant. Examples: *per-che*, *ques-to*, *vi-rum-que*, *ae-ter-no*. Latin averages 2.35 syllables per word, Italian (Dante) 1.68, German 1.49.
- **Voynich units come from two fixed rules:**
  - *zones*: the word grammar's start / core / ending zones from the slot pattern, giving about 2.0 units per word;
  - *start+ending*: the split used in Rounds 4–6.
- **The key:** a table from the 300 commonest units to 299 commonest syllables plus the word break, fitted on training pages by the Round 5 heat-bath solver against a syllable-pair model. The word break is known on both sides.
- **Scoring, on the decoded words of unseen pages:**
  - the share that are real words of the language;
  - word-order gain under the Round 5 word-pair model. The syllable model itself never looks across a word break, so it cannot see word order. My first scoring used it and gave exactly 0.000 even for true text, so I rescored.

| text | model | real words: all / outside the 50 commonest cipher words | word-order gain (bits/word) |
|---|---|---|---|
| known Latin syllabary (81% of syllables decoded right) | Latin | 52% / 37% | **+0.172** (true text +0.386) |
| known Italian syllabary, homophonic (65%) | Italian | 68% / 52% | **+0.208** (true +0.886) |
| known Italian syllabary (26%) | Italian | 64% / 37% | **+0.153** (true +0.871) |
| nonsense (self-citation, grille; zones and start+ending) | Latin | 6–15% / 3–10% | −0.001 to +0.005 |
| nonsense (same four) | Italian | 16–35% / 13–27% | −0.001 to +0.003 |
| nonsense, self-citation, zones | German | 16% / 13% | +0.003 |
| **Voynich B, zones** | Latin / Italian / German | 21% / 34% / 31% (11% / 25% / 20%) | **−0.001 / −0.010 / +0.003** |
| **Voynich A, zones** | Latin / Italian | 23% / 36% (11% / 23%) | **+0.008 / −0.014** |
| **Voynich B, start+ending** | Latin / Italian | 29% / 45% (16% / 35%) | **+0.014 / −0.004** |

Decoded samples from the test pages:
- Known Latin syllabary: *"in nostros equites fecerunt et facile … ad flumen … in manibus nostris hostes"* (Caesar).
- Voynich B as Latin: *"res … eorum neque retuque recoque invere aque … ex re … neque quid invere cum"*.
- Nonsense as Latin: *"contire sent intere dare eire concere … est"*.

**Result: no syllabic decipherment.**
- **Word order:** Voynich is flat (−0.014 to +0.014), like nonsense. Every known syllabary kept +0.15 to +0.21, including the one decoded only 26% right.
- **Real words:** Voynich's decoded words are real words somewhat more often than nonsense's, by about 1 to 10 points outside its 50 commonest words. That is still below the known syllabaries in all but one case. This share does not depend on word order, so it measures how word-like Voynich's spelling grammar is, not whether a message is there. It fits Round 3: no generator I tuned matches Voynich's word grammar exactly.

## Round 8: line-position rules (`analysis/python_legacy/linepos.py`, `analysis/results/linepos_runs.txt`)

The hypothesis: the key depends on where a word sits in its line, as a cipher with edge rules or edge padding would need. That fits the strong line effects measured in Round 1: line-final *-m*, line-initial *y*, *d* and *t*, paragraph-initial gallows.
- **Four position classes:** first word of a paragraph, first word of any other line, last word of a line, and everything else. They are taken from the transcription's line and paragraph marks.
- **Every unit in an edge word is tagged with its class**, so the solver can give it its own letter. This is the Round 4b solver unchanged.
- **Edge words are frequent:** Voynich B is 8.6% line-first, 10.7% line-last and 2.1% paragraph-first; A is 11.8%, 13.8% and 2.1%.
- **Rerun in Round 53.** The first version missed two thirds of the paragraph starts. The shares above and the table below are from the corrected Rust run; the result is the same.
- **Known-answer ciphers** are laid out in Voynich B's own lines, with the standard table for middle words and a random table for each edge class.

**A trap, found and fixed.** The first run scored word order the usual way, by shuffling words freely within the page. With tags that is unfair: the tags travel with the words, which breaks the layout of classes (a line-last word normally precedes a line-first word). A key can exploit that layout without any meaning. Two signs showed it:
- **Nonsense gained:** tagged gibberish scored +0.04 and +0.09, against about 0 untagged.
- **Voynich jumped:** start+ending runs rose from about +0.01 to as much as +0.44.

The fair null shuffles words only among slots of the same class. That keeps the layout and destroys only which word sits where.

| text | unit rule | free shuffle | **class-preserving shuffle** |
|---|---|---|---|
| known Latin glyph cipher with edge tables | glyph, tagged | +1.22 (untagged solve: +0.65) | **+1.24**, readable Caesar |
| known Italian two-letter cipher with edge tables | start+ending, tagged | +1.65 (untagged solve: +0.06, failed) | **+1.65**, readable Dante |
| nonsense, self-citation (own lines) | glyph / start+ending | +0.03 / +0.16 | **+0.003 / +0.011** |
| **Voynich B** Latin / Italian / German | start+ending, tagged | +0.40 / +0.11 / +0.42 | **−0.005 / +0.022 / +0.006** |
| **Voynich A** Latin / Italian | start+ending, tagged | +0.42 / +0.11 | **+0.017 / +0.008** |
| **Voynich B** Latin / Italian / German | glyph, tagged | +0.11 / +0.15 / +0.07 | **+0.058 / +0.114 / +0.030** |
| **Voynich A** Latin / Italian | glyph, tagged | +0.11 / +0.11 | **+0.072 / +0.052** |

**Result: no line-position decipherment.**
- The known position ciphers break, and they keep their full signal under the fair null.
- The jump in Voynich's word-order signal under tags came from layout and disappears under the fair null, as it does for nonsense.
- What is left, +0.03 to +0.11 under the glyph rule, is the same as Voynich's untagged glyph runs in Round 4b (+0.03 to +0.11). This is its familiar weak word-order consistency, 10 to 15 times below a broken cipher.
- All decodes are syllable soup, for example *"gnecelsiulititituscoviteteteritetum…"* (B, Latin).

The layout signal itself is large for Voynich: up to +0.42 against +0.16 for nonsense under the free shuffle (+0.44 against +0.09 in the first version). Its line edges are far more regular than the generator's. That is the Round 1 line effect again, a property of the writing system, not of a message.

## Round 9: nulls at line edges (`analysis/python_legacy/nulls.py`, `analysis/results/nulls_runs.txt`)

The hypothesis: some glyphs or whole words at line edges are padding that stands for nothing. Candidates are the line-final *-m*, line-initial *p*, and paragraph-initial gallows from Round 1. The padding is removed by a fixed rule chosen before any solving, and then the Round 4b solver runs unchanged:
- **N1, edge glyphs:** drop a leading gallows (*p f t k cph cfh cth ckh*) from line-first and paragraph-first words, and a final *m* from line-last words. This removes 0.9% of Voynich's glyphs.
- **N2, edge words:** drop every line-first, paragraph-first and line-last word. That is 21% of Voynich B's words and 28% of A's.

The known-answer ciphers are laid out in Voynich B's lines:
- a Latin glyph cipher where 60% of line-first words get a null gallows and 60% of line-last words a null *m*;
- an Italian two-letter cipher whose edge words are all filler, real Voynich B words that carry no letters.

| text | rule | unit rule | word-order gain on unseen pages |
|---|---|---|---|
| known Latin glyph cipher with null gallows / *m* | N1 | glyph | **+1.21**, readable Caesar |
| same | none | glyph | **+1.04**, still broken: glyph padding was already within Round 4b's reach |
| known Italian two-letter cipher with filler edge words | N2 | start+ending | **+1.65**, readable Dante |
| same | none | start+ending | +0.05, **fails**: filler words defeat the plain solver, and the rule fixes it |
| nonsense, self-citation | N1 / N2 | glyph / start+ending | −0.006 / +0.010 |
| **Voynich B, Latin** | N1 / N2 | glyph | +0.049 / +0.051 (Round 4b, no rule: +0.051) |
| **Voynich B, Latin** | N1 / N2 | start+ending | +0.081 / +0.106 (no rule: +0.006) |
| **Voynich B, Italian** | N1 / N2 | glyph | +0.091 / +0.074 (no rule: +0.113) |
| **Voynich B, Italian** | N1 / N2 | start+ending | +0.011 / +0.001 (no rule: +0.004) |
| **Voynich A, Latin** | N1 / N2 | glyph | +0.049 / +0.053 (no rule: +0.055) |
| **Voynich A, Latin** | N1 / N2 | start+ending | +0.044 / +0.044 (no rule: +0.006) |

(Rerun in Round 53 with the corrected paragraph marks: identical scores, because both rules treat line starts and paragraph starts alike.)

**Result: no decipherment.** Removing edge padding leaves Voynich where it was: +0.001 to +0.106 against +1.2 to +1.65 for the padded known ciphers. The highest, B Latin N2 at +0.106, is within the single-run spread seen in Round 6 (+0.02 to +0.10 for the same text). Dictionary hits stay at nonsense level, and the decodes are syllable soup, for example *"mimaentutenenuceseresemiseretaadimite…"*.

## Round 10: solver-chosen nulls (`analysis/python_legacy/nullsolve.py`, `analysis/results/nullsolve_runs.txt`)

The key may map any unit type in an edge word (line-first, paragraph-first, line-last, tagged as in Round 8) to *nothing*. It must earn each null, on training pages only:
1. **Start key:** the Round 8 tagged key. Voynich and nonsense reuse their saved keys; the known ciphers are solved afresh.
2. **Choosing nulls:** with that key fixed, a tagged unit type becomes null only if deleting all its tokens raises the 4-gram log-likelihood by more than the stream's average cost per character times the tokens deleted. An average character gains nothing by deletion.
3. **Re-solve:** the key is solved again without the null types.
4. **Score:** test pages are decoded with the nulls dropped, and word order is scored with the class-preserving shuffle.

| text | unit rule | nulls chosen (share of edge tokens) | word-order gain, no nulls → with nulls |
|---|---|---|---|
| known Latin glyph cipher with null gallows and *m* | glyph, tagged | 18%; finds all nine true null types (*m@line-end*, *p f t k* at line and paragraph starts) and no false ones | **+1.05 → +1.19**, readable Caesar |
| known Italian two-letter cipher with filler edge words | start+ending, tagged | 10% | **+1.14 → +1.17**, readable Dante (tags alone already isolate the fillers) |
| nonsense, self-citation | glyph / start+ending | 33% / 2% | −0.005 → +0.001 / +0.014 → +0.007 |
| **Voynich B, Latin** | glyph / start+ending | 12% / 4% | +0.054 → +0.048 / +0.003 → +0.007 |
| **Voynich B, Italian** | glyph / start+ending | 19% / 2% | +0.117 → +0.127 / +0.027 → +0.029 |
| **Voynich A, Latin** | glyph / start+ending | 16% / 3% | +0.077 → +0.049 / +0.011 → +0.003 |

The table is from the Round 53 rerun, with the paragraph starts read properly.

**Result: no decipherment.**
- **The machine works.** On the padded Latin cipher the null rule finds the real padding glyphs and the decode improves.
- **Voynich stays put.** With its chosen nulls it stays at +0.003 to +0.127, at least 9 times below the known ciphers, and its decodes are syllable soup.

**One finding withdrawn (Round 53).** The first version said the key nulls far more of Voynich B's edge tokens than of the nonsense's (17–21% against 6%), and read that as a writing convention at the line end. In the Rust runs the nonsense loses 33%, more than Voynich's 12–19%. So the share of nulls says nothing about Voynich. The line-end convention itself stands on Rounds 1, 11 and 49.

## Round 11: are line-last words abbreviated? (`analysis/python_legacy/abbrev.py`, `analysis/results/abbrev_out.txt`)

This round only counts; there is no solver. It looks at lines of 4 or more words, by position: first, second, middle, penultimate, last.
- **Unseen** means a form never seen among held-out middle words.
- **Cut short** means unseen, but a proper beginning of a held-out middle form.
- **Controls** are Caesar and Dante wrapped greedily at Voynich B's mean line width of 56 characters, and the self-citation nonsense in its own lines.

| text | position | length | fits word grammar | hapax | unseen | cut short |
|---|---|---|---|---|---|---|
| Voynich B | middle | 4.17 glyphs | 86.5% | 11.0% | 17.9% | 1.6% |
| Voynich B | **last** | **4.14** | **76.9%** | **24.2%** | **38.9%** | 2.5% |
| Voynich B | first | 4.53 | 76.0% | 25.4% | 42.5% | 2.5% |
| Voynich A | middle / **last** / first | 3.71 / **3.80** / 4.23 | 84.0% / **72.1%** / 75.9% | 16.3% / **27.9%** / 28.6% | 28.1% / **42.7%** / 47.9% | 2.3% / 2.7% / 3.5% |
| Caesar, wrapped | middle / last / first | 5.65 / 5.96 / 7.17 letters | – | 15.0% / 16.7% / 22.8% | 29.2% / 32.2% / 41.5% | 2.6% / 2.4% / 2.6% |
| Dante, wrapped | middle / last / first | 3.87 / 3.79 / 5.00 | – | 6.9% / 6.1% / 12.3% | 12.3% / 11.3% / 20.0% | 1.2% / 1.3% / 1.5% |
| nonsense | middle / last / first | 4.36 / 4.38 / 4.40 | 72.6% / 73.8% / 72.5% | 8.1% / 8.0% / 8.2% | 18.1% / 17.8% / 18.7% | 1.3% / 1.5% / 1.4% |

- **Not abbreviated by shortening.** Line-last words are as long as middle words (B) or slightly longer (A).
- **Not truncated.** Only 2.5–2.7% are cut-short forms, against 1.6–2.3% in the middle.
- **But they are unusual forms.** Hapaxes double (24% against 11%), and a quarter break the word grammar. Wrapped real text shows no such excess at the line *end*. Its line *starts* do show one, because wrapping pushes long, rare words to the next line, and Voynich's line starts look like that too.

**What makes them unusual is an ending substitution.**

| ending | Voynich B mid-line | B line-last | Voynich A mid-line | A line-last |
|---|---|---|---|---|
| *-am* | 0.5% | **15.3%** (×31) | 1.0% | **7.3%** (×7) |
| *-om* | 0.0% | 1.7% | 0.7% | 3.4% |
| *-edy / -eedy / -ey / -eey* | 31.2% | 13.6% | 9.5% | 2.6% |
| other *a-* endings (*-aiin -ain -ar -al -as -an -aiiin*) | 31.2% | 21.8% | 21.8% | 31.2% |

The stems in front of line-final *-am* are the stems that take *-ar*, *-aiin* and *-al* mid-line:
- **Cosine similarity of stem counts with -ar / -aiin / -al:** 0.94 / 0.93 / 0.92 in B, and 0.87 / 0.90 / 0.86 in A. That is as close as those endings' own line-end and mid-line stems are to each other (0.77–0.99).
- **With *-edy* or *-ey*:** only 0.00–0.31.

So **line-final *-am* is a line-end form of the *a-* endings**: same stems, a different ending, and no shorter. In B it takes over part of *-ar/-aiin/-al*. A scribal convention like a medieval line-end abbreviation sign fits, and so does a generator rule. The thinning of *-edy/-ey* at line end is not a shortening into *-y* or *-dy*: those stems do not match (0.08–0.29).

**What it means for the question:**
- **It does not decide meaning.** A line-end variant is a property of the writing system.
- **It matters for any decipherment.** If *-ar*, *-aiin* and *-al* carry different values, line-final *-am* merges them, and a key cannot read it back. (An earlier version added that every key in Rounds 8–10 fitted line-last words worst; the Round 53 rerun does not support that.)

## Round 12: decipher with line-final -am read as an a-ending (`analysis/python_legacy/amfix.py`, `analysis/results/amfix_runs.txt`)

This follows Round 11. Each line-last word ending in *-am* gets back the ending its stem takes most often mid-line among *-ar*, *-aiin* and *-al*. The choice is learned on train pages only; for example *okedam → okedar*, *okam → okaiin*, *otam → otal*. The Round 4b solver then runs unchanged.
- **Size of the change:** the rule rewrites 329 words in B (1.4%) and 95 in A (0.8%).
- **Known-answer check:** an Italian two-letter cipher laid out in Voynich B's lines, whose line-last words merge the three letters written *-ar*, *-aiin* and *-al* into *-am* (584 words).

| text | unit rule | word-order gain, Round 4b (no rule) → with the *-am* rule |
|---|---|---|
| known Italian cipher with line-end *-am* merging | start+ending | +1.51 (raw, already broken) → **+1.61** (rule repairs the merged endings) |
| Voynich B, Latin | glyph / start+ending | +0.051 → +0.101 / +0.006 → +0.106 |
| Voynich B, Italian | glyph / start+ending | +0.113 → +0.081 / +0.004 → +0.025 |
| Voynich B, German | glyph / start+ending | +0.026 → +0.120 / +0.011 → +0.020 |
| Voynich A, Latin | glyph / start+ending | +0.055 → +0.080 / +0.006 → +0.039 |
| Voynich A, Italian | glyph / start+ending | +0.054 → +0.049 / +0.028 → +0.003 |

**Result: no decipherment.**
- **No consistent shift.** The changes go both ways (−0.03 to +0.10) and stay within the single-run spread measured in Rounds 6 and 9: the same text gave +0.02 to +0.10 across seeds.
- **Every run stays far below the known cipher.** The highest is +0.12, 13 times below the control's +1.61, and the decodes remain syllable soup.

Undoing the line-end ending substitution does not bring a message into view under these designs.

## Round 13: lines are self-contained units (`analysis/python_legacy/linebreak.py`, `analysis/results/linebreak_out.txt`)

This round only counts. The measure is excess mutual information over a shuffled null, between the end of one word and the start of the next.
- **Pairs compared:** pairs inside a line, and pairs across a line break (the last word of a line and the first word of the next line in the same paragraph).
- **Sample size:** inside pairs are subsampled to the same number as across pairs, so both carry the same small-sample bias.

| text | last glyph → first glyph: inside / across | last 2 → first 2 | whole word → word |
|---|---|---|---|
| **Voynich B** (corrected, Round 53) | **0.238 / 0.005** | **0.255 / 0.007** | 0.057 / 0.010 |
| **Voynich A** (corrected) | **0.089 / −0.001** | **0.134 / 0.015** | 0.036 / −0.002 |
| Voynich B, line-edge forms undone (no edge gallows; *-am/-om* restored; corrected) | 0.309 / 0.006 | 0.280 / 0.000 | 0.047 / 0.014 |
| Caesar wrapped at 56 characters (prose, breaks fall anywhere) | 0.045 / 0.021 | 0.135 / 0.152 | 0.053 / 0.065 |
| Dante wrapped at 56 characters | 0.147 / 0.129 | 0.349 / 0.295 | 0.214 / 0.195 |
| **Dante by his own verse lines** | **0.151 / 0.022** | **0.396 / 0.031** | 0.310 / 0.024 |
| nonsense, self-citation (own lines) | 0.014 / 0.002 | 0.034 / 0.043 | 0.026 / 0.018 |

**Result: a Voynich line is a unit of composition.**
- **The break cuts the link.** Inside a line, the end of a word strongly predicts the start of the next (the known word-junction rule). Across a line break it all but vanishes (0.005 of 0.238 bits in B). The first version of this table said "a tenth", because it counted most paragraph starts as ordinary line breaks (Round 53).
- **Prose wrapped at random keeps it.** Its across-break link is 0.8 to 1.2 times its inside link.
- **Text written line by line loses it.** Dante set out in his own verse lines drops to a seventh; Voynich drops further.
- **The edge forms do not cause this.** Undoing the line-edge forms (edge gallows, *-am*, *-om*) leaves the drop in place.

This matches Currier's old observation that the line behaves as a functional unit. The text was composed or generated line by line, as verse, list entries, table rows, or a procedure that restarts each line. It was not written as running prose that wraps where the page ends.

This does not decide meaning: verse and lists carry meaning, and a line-wise generator would show the same. But it constrains both sides:
- **A decipherment** must read each line as a unit.
- **A nonsense generator** must reproduce a strong word-junction rule inside lines (Voynich 0.24 bits) that resets at each break. The self-citation generator from Round 3 reaches only 0.014.

**Line starts, mirroring the line-end *-am*:**
- **Line-first *p-* and *t-* are overused:** B 12.3% and 10.0% of line-first words against 0.6% and 1.7% mid-line; A 5.3% and 9.1%. These counts include paragraph starts, and Round 53 shows that *p-* belongs there: on lines that do not start a paragraph it is rare. *t-* is overused on ordinary lines too.
- **But they substitute no single onset.** What follows them matches no one mid-line onset clearly (cosine 0.29–0.68), unlike *-am*'s 0.94. Line-initial gallows are an added or variant onset, not a positional form of one other onset.
- **Line-final *-om*** in B (41 words) shares its stems with mid-line *-or / -oiin / -ol* (0.84 / 0.82 / 0.75). It is the *o-* counterpart of *-am*. In A (49 words) the match is unclear.

## Round 14: zodiac labels are not a day count (`analysis/python_legacy/zodiac.py`, `analysis/results/zodiac_out.txt`)

The 12 zodiac pages carry 296 nymph labels, about 30 per month: 15 on each half-page for Aries and Taurus. If they named or numbered days, the same forms would recur month after month at the same place in the ring sequence.
- **Recurrence:** only 28 of 246 label forms occur on two or more zodiac pages, and they are common Voynich words (*otal, otaly, oky, okeey, okal*: 4 pages at most). 83% of the labels are distinct.
- **Position alignment:** labels at the same relative position in two months are no more alike than labels at different positions. Same minus different similarity is −0.0018, against a shuffled-within-page null of +0.0011 ± 0.0042 (p = 0.75).
- **Form:** zodiac labels start with *o-* far more often (77%, mostly *ot-* and *ok-*) than labels in other sections (52%).

**Result: no calendar pattern.** The labels are not a recurring day-name or day-number sequence, and they do not repeat by position. They are mostly unique *o-*initial forms, consistent with per-figure names or with generated labels. It joins the Round 3 plant-label result: no label set tested shows the cross-reference structure real labels would.

## Round 15: the line conventions belong to every scribe (`analysis/python_legacy/hands.py`, `analysis/results/hands_out.txt`)

Scribes are taken from the transcription's hands (Davis), using paragraph text only. Hand 4 writes mostly labels and circles and has too little paragraph text. The junction column was corrected in Round 53. The *p-* column includes paragraph starts, where most of the *p-* sits.

| hand | Currier | words | junction link inside line / across break | line-first *p-* / mid-line | line-last *-am* / mid-line |
|---|---|---|---|---|---|
| 1 | A | 10,481 | 0.166 / −0.005 | 5.4% / 0.4% | 6.5% / 0.9% |
| 2 | B | 10,800 | 0.296 / 0.007 | 10.2% / 0.4% | 11.6% / 0.5% |
| 3 | B | 10,908 | 0.217 / −0.009 | 14.8% / 0.7% | 19.6% / 0.5% |
| 5 | B | 873 | (too few lines to measure) | 12.1% / 0.3% | 16.5% / 0.9% |

**Result: the line-unit effect and both line-edge forms appear in every scribe's hand, A and B alike.** Only their strength varies; hand 3 uses *-am* most. They are rules of the writing system, shared across scribes, not one copyist's habit. A meaningful script or a shared generating procedure would both produce that, so it does not decide meaning. It does rule out explaining the line effects as one scribe's quirk.

**Zodiac *o-*:** after the *o-* of a zodiac label, the remainder is a known paragraph word in only 35% of cases. For *o-* words in running text the figure is 77%. So *o-* is not an article-like prefix added to ordinary words; the zodiac labels are mostly label-only forms.

## Round 16: the solver's run-to-run spread, measured (`analysis/python_legacy/spread.py`, `analysis/results/spread_runs.txt`)

Same text, same train/test split, the Round 4b solver with different search seeds. The Round 4b run is included as a sixth Voynich value.

| text | unit rule | word-order gain on unseen pages, by seed | mean ± sd |
|---|---|---|---|
| **Voynich B, Latin** | glyph | +0.051, +0.118, +0.055, +0.048, +0.054, +0.137 | **+0.077 ± 0.039** |
| **Voynich B, Latin** | start+ending | +0.006, +0.088, +0.091, +0.111, +0.118, +0.121 | **+0.089 ± 0.044** |
| nonsense, self-citation, Latin | glyph / start+ending | −0.000, +0.002, +0.003 / +0.007, +0.007, +0.008 | +0.004 ± 0.003 |
| known ciphers (Rounds 4–12) | any | | +1.2 to +2.6 |

**Result:**
- **The noise band is about ±0.04 around +0.08.** Every "change" of up to 0.1 reported in Rounds 6, 9 and 12 lies inside it.
- **Voynich sits reliably above nonsense.** All 12 Voynich runs beat all 6 nonsense runs: about +0.08 against +0.004, some 20 times more.
- **It sits far below a broken cipher**, 15 to 30 times below.
- **Dictionary hits do not separate them.** Nonsense under the glyph rule scores 6.8–13.5 per 1,000 characters, and Voynich 0.9–12.5.

So the small word-order residue that every decipherment round found is real, not noise. Round 13 suggests where it comes from: the word-junction rule inside lines, where the end of a word predicts the start of the next with 0.24 bits. Any letter key turns that rule into cross-word letter patterns that a word shuffle destroys. The self-citation nonsense lacks the junction rule (0.014), which is why it scores about 0. The next test, Round 17, checks this directly: nonsense *with* a junction habit should then score like Voynich.

## Round 17: nonsense with a word-junction habit (`analysis/python_legacy/junction.py`, `analysis/results/junction_out.txt`)

This round builds on the Round 3 copy-and-change generator. Its added word-junction habit works like this:
- **Candidates:** for each new word, the scribe draws 12 candidates by copying, and sometimes changing, words from recent lines.
- **Junction weighting:** the scribe picks a candidate weighted by how well its first glyph follows the previous word's last glyph. The weights come from Voynich B's junction ratios raised to a power β.
- **Line reset:** the habit restarts at every line.
- **Edge forms:** line-first candidates are favoured by Voynich's line-start glyph ratio, and line-last candidates by its line-end ending ratio. Line-final *a-* endings become *-am* 45% of the time.

The following are **not fitted** and so test the model: the word-order gap, near-variant rate, topic clustering, Zipf slope, h2, type/token ratio and word length.

| text | junction inside / across | line-first *p-* | line-last *-am* | **word-order gap** | near-variant | topic | h2 | ttr | word len |
|---|---|---|---|---|---|---|---|---|---|
| **Voynich B** | 0.240 / 0.019 | 12.3% | 15.3% | **0.196** | 0.182 | 0.215 | 1.99 | 0.211 | 5.06 |
| copy-and-change, Round 3 | 0.004 / 0.017 | 1.4% | 2.2% | 0.051 | 0.263 | 0.691 | 1.89 | 0.190 | 5.27 |
| + junction β = 1 | 0.271 / 0.086 | 42.5% | 58.9% | 0.050 | 0.276 | 0.672 | 1.73 | 0.195 | 6.11 |
| + junction β = 3 | 0.874 / 0.087 | 49.2% | 24.7% | **0.346** | 0.265 | 0.804 | 1.83 | 0.188 | 5.64 |
| + junction β = 2, copy runs 0.45 | 0.769 / 0.016 | 42.3% | 44.1% | **0.129** | 0.218 | 0.677 | 2.16 | 0.295 | 6.52 |
| + junction β = 2, no line reset | 0.653 / 0.432 | 20.3% | 49.4% | **0.188** | 0.281 | 0.808 | 1.81 | 0.154 | 5.25 |
| + junction β = 2 (two settings) | 0.84–1.11 / 0.33–0.35 | 6% | 18–20% | 0.000 | 0.07–0.13 | 0.46–0.83 | 1.4–1.6 | 0.09 | **2.5–2.7** (collapsed) |

**Result: a half-success, and Round 18 corrects it.** The settings that reached Voynich's word-order gap all made the junction link 3 to 4 times stronger than Voynich's (0.77–0.87 against 0.24). The same table also shows topic clustering 2 to 4 times too high, line-edge rates overshot, and two runs collapsing into short repeated words. Round 18 fits the generator properly.

## Round 18: the fitted generator, and how much of Voynich word order sits in the word edges (`rust/junction`, `analysis/results/junction_fit.txt`, `junction_shuffle.txt`)

**The fit.** This is a Rust port of the Round 17 generator. It searched 1,200 random settings, then reran the best 12 five times each. It fits 12 properties at once:
- h2, word length and its spread, type/token ratio, Zipf slope;
- near-variant and repeat rates, topic clustering;
- the junction link inside lines and across breaks;
- line-first *p-* and line-last *-am*.

**The word-order gap is held out:** it is not fitted, so it tests the model. A quarter of the settings have no junction habit, as a control.

| | fit distance (lower is better) | junction link inside / across | topic | **word-order gap (held out)** |
|---|---|---|---|---|
| **Voynich B** | – | 0.253 / 0.020 | 0.215 | **0.246** |
| best 8 settings with the junction habit | 1.32–2.36 | 0.17–0.36 / 0.00–0.01 | 0.04–0.39 | **0.04–0.11** |
| best 4 settings without it | 2.55–3.03 | 0.00 / 0.00 | 0.15–0.19 | **0.00–0.03** |

The habit roughly halves the fit distance. Once its strength matches Voynich's, the held-out gap reaches only a quarter to a half of Voynich's. **A last-glyph → first-glyph habit does not explain Voynich word order.**

**Where Voynich's word order sits.** Every word is permuted only among words with the same line position (first, middle, last) and the same first and last glyphs. So every glyph junction and line-edge habit stays exactly as it was, and only which word follows which is scrambled. The same is done to Latin and Italian cut into Voynich-length lines. The variant "in 25-line blocks" keeps each word within its own stretch of text, which keeps topic clustering.

| text | original gap | keep 1+1 glyphs | keep 2+2 glyphs | keep 1+1, in blocks | keep 2+2, in blocks |
|---|---|---|---|---|---|
| **Voynich B** | **0.246** | 0.139 (57%) | 0.181 (74%) | 0.172 (70%) | 0.208 (85%) |
| Latin (Caesar) | 0.361 | 0.127 (35%) | 0.321 (89%) | 0.205 (57%) | 0.352 (98%) |
| Italian (Dante) | 0.482 | 0.309 (64%) | 0.470 (98%) | 0.359 (74%) | 0.475 (99%) |

The spread over 5 shuffles is about 0.02–0.03.

**Result:**
- **Edges hold more than half.** About 57–70% of Voynich's word order is carried by its words' first and last glyphs. That share is between Latin's and Italian's. In real languages, edge glyphs carry grammar: Latin case endings, and Italian's short function words, which the edges alone identify.
- **Word identity holds the rest.** The remaining 0.07–0.11 depends on which whole word follows which. That is about half the absolute size of the same part in Latin (0.16–0.23) and Italian (0.12–0.17), but clearly more than zero.
- **The fitted generator falls short twice:**
  - Voynich's edge-level order (0.14–0.17) is richer than a last → first junction habit produces (0.07).
  - It has no word-level order at all.

**Which word pairs carry the word-level part?** (`junction pairs`, `analysis/results/junction_pairs.txt`.) The measure is the information in adjacent pairs of the 200 commonest words beyond what the edge-keeping shuffle keeps, in nats per 1,000 pairs. The real text is compared with 5 shuffled copies (± sd).

| text | same word twice | one-edit neighbours (*qokedy qokeedy*) | other pairs |
|---|---|---|---|
| **Voynich B** | **+2.9** (± 0.7) | **+4.4** (± 0.7) | **+15.9** (± 2.9) |
| Latin | −0.6 | −0.2 | +16.5 (± 2.5) |
| Italian | −0.8 | −0.4 | +32.0 (± 2.5) |

- **Among common words, Voynich's word-pair preferences are as strong as Latin's** and half Italian's.
- **They are spread across the whole text, not clumped.** Its 32 strongest pairs (seen 4+ times, more than twice the expected) occur in different 25-line blocks 94% of the time, like Latin's (96%) and Italian's (97%). Examples: *l chedy*, *ol sheey*, *sheedy qokeedy*, *aiin otar*, *qoky daiin*. Local copying, where a phrase is repeated nearby, would clump them.
- **Voynich alone has a copying signature.** It shows excess same-word and one-edit adjacent pairs, which neither language has.
- **Caveat:** counted over all pairs, rare words included, Voynich shows no excess while Latin and Italian do. Its many rare variant words drown the signal there. Among common words it is clear (5 sd).

**What this means for the question.** Voynich word order is structured on two levels, as in language. Glyph edges carry most of it. A smaller word-level part remains: text-wide preferences between common words, as strong as Latin's, alongside a copying signature that real languages lack. No copying generator tested produces the text-wide preferences. This counts against simple local-copying nonsense. It does not show meaning: a procedure with a fixed table of preferred word pairs would produce it too, and that has not been tested.

## Round 19: nonsense with the fitted junction habit leaves half of Voynich's decipherment residue (`analysis/python_legacy/residue.py`, `analysis/results/residue_runs.txt`)

The Round 4b solver, now the Rust port in `rust/solver`, was run on the best-fitting Round 18 generator text with the junction habit, and on Voynich B again with the same solver. Latin model, 3 seeds per unit rule. The word-order gain is measured on unseen pages.

| text | glyph rule | start+ending rule | mean of all runs |
|---|---|---|---|
| **Voynich B** (this round) | +0.091, +0.106, +0.044 | +0.009, +0.022, +0.088 | |
| **Voynich B**, this round and Round 16 (18 runs) | | | **+0.075 ± 0.040** |
| generator with the fitted junction habit (6 runs) | +0.059, +0.035, +0.054 | +0.031, +0.012, +0.059 | **+0.042 ± 0.019** |
| copy-and-change nonsense without the habit (Round 16, 6 runs) | | | +0.004 ± 0.003 |
| ciphers I built, broken (Rounds 4–12) | | | +1.2 to +2.6 |

**Result: about half of the residue is explained without meaning.**
- **Meaningless text with a Voynich-strength junction habit leaves +0.042.** That is ten times the habit-free nonsense, and over half of Voynich's +0.075.
- **The remaining +0.033 is borderline** (t = 2.75, with 18 Voynich runs against 6 generator runs). It is also what Round 18 would predict: Voynich's edge-level order is richer than the generator's single junction rule, and Voynich has word-level preferences the generator lacks.
- **The residue is no longer evidence for a message.** It is 15 to 30 times below any broken cipher, half of it comes from a habit that needs no meaning, and the rest matches structure Round 18 already found in word order.

## Round 20: a meaningless generator with a fixed word table reproduces Voynich word order (`rust/junction`, mode `grammar`; `analysis/results/grammar_fit.txt`)

The Round 18 generator gets one more habit: a fixed random "grammar". Each word gets one of K hidden classes from a hash of its spelling, so the classes ignore what the word looks like. A random table, fixed for the whole text, favours some class pairs over others, with strength d. The search ran 1,200 settings and reran the best 12 five times each.
- **Fitted:** the same 12 properties as Round 18.
- **Held out:** the word-order gap.
- **Measured:** the word-pair preferences and the edge part of word order (from Round 18), for one text per setting.

| | fit distance | **word-order gap (held out)** | word-pair preferences beyond edges | word order kept by first/last glyphs |
|---|---|---|---|---|
| **Voynich B** | – | **0.246** | **20.1** | **0.171** |
| best setting with the grammar (K = 16, d = 2) | **1.20** (best of any generator) | 0.296 ± 0.045 | 44.0 | 0.131 |
| other grammar settings (K = 4–64, d = 0.5–3) | 1.69–3.97 | 0.09–0.35 | −8 to 57 (K = 8, d = 1: 17.3) | 0.04–0.13 |
| best 4 settings without the grammar | 1.49–1.84 | 0.06–0.09 | 0–9 | 0.05–0.12 |

**Result:**
- **Word order is no longer evidence for meaning.** A meaningless procedure with a fixed table of preferred word-class pairs reaches and passes Voynich's word-order gap and its text-wide word-pair preferences. It also fits the other properties better than any earlier generator.
- **This is an existence proof, not a prediction.** The table's strength is barely constrained by the fitted properties, so it can be tuned to give any gap from 0.09 to 0.35.
- **One mismatch remains.** No setting carries as much word order in the words' first and last glyphs (at most 0.131 against Voynich's 0.171). The generator's classes ignore spelling, while Voynich's word classes show in their edges, as grammatical classes do in Latin and Italian through endings and short function words.
- **The obvious fix would likely close that gap too.** That is a generator whose classes are read off the word's start and end. But the fix shows the limit of the method. "Word classes marked by affixes, with preferred class sequences" describes a language's morphology and syntax just as well as a rule-based generator. Statistics of this kind cannot tell the two apart.

## Round 21: word classes read from the spelling (`rust/junction`, mode `edgegrammar`; `analysis/results/edgegrammar_fit.txt`)

This round repeats Round 20, but a word's class now comes from its first glyph and its ending (*-aiin, -ar, -ol, -edy, -y* …), so the classes show in the spelling, as grammatical classes do in Latin and Italian.

| | fit distance | word-order gap (held out) | word-pair preferences | word order kept by first/last glyphs | share kept by edges |
|---|---|---|---|---|---|
| **Voynich B** | – | **0.246** | **20.1** | **0.171** | **70%** |
| spelling classes, K = 32, d = 1 | 1.56 | 0.158 | 19.6 | 0.115 | 73% |
| spelling classes, K = 16, d = 2 (best fit) | 1.46 | 0.307 | 50.6 | 0.088 | 29% |
| spelling classes, other settings | 1.65–2.46 | 0.05–0.39 | −2 to 73 | 0.05–0.11 | 25–84% |
| hashed classes (Round 20) | 1.20–3.97 | 0.09–0.35 | −8 to 57 | 0.04–0.13 | 20–55% |

**Result: close, but not matched at full strength.**
- **One setting matches the pattern.** K = 32, d = 1 reproduces Voynich's word-pair preferences (19.6 against 20.1) and its share of order carried by word edges (73% against 70%).
- **But at only about two thirds of the magnitude:** a gap of 0.158 against 0.246, and an edge part of 0.115 against 0.171.
- **Turning the table up overshoots.** Stronger settings push the gap past Voynich's, but they put the extra order into whole-word sequences (copy runs), not edges.
- **Nothing measured looks out of reach of a meaningless procedure.** The remaining gap is one of degree. A search that also fitted these three numbers would probably close it, but they would then no longer be a test.
- **This is the ceiling of the method.** The procedure that comes this close has word classes marked by their start and end glyphs and preferred class sequences. That is also a description of a language with inflection and word order. From statistics alone the two cannot be told apart.

## Round 22: decipher the grammar layer — are Voynich word endings Latin, Italian or German inflections? (`rust/junction`, mode `endings`; `analysis/results/endings_out.txt`)

Rounds 18–21 show that Voynich word classes are marked by word edges, as grammar is in inflected languages. This round tries to decode that layer directly.
- **Ending classes:** every word is reduced to its ending (its last two glyphs or letters; the 14 commonest endings plus "other"). This rule is the same for every text.
- **The key:** a one-to-one key maps a text's 15 ending classes onto a language's 15. It is chosen to make adjacent endings follow that language's ending-pair statistics, for example agreement such as *suas copias*.
- **Fitting and scoring:** the key is fitted on the even 25-line blocks by annealing (40 restarts) and scored on the odd blocks it never saw.
- **Two measures:** "bits over own" is how much worse the language's statistics explain the text than the text's own statistics do (0 = perfect). "Gain kept" is the share of the text's own word-order structure that the language's statistics capture.

| text | into Latin: bits over own / gain kept | into Italian | into German |
|---|---|---|---|
| the language itself, endings relabeled at random (control) | **0.000 / 100%, key 15 of 15 right** | **0.000 / 100%, 15 of 15** | **0.000 / 100%, 15 of 15** |
| a wrong real language (the other two) | 0.13–0.25 / 13–46% | 0.37–0.48 / 48–54% | 0.17–0.38 / 17–20% |
| meaningless generators (Rounds 18–21) | 0.35–0.38 / 28–71% | 1.16–1.31 / 51–79% | 0.21–0.30 / 45–79% |
| **Voynich B** | **0.56** / 49% | **1.50** / 113% | **0.40** / 55% |
| **Voynich A** | **0.78** / none | **1.87** / none | **0.69** / none |

**Result: the ending layer does not decode as Latin, Italian or German inflection.**
- **The method works.** A real language with scrambled ending labels is decoded perfectly every time.
- **Voynich fits worst of all.** Under the best possible key, Voynich's ending sequences fit each language worse than a wrong real language does, and worse than the meaningless generator texts.
- **Voynich A has almost no ending-to-ending structure.** Its own word-order gain from endings is 0.056, against 0.09–0.12 for the three languages.
- **Voynich B has more than any of the three languages** (0.144). That fits the strong junction and repetition habits of Rounds 13–21, not inflection.
- **The keys mean nothing.** For example, B → Latin gives *-in* = *-um* and *-ey* = *-is*. Each language gets a different key, and none fits.

## Round 23: six more languages — Czech, Catalan, Occitan, Greek, Hebrew, Arabic (`rust/solver` `prep_langs`, `decipher`, `codebook_run`, `syllabic` with a language list; `rust/junction` `endings`; `analysis/results/langs_*`)

**Texts** (public domain; downloaded with the user's OK):
- **Czech:** Dostoyevsky's *Notes from the House of the Dead* in Czech translation, plus Čapek's *R.U.R.* (127,486 words).
- **Catalan:** Maspons i Labrós, *Lo rondallayre*, 1871 (31,127 words).
- **Occitan:** the Provençal cantos of Mistral's *Lou Pouèmo dóu Rose*, plus Ader's Gascon *Lou catounet gascoun* of 1607 (32,451 words).
- **Greek:** Homer's *Iliad* in Pallis's modern Greek (111,793 words).
- **Hebrew:** the Westminster Leningrad Codex, consonants only (308,657 words).
- **Arabic:** the Quran, Tanzil "Simple Clean" text (78,248 words).

**How they were prepared:**
- Accents were dropped.
- Greek, Hebrew and Arabic letters were mapped one-to-one onto a–z. Hebrew final forms are merged with their ordinary forms. Arabic merges a few rare letters so that it fits in 26.
- Every attack used the same settings, seeds and unit rules as in Rounds 4–7 and 22.
- Each cipher test was built from the second half of a text and scored with a model trained on its first half. Voynich B was scored against the model of the whole text.

The table gives the word-order gain on unseen pages: how many bits per letter (codebook: per word) the decoding loses when its words are shuffled.

| design | broken test ciphers (gain) | Voynich B | nonsense |
|---|---|---|---|
| glyph for letter | **all 6** (0.70–1.23) | 0.045–0.103 | −0.008 to 0.009 |
| two letters per word, plain | **5 of 6** (1.03–1.92); Occitan failed (0.25) | −0.007 to 0.118 | −0.017 to 0.011 |
| two letters per word, homophonic | **Czech, Catalan only** (1.78, 1.95); Occitan, Greek, Hebrew, Arabic failed (0.07–0.27) | (same runs as above) | |
| one Voynich word per letter, homophonic | **all 6** (1.33–2.79) | −0.013 to 0.137 | −0.015 to 0.060 |
| word-for-word codebook (300 commonest words) | **all 6** (0.24–0.76; 17–36% of words right) | 0.051–0.102 | −0.007 to 0.022 |
| syllabary (Czech, Catalan, Occitan) | **all 3** (0.14–0.22; 53–69% real words) | −0.016 to 0.043; 21–42% real words | 0.000–0.009; 29–40% real words |

**The ending layer** (Round 22's method, now with nine language models):
- **The method works:** every language with its endings relabeled at random is decoded perfectly, 15 of 15 endings right.
- **Voynich B fits worst in every model.** "Bits over own" for Voynich B is 1.51 for Czech, 1.22 Catalan, 1.40 Occitan, 0.92 Greek, 1.52 Hebrew and 0.80 Arabic. For Latin, Italian and German it is 0.56, 1.50 and 0.40.
- **The comparisons:**
  - Wrong real languages score 0.07–0.53.
  - The meaningless generators of Rounds 18–21 score 0.21–1.33.
  - Under eight of the nine models, Voynich B fits worse than every wrong real language. The exception is German, where Hebrew fits slightly worse (0.42 against Voynich's 0.40).
  - Under all nine models, Voynich B fits worse than all three meaningless imitations of itself.
- **The keys pair endings by frequency rank and mean nothing.** Voynich's commonest ending, *-dy*, goes to "other" in every one of the six new languages.

**Result: none of these designs decodes Voynich B as Czech, Catalan, Occitan, Greek, Hebrew or Arabic.**
- **A design counts as ruled out only where its own test cipher was broken on unseen pages.** In those cases Voynich gets at most 10% of the broken cipher's gain at letter level, and 7–32% for the codebook and syllabary.
- **Voynich is sometimes a little above nonsense.** This is the same small leftover found for Latin, Italian and German, and Round 19 traced it to the junction and repetition habits. Two things show it belongs to Voynich itself, not to a language:
  - It is about the same size whichever of the nine languages is tried. For the codebook it is 0.05–0.10 bits per word in every language.
  - Those languages cannot all be right.
- **No Voynich decoding reads as text.**
  - Dictionary hits per 1,000 letters stand out only for the Hebrew and Arabic glyph keys: 24 and 27, against 15 and 12 for nonsense and 45 and 50 for the broken ciphers.
  - Those hits come from the same few common clusters repeated over and over, as in the nonsense decodings. The Arabic sample, for example, reads *…tyimaatyimaatymakataymabala…*.
  - Word order adds nothing beyond the nonsense level (gain 0.045 and 0.075).
- **What stays open:**
  - The homophonic two-letter cipher in Occitan, Greek, Hebrew and Arabic, and the plain one in Occitan: the solver could not break even my own cipher there. The Occitan text may be too small for a good letter model.
  - A syllabary in Greek, Hebrew or Arabic. It was not run, because syllables are cut at a–e–i–o–u–y, and the Greek mapping does not keep its vowels on those letters while Hebrew and Arabic don't write vowels.
  - Medieval forms of these languages. The texts are 17th- to 20th-century, except the Hebrew and the Arabic.

## Round 24: what lines do to words — room left, the first line, the -edy/-ey thinning (`rust/solver` `linestats`, `analysis/results/linestats_out.txt`)

This round only counts; there is no solver.
- **Line width** is measured in characters plus spaces.
- **Paragraph-last lines are left out**, since they end early.
- **The null** shuffles each page's words among its lines and keeps each line's word count.
- **Controls:** Caesar and Dante wrapped at 56 characters; Caesar cut into Voynich B's word counts with no regard to width; and the self-citation nonsense in its own lines.

*The Voynich figures in this round were corrected in Round 53. The first version counted most paragraph-last lines, which end early, as full lines, and most paragraph-first lines as ordinary ones.*

**1. Lines are fitted to the space, most of all at the end of the line.**

| text | line-width variance, real / null | words per line vs mean word length | first word, narrowest → widest third | last word, narrowest → widest third |
|---|---|---|---|---|
| Voynich B | 0.48 | −0.59 (null 0.01) | 6.01 → 5.15 | **5.17 → 3.86** |
| Voynich B, without paragraph-first lines | – | – | 5.65 → 4.94 | **5.05 → 3.77** |
| Voynich A | 0.56 | −0.53 | 5.67 → 5.00 | **5.17 → 4.09** |
| Voynich A, without paragraph-first lines | – | – | 5.51 → 4.67 | **5.19 → 4.12** |
| Caesar, wrapped | 0.06 | −0.91 | 8.89 → 5.38 | 7.94 → 4.07 |
| Dante, wrapped | 0.05 | −0.93 | 6.33 → 3.43 | 5.17 → 2.53 |
| Caesar in B's word counts | 0.98 | +0.07 | 6.06 → 5.79 | 6.01 → 6.00 |
| nonsense, own lines | 1.00 | +0.01 | 5.16 → 5.29 | 5.30 → 5.21 |

The last two columns sort lines into thirds by how wide the words between the first and last word are, relative to the page.
- **Lines adapt to the space, but loosely.** Voynich lines with more words have shorter words, and line widths vary less than chance (0.48–0.56 of the null). Wrapped prose is much tighter (0.05–0.06); text cut with no regard to width shows nothing.
- **The last word adapts most, but not alone.** In wrapped prose the first and last words both shrink when the middle is wide: the whole line shares one width. In Voynich B the last word shrinks by 1.3 glyphs and the first by 0.7–0.9; in A by 1.1 and 0.7–0.8. The first version said the first word hardly changes; that was an artefact of the paragraph-mark error.
- **So the scribe fits the line to the room left, above all its last word.**

**2. The paragraph's first line is its own class, and not only because of p and f.**
- **The test:** the distance (JSD) between the word forms of first lines (words 2 onwards) and of all other lines, against random line sets of the same size from the same pages.
- **As written:** z = +26.3 in B and +16.6 in A.
- **Reading p as k and f as t barely helps:** z = +22.1 and +9.6.
- **Gallows at a glance:** 18.2% of first-line words (2 onwards) contain *p* or *f*, against 1.2% elsewhere in B (A: 19.5% against 1.3%). Their *k*/*t* share drops (45.6% against 49.3%; A: 30.5% against 43.1%), but the share with any gallows rises (62.7% against 50.4%).
- **Why the mapping doesn't help:** the read-as-k forms that stand out are *okchedy* (48 times, 8 times its share elsewhere), *qokchedy*, *okchdy*, *ykchdy* and *qotchedy*. These forms are rare elsewhere, because *p* and *f* sit before *ch*, where *k* and *t* seldom do.
- **So *p* and *f* are not ornamental *k* and *t* in the same words.** The top line uses a different stock of word forms.
- **Possible readings:** a heading or register in a real text, or a line-start rule in a generator.

**3. The -edy/-ey thinning at line end is a last-word ending shift, and partly a space-saving one.**
- **Only the last slot drops.** Share of *-edy/-ey* words in B, lines of 6+ words, by position: first 26%, 2nd 35%, 3rd 34%, middle 30%, penultimate 29%, last **13%**.
- **What gains at the last word (B, mid-line → last):** *-am* 0.4% → 13.5% and *-y* 9.0% → 19.6%. Smaller gains: *-dy* 5.9% → 8.1% and *-om* 0.0% → 1.3%.
- **What loses:** *-edy*, *-eey*, *-ey*, *-eedy*, *-ar*, *-aiin* and *-r*. In A, *-ol* and *-or* also collapse (15.0% → 3.9% and 9.0% → 2.1%).
- **Partly the same stems with a different ending, partly other words.**
  - Words whose stem takes *-edy/-ey* mid-line fall only to 0.70× at line end, while *-edy/-ey* words themselves fall to 0.44×.
  - In B, *ch-* and *sh-* keep their *-edy* at line end (*ch-*: 36% → 36%; *sh-*: 42% → 48%).
  - The *q/o*-gallows stems swap endings: *qok-* goes from mostly *-eedy/-edy/-ain/-eey* mid-line to mostly *-y* (23%) and *-am* (17%) at line end. *ok-*, *ot-* and *qot-* move to *-am* and *-y* the same way.
- **Room left drives a small part of it.** From the narrowest to the widest middle third:
  - the last word's *-edy/-ey* share falls from 12.0% to 8.7% in B (A: 3.5% to 1.4%), and its *-y* rises from 18.3% to 25.0% (A: 18.4% to 24.1%);
  - *-am* does not rise with fullness in B (15.5%, 16.8%, 12.9%), and only slightly in A (5.2% to 7.3%). The first version said it rises from 9.6% to 15.5% in B. That came from paragraph-last lines, which end early and rarely take *-am*, being counted as emptier full lines;
  - the first word's *-edy/-ey* share stays at 25–28%.
- **Most of it is a fixed convention.** Even in the emptiest lines, the last word of B carries *-am* in 15.5% of cases against 0.4% mid-line, and *-edy/-ey* less often.

**What it means for the question:**
- **Two things happen at the line end:** a fixed ending convention (*-am*, *-y*), and shorter words when space runs short. The *-am* itself does not depend on the space left (Rounds 50 and 53).
- **This does not decide meaning.** Latin scribes shortened line-final words with abbreviation signs when space ran out (Round 47: one of 21 manuscripts does this, at a quarter of Voynich's strength at most), and a cipher with variant spellings or a generator could do the same.
- **It is a further constraint on any decipherment.** Line-final endings partly encode the place on the line rather than the text. A key has to read *-am* and *-y* at line end as variants of longer endings.

## Round 25: decipher with the paragraph's whole first line as its own class (`rust/solver` `firstline`, `analysis/results/firstline_runs.txt`)

Round 24 found that a paragraph's first line uses its own word forms. This round repeats Round 8 with every word of a first line in one class 'F', with its own key table. Other lines keep line-first, line-last and middle classes.
- **Known-answer tests:** Latin (glyph substitution) and Italian (two letters per word), laid out in Voynich B's lines, with a different random table per class.
- **The score:** the class-preserving word-order gain on unseen pages (Round 8).

| text | glyph | two letters per word |
|---|---|---|
| known Latin / Italian cipher, tagged | **+1.207** | **+1.585** |
| the same, tags ignored | +0.500 | +0.045 |
| nonsense | +0.006 | −0.001 |
| Voynich B (Latin / Italian / German) | +0.104 / +0.094 / +0.023 | +0.015 / +0.031 / +0.013 |
| Voynich A (Latin / Italian) | +0.085 / +0.056 | +0.027 / −0.024 |

The table is from the Round 53 rerun. The first version gave most first lines no tag of their own, because it missed two thirds of the paragraph starts, so this round only now tests what it set out to test.

**Result: no decipherment.**
- **The tags matter for a real cipher.** Without them the known ciphers are mostly not broken.
- **Voynich stays where it was in Round 8,** at most 9% of the known ciphers' gain, inside the single-run spread of Round 16.
- **The first line's own vocabulary is not a separate cipher table** of Latin, Italian or German under these designs.

## Round 26: the homophonic two-letter cipher, retried with more search (`rust/solver` `homophonic`, `analysis/results/homophonic_runs.txt`, `homophonic_voynich_runs.txt`)

In Round 4b the Latin homophonic two-letter cipher was broken once in two runs. In Round 23 it failed in Occitan, Greek, Hebrew and Arabic.
- **The retest:** the Round 23 test cipher of each language, solved with 8 and 32 restarts and three seeds each.
- **A diagnostic, also printed:** the true plaintext's bits per letter under the same model, on the training pages.
  - **Found key worse than the truth:** the search failed, and more search can help.
  - **Found key better than the truth:** the model cannot recognise the right answer.
- **A selection rule, fixed in advance:** keep the run with the lowest training score. It never looks at the test pages, so it applies to Voynich exactly as to the test ciphers.

| language | broken, 8 restarts | broken, 32 restarts | failed runs: found key vs truth (bits/letter) | test cipher, chosen run | Voynich B, chosen run (all runs) |
|---|---|---|---|---|---|
| Latin | 0 of 3 | 1 of 3 | 3.07–3.14 vs 2.78 (search) | **+1.942** | +0.037 (+0.037 to +0.121) |
| Occitan | 1 of 3 | 3 of 3 | 3.29–3.30 vs 2.90 (search) | **+1.783** | +0.111 (+0.107 to +0.122) |
| Greek | 1 of 3 | 2 of 3 | 3.26–3.30 vs 2.87 (search) | **+1.900** | +0.028 (+0.011 to +0.028) |
| Hebrew | 2 of 3 | 3 of 3 | 3.41 vs 3.30 (search) | **+1.071** | +0.062 / +0.077 (tie) |
| Arabic | 0 of 3 | 0 of 3 | 3.08–3.11 vs 3.19 (**model**) | +0.084 (not broken) | not run |

Voynich B uses the same unit rule, restarts and seeds as the test ciphers, against a letter model of the whole text. Nonsense under the same unit rule scored −0.003 to +0.011 in Round 23.

**Results:**
- **Every failure except Arabic was a search failure.** With 32 restarts and the lowest-training-score rule, all four test ciphers are broken.
- **Voynich B stays at 2–7% of the broken ciphers' gain.** That is the same small residue as every other letter-level round, not a decipherment.
- **The homophonic two-letter cipher is now ruled out for Latin, Occitan, Greek and Hebrew,** at this sensitivity.
- **The plain two-letter cipher in Occitan,** which failed in Round 23 with 8 restarts, is broken in 3 of 3 runs with 32 restarts (+1.756 to +1.763; `analysis/results/plain_occitan_runs.txt`). Voynich B under the same unit rule and restarts scores +0.107 to +0.122 (above), so this design is now ruled out for Occitan too.
- **Arabic cannot be tested this way.** The model prefers a wrong key to the true plaintext, so more search would not help. The likely cause is the merged rare letters and missing vowels of the Arabic letter set.

## Round 27: run-to-run spread of the codebook and syllabary tests (`rust/solver` `codebook_run`, `syllabic` with a seed argument; `analysis/results/codebook_seeds_runs.txt`, `syllabic_seeds_runs.txt`)

Rounds 5 and 7 were single runs. Each job was rerun with four more solver seeds, five runs in all, with the texts and keys unchanged.

**Codebook (300 words), word-order gain across five seeds:**

| text | gain |
|---|---|
| known Italian codebook / Italian homophonic book / Latin codebook | +0.406 to +0.453 / +0.381 to +0.400 / +0.152 to +0.184 |
| nonsense (grille / self-citation) | −0.005 to +0.008 / −0.004 to +0.016 |
| Voynich B (Latin / Italian / German) | +0.055 to +0.072 / +0.035 to +0.075 / +0.036 to +0.069 |
| Voynich A (Latin / Italian) | +0.021 to +0.077 / −0.003 to +0.010 |

**Syllabary, word-order gain (share of decoded test words that are real words) across five seeds:**

| text | gain (real words) |
|---|---|
| known Latin / Italian / Italian homophonic syllabary | +0.139 to +0.213 (52–55%) / +0.118 to +0.131 (64–66%) / +0.275 to +0.336 (67–69%) |
| nonsense (all six jobs) | −0.011 to +0.008 (7–47%) |
| Voynich B (all five jobs) | −0.032 to +0.015 (14–47%) |
| Voynich A (both jobs) | −0.014 to +0.015 (19–37%) |

**Results:**
- **The single-run scores were typical.** Every known codebook and syllabary was broken in all five runs.
- **Syllabary: Voynich's word-order gain is indistinguishable from nonsense in every run.**
- **The real-word share stays a few points above nonsense in some jobs,** as Round 7 found: Voynich B Italian [chunks] 31–38% against 27–30%, Latin [pre+suf] 23–30% against 16–19%. Latin [chunks] shows no excess (14–22% against 16–25%). This share ignores word order, so it measures spelling, not message.
- **Codebook: Voynich B sits slightly above nonsense in every run.**
  - **What it is:** a steady residue, the size of the Round 18–19 word-junction habit, not a decipherment.
  - **Against Latin** it reaches 30–47% of the known Latin codebook's gain. That is because Latin word order is loose and the known Latin codebook scores low. Its decoded text still does not read.
  - **The same size in all nine languages tried** (Round 23), which cannot all be right.

## Round 28: other unit cuts — glyph pairs, open syllables, Stolfi-style layers (`rust/solver` `glyphpairs`, `syllabic ... open`, `glyphpairs ... layers`; `analysis/results/glyphpairs_runs.txt`, `syllabic_open_runs.txt`, `layers_runs.txt`)

**The cut:** every two consecutive glyphs of a word stand for one plaintext letter; an odd last glyph is a unit of its own. Voynich B has 2.35 such units per word and 378 unit types.
- **Known-answer tests:** Latin and Italian written with a random table of 26 glyph pairs, 1–3 letters per word. Every one of the 23,078 cipher words splits back into its letter pairs.
- **Settings:** the same solver as Round 4, and the same train/test split.

| text | word-order gain |
|---|---|
| known Latin / Italian glyph-pair cipher | **+1.809** / **+1.616** |
| nonsense (Latin / Italian model) | +0.014 / +0.011 |
| Voynich B (Latin / Italian / German) | +0.060 / +0.050 / +0.090 |
| Voynich A (Latin / Italian) | +0.054 / +0.032 |

**Result: no decipherment.**
- **Both test ciphers are broken,** and their decoded test pages read as Latin and Italian.
- **Voynich stays at 2–5% of their gain,** and its decoded pages are letter soup.
- **German dictionary hits mean nothing here.** Voynich under German scores 41 hits per 1,000 letters, but German dictionary hits are high for nonsense too (Round 23).

**Open syllables.** Round 7 cut the plaintext into syllables as VC.CV (*ques-to*). This repeats all 17 Round 7 jobs with open syllables, CV.CV (*que-sto*): the whole consonant cluster between two vowels starts the next syllable. Voynich's units are unchanged; only the plaintext side's syllables change.

| text | word-order gain | decoded test words that are real words |
|---|---|---|
| known Latin / Italian / Italian homophonic syllabary | **+0.106** / **+0.131** / **+0.226** | 48% / 64% / 70% |
| nonsense (all six jobs) | −0.007 to +0.002 | 8–36% |
| Voynich B (all five jobs) | −0.024 to +0.013 | 20–45% |
| Voynich A (both jobs) | +0.007 / +0.011 | 30% / 36% |

**Result: no decipherment.** All three known syllabaries are broken, and Voynich's word-order gain stays at nonsense level.

**Stolfi-style layers.** Each glyph is put in one of three layers, and each maximal run of one layer inside a word is one unit, read as one letter.
- **The layers:**
  - core: gallows *k t p f* and *ckh cth cph cfh*;
  - mantle: benches *ch sh* and *e*;
  - crust: everything else.
- **Voynich B under this cut:** 2.60 units per word, 935 unit types. The commonest are *k, y, dy, o, qo, t, che, ch, ee, e, ol, she, aiin*.
- **Known-answer tests:** each letter gets three forms, one per layer, and each unit takes a layer other than the previous unit's. This makes a homophonic cipher with 78 forms, and every one of the 23,078 cipher words splits back exactly.

| text | word-order gain |
|---|---|
| known Latin / Italian layer cipher | **+1.823** / **+1.593** |
| nonsense (Latin / Italian model) | −0.005 / −0.003 |
| Voynich B (Latin / Italian / German) | +0.051 / +0.054 / +0.092 |
| Voynich A (Latin / Italian) | +0.001 / +0.063 |

**Result: no decipherment.**
- **Both test ciphers are broken,** and their decodings read as Caesar and Dante.
- **Voynich stays at 0–6% of their gain,** and decodes to letter soup, for example *utenuduiinciiutiiusit…*.

## Round 29: a codebook of the 1,000 commonest words (`rust/solver` `codebook_run` with table size 1000, `analysis/results/codebook_1000_runs.txt`)

This repeats Round 5 with tables of 1,000 cipher words and 1,000 plaintext words instead of 300. The jobs, texts, solver and seeds are the same.

| text | 300 words: gain (decoded right) | 1,000 words: gain (decoded right) |
|---|---|---|
| known Italian codebook | +0.423 (23%) | **+0.450** (19%) |
| known Italian homophonic book | +0.384 (42%) | **+0.448** (31%) |
| known Latin codebook | +0.165 (19%) | **+0.229** (4%) |
| nonsense (self-citation / grille) | −0.004 / −0.005 | +0.008 / −0.003 |
| Voynich B (Latin / Italian / German) | +0.061 / +0.069 / +0.060 | +0.072 / +0.080 / +0.040 |
| Voynich A (Latin / Italian) | +0.021 / −0.003 | +0.007 / −0.003 |

**Results:**
- **The larger table does not help Voynich.** Voynich B stays at 18–31% of the known codebooks' gain, inside its Round 27 spread for 300 words. Voynich A stays at nonsense level.
- **The larger table is harder for the solver.** The known Latin codebook is only weakly broken: its gain rises, but only 4% of words decode right. So this round is a weaker test for Latin than for Italian.
- **Codebooks mixed with spelled-out words (nomenclators) remain untested.**

## Round 30: do my fitted meaningless generators reach Voynich's real-word share? (`rust/solver` `syllabic ... gen=<text>`, `analysis/results/syllabic_generators_runs.txt`)

In Rounds 7 and 27, Voynich's syllabary decodings are real words a few points more often than the self-citation nonsense's. That share ignores word order. The question here is whether a generator that copies Voynich's spelling and word grammar also reaches it.
- **The texts:** Voynich B's five syllabary jobs were run unchanged on the three fitted generator texts of Rounds 18, 20 and 21. They are 20,000 words each, against Voynich B's 23,078.
  - the junction generator (Round 18);
  - the hidden-class grammar generator (Round 20);
  - the spelling-class grammar generator (Round 21).
- **Runs:** one per generator. The Voynich B and nonsense ranges below are over the five seeds of Round 27.

| job | three generators | self-citation nonsense | Voynich B |
|---|---|---|---|
| zones, Latin | 14–17% | 16–25% | 14–22% |
| zones, Italian | 25–26% | 27–30% | **31–38%** |
| zones, German | 14–20% | 20–26% | **22–28%** |
| start+ending, Latin | 16–20% | 16–19% | **23–30%** |
| start+ending, Italian | 32–34% | 38–47% | **42–47%** |

All 15 generator runs have word-order gains between −0.006 and +0.009, nonsense level.

**Result: the generators do not reproduce the excess.**
- **They fall at or below the simpler self-citation nonsense.** The self-citation nonsense copies and mutates real Voynich words.
- **Voynich B stays above every generator** in four of the five jobs, by 2 to 15 points (range against range).
- **What this means:** something in Voynich's word forms makes them decode into real syllable strings slightly more often. Whatever it is, the Round 18–21 generators, fitted to word order, word junctions and word classes, do not copy it.
- **What it does not mean:** a message. Word order stays flat, so the decoded words do not follow each other as a language does. It is a fact about the spelling, mostly explained in Round 32.

## Round 31: nomenclator — common words as code words, the rest spelled out (`rust/solver` `nomenclator`, `analysis/results/nomenclator_runs.txt`)

A nomenclator writes the commonest words as code words from a book and spells every other word out with a cipher alphabet. The code words cannot be read without the book, but the spelled-out words can.
- **The attack:** drop the 300 commonest cipher words and fit one glyph-substitution key to the rest, on train pages. The letter model is of the language's words outside its own 300 commonest.
- **Known-answer tests:** Latin and Italian nomenclators whose 300 code words are Voynich B's 300 commonest words. The other words are spelled out with a glyph substitution.
- **What is left after dropping:** 4,949 words (Latin test), 7,785 (Italian test), 7,749 (Voynich B), 4,122 (Voynich A), 8,946 (nonsense).

**The planned score failed its own known-answer test.**
- **What happened:** both test nomenclators are clearly broken. Their test pages decode to readable Caesar and Dante, for example *exanimatos vulneribusque confectos atrebates*. Yet their word-order gain is +0.006 and +0.002.
- **Why:** the spelled-out words are rare and stand far apart in the text, so their order carries almost no information.
- **The scores used instead:**
  - dictionary hits per 1,000 decoded letters;
  - the all-order gain: bits lost when the decoded letters themselves are shuffled.

  I picked them after seeing the test results, so the comparison with nonsense, scored the same way, is what carries weight.

| text | model | dictionary hits /1000 (× shuffled) | all-order gain |
|---|---|---|---|
| known Latin / Italian nomenclator | own | **18.3 (×117)** / **34.4 (×69)** | **+2.661** / **+2.276** |
| nonsense | Latin / Italian / German | 1.4 / 1.9 / 13.1 (×7.1) | +1.109 / +1.283 / +1.202 |
| Voynich B | Latin / Italian / German | 0.9 / 3.6 / 9.5 (×6.9) | +1.149 / +1.252 / +1.127 |
| Voynich A | Latin / Italian | 1.6 / 2.8 | +1.199 / +1.226 |

**Result: no decipherment.**
- **Voynich's rarer words decode like nonsense on both scores.** The test nomenclators double the all-order gain and find 10–20 times more dictionary words.
- **Voynich B's sample under Latin** reads *anteritenanutitstertecertuterusten…*.
- **The German dictionary hits** are again no higher than nonsense's.
- **What is ruled out:** a nomenclator with 300 code words whose other words are spelled out with a simple glyph substitution, in Latin, Italian or German.

## Round 32: where Voynich's real-word excess comes from (`rust/solver` `syllabic ... breakdown`, `analysis/results/syllabic_breakdown.txt`)

This round splits the real-word share of Rounds 27 and 30 into its parts. No new solving was needed: each job's saved key was reloaded, and the decoded test words reproduce the published shares exactly.
- **Two things limit the share:**
  - **Unmapped words.** A word containing a unit outside the key's 299 commonest unit types decodes to '*' and can never be a real word.
  - **The real share of the remaining words,** split by units per word.

**Share of test words with an unmapped unit:**

| text | share |
|---|---|
| Voynich B | **13%** |
| Voynich A | **16%** |
| self-citation nonsense | 21% |
| the three fitted generators | 22–23% |
| grille nonsense | 1% (few, long units) |

**Real share among the remaining words** (Voynich B five seeds / self-citation nonsense five seeds / three generators):

| job | Voynich B | nonsense | generators |
|---|---|---|---|
| zones, Latin | 16–25% | 20–32% | 18–23% |
| zones, Italian | 35–43% | 34–38% | 33–35% |
| zones, German | 26–32% | 26–33% | 18–25% |
| start+ending, Latin | 27–35% | 20–25% | 21–26% |
| start+ending, Italian | 48–54% | 48–59% | 40–44% |

**Result: most of the excess is a smaller stock of word parts, not word choice.**
- **Voynich's words are built from fewer, more frequent parts.** The 299 commonest unit types cover 87% of Voynich B's words, against 77–79% for the nonsense and the generators. Those keep inventing new parts through their copy-and-change step. That alone lifts Voynich's real-word share by about a tenth of its value.
- **The generators also make fewer one-unit words:** 9–11% of words under the zone cut, against 15–16% for Voynich B and the nonsense. One-unit words decode to a real word 64–100% of the time.
- **Once unmapped words are set aside,** Voynich B equals the nonsense in three jobs. It stays a few points above it only in start+ending Latin (27–35% against 20–25%), and partly in zones Italian, among two-unit words (48–62% against 34–41%).
- **What this says about Voynich:** its word parts come from a tighter stock than my generators' parts. That is a target for a better generator, not a sign of meaning.

## Round 33: a syllabary in Greek (`rust/solver` `syllabic <data dir> k/3 greek`, `analysis/results/syllabic_greek_runs.txt`)

In Round 23 the syllabary test ran only for the Latin-script languages, because syllables are cut at the vowel letters. Greek is transliterated one letter to one (Round 23 prep), so its vowels α ε η ι ο υ ω are the letters *a e h i o u w*, and *y* stands for ψ. With that vowel set, the Round 23 syllabary jobs were rerun for Greek. Greek averages 1.83 syllables per word, with 1,933 syllable types.

| text | word-order gain | decoded test words that are real words |
|---|---|---|
| known Greek syllabary (54% of syllables right) | **+0.285** | 62% |
| nonsense, zones / start+ending | +0.001 / +0.006 | 32% / 36% |
| Voynich B, zones / start+ending | −0.019 / −0.025 | 29% / 43% |

**Result: no decipherment.**
- **The known syllabary is broken.** Its test pages decode into Modern Greek, for example *kai to matia*.
- **Voynich's word order is flat,** at nonsense level.
- **Hebrew and Arabic stay untested for syllabaries,** and this design cannot test them. Their texts are written without vowels, so they cannot be cut into syllables.

## Round 34: nulls anywhere in the line (`rust/solver` `nullsolve ... anywhere`, `analysis/results/nulls_anywhere_runs.txt`)

Round 10 let the key make edge unit types null. Here any glyph type, anywhere in a word or line, may be a null.
- **Settings:** the same null rule as Round 10, untagged glyph units, pass 1 solved afresh, and word order scored with a plain within-page shuffle. A type becomes null only if deleting all its tokens raises the training fit by more than the average cost per character of what is deleted.
- **Known-answer tests:** Latin and Italian glyph ciphers with null glyphs *b, j, z* inserted between units anywhere in a word, one time in ten (11% of tokens).

| text | nulls chosen (share of tokens) | word-order gain, no nulls → with nulls |
|---|---|---|
| known Latin cipher with nulls anywhere | *b j z*, exactly the true ones (11%) | **+0.795 → +1.235**, readable Caesar |
| known Italian cipher with nulls anywhere | *b j z* and one false (*q*) (11%) | **+0.688 → +1.020**, readable Dante |
| nonsense, self-citation (Latin / Italian) | 16% / 4% | +0.001 → +0.006 / −0.002 → +0.006 |
| Voynich B (Latin / Italian / German) | 4% / 10% / 11% | +0.132 → −0.041 / +0.134 → +0.126 / +0.023 → +0.054 |
| Voynich A (Latin / Italian) | 12% / 16% | +0.052 → +0.065 / +0.044 → +0.047 |

**Result: no decipherment.**
- **The rule finds the planted nulls,** and both known ciphers then read cleanly.
- **The penalty is strong enough,** as the TODO asked: nonsense gains nothing from its nulls (+0.006 at most).
- **Voynich's chosen nulls do nothing for it.** It picks as many as nonsense does (4–16% of tokens), mostly *c, h, i, cth, ckh, cfh, g, x, j*, and its word-order gain stays inside its usual spread: −0.041 to +0.126 with nulls. The decodes are syllable soup, for example *ranterumrateriterintenterant…*.
- **What is ruled out:** a glyph substitution in Latin, Italian or German padded with null glyph types anywhere in the line.

## Round 35: more search does not finish the Naibbe-style test cipher (`rust/solver` `naibbe`; `analysis/results/naibbe_r32_controls.txt`, `naibbe_staged_controls.txt`, `naibbe_long_controls.txt`, `naibbe_truekey.txt`)

In Round 6 the solver only partly broke my Naibbe-style test ciphers. Round 26 showed that more search cured the same kind of shortfall for the homophonic two-letter cipher, so four kinds of extra search were tried on the two test ciphers, three seeds each. A fifth line scores the test ciphers' true key under the same unit rule, with no solving. Only 2–3 unit types (4% of unit tokens) are units the rule invents and the cipher's tables don't define; those get their best letter given the rest of the true key.

| search | Italian test cipher: train bits/char, word-order gain | Latin test cipher: train bits/char, word-order gain |
|---|---|---|
| Round 6 setting: 8 restarts, 60,000 steps | 3.40, +0.289 | 3.26, +0.267 |
| 32 restarts | 3.37–3.39, +0.163 to +0.180 | 3.29–3.39, +0.252 to +0.413 |
| two stages: start+ending units first, then the one-letter words, then a polish | 3.38–3.44, +0.109 to +0.162 | 3.39–3.40, +0.126 to +0.152 |
| 8 restarts, 300,000 steps (5× longer) | 3.36–3.39, +0.169 to +0.335 | 3.29, +0.245 to +0.256 |
| **the true key** | **3.19, +1.606**, readable Dante | **3.08, +1.812**, readable Caesar |

**Result: the shortfall is in the search, and no extra search I tried closes it.**
- **The scoring would recognise the answer.** The true key scores far better than anything the solver finds and decodes cleanly. So the model and the unit rule are not the problem.
- **No extra search reaches it.** More restarts, a longer anneal and the two-stage search all stop at the same scores, 0.1–0.3 bits/char short of the true key. The decodes stay unreadable, for example *…sabsumtosequioresadecorentaderum…*.
- **A side lesson:** a first two-stage version polished without the letter-frequency penalty. It reached training scores better than the true key (2.95–3.20) by decoding to *ererererer…*. The letter model alone prefers such degenerate keys, so the penalty is essential.
- **So the Naibbe-style mixture stays "disfavoured, not ruled out".** Voynich was not rerun: a design the machine cannot break in a known cipher cannot be ruled out by running it on Voynich. Breaking it needs a different kind of search, not more of the same.

## Round 36: medieval recipe and herbal Latin instead of Caesar (`rust/solver` `prep_langs`, `decipher`, `codebook_run`, `syllabic`, `homophonic`, `residue`; `rust/junction` `junction endings`; `analysis/results/medlat_*`, `medrec_*`, `decipher_hits_breakdown_runs.txt`)

Every Latin test so far used Caesar: classical prose about war. If Voynich hides Latin, it would more likely be the practical Latin of its own time, about plants, remedies and cooking, with medieval spelling (*u* for *v*, *e* for *ae*, *michi*, *nichil*). So the main tests were rerun with a letter model built from such texts.

**The texts** (downloaded with the user's OK; only the Latin is kept: headers, headings, page markers, editors' notes and the English translation are dropped):
- *Liber de coquina* and *Tractatus de modo preparandi et condiendi omnia cibaria*, two 14th-century Latin cookery books. Thomas Gloning's digital text of Marianne Mulon's edition (1971), for scholarly, private and non-profit use. 14,762 words ("medrec").
- The "Alchemical Herbal": 98 herbs with their remedies, Latin mostly from Florence, Biblioteca di Botanica MS 106 (Northern Italy, first half of the 15th century). Marco Ponzi's transcription (2023). 6,555 words.
- All three together ("medlat"): 21,317 words, 4,209 word types. Its commonest words: *et, in, cum, de, ad, uel, accipe, pone, si, per, aqua, bene, postea, super*.

**Results on unseen pages** (medieval Latin; Caesar from Rounds 4, 7 and 22 for comparison):

| test | known cipher | Voynich B | nonsense (self-citation) | Caesar: Voynich B / nonsense |
|---|---|---|---|---|
| glyph substitution: word-order gain | +1.091, reads *…ne interius remaneat crudus et non combustus pulli assati possunt comedi…* | +0.130 | +0.007 | +0.142 / +0.011 |
| glyph substitution: all-order gain | +2.428 | +1.444 | +1.242 | +1.354 / +1.138 |
| two letters per word, plain / homophonic, 32 restarts (lowest-training-score run): word-order gain | +1.665 / +1.711, reads *…accipiunt sopum et petrosillum et saluiam aliquantulum…* | +0.136 | (8 restarts) +0.006 | Round 26: broken / Voynich +0.03–0.11 |
| 300-word codebook: word-order gain | +0.804 (19% of words right) | +0.022 | +0.012 | +0.048 / +0.001 (nonsense under Italian) |
| syllabary, prefix+suffix cut: real-word share | 47% (true text 62%) | 26% | 16% | 29% / 15% |
| syllabary, chunk cut: real-word share | — | 14% | 21% | 21% / 12% |
| word endings as relabeled Latin endings: share of the language's own gain kept | 100% (relabeled control) | 70% | generators 34–103% | 49% / generators 28–71% |

The recipe texts alone (medrec) give the same picture: Voynich B's word-order gains are +0.00–0.16 against nonsense's ≤0.007. The known ciphers break as on medlat, the plain two-letter cipher already at 8 restarts; the homophonic one fails at 8 and was not rerun at 32.

**Result: the medieval Latin changes nothing.**
- **Every known cipher in medieval Latin is broken, the syllabary only partly.** The syllabary test cipher decodes 13–22% of words right and its real-word share rises to 43–47%, against 16–34% for nonsense; with Caesar it got 81% of syllables right. So the syllabary row is the weakest. Two ciphers needed more search, as with Caesar in Round 26. The plain two-letter cipher failed at the usual 8 restarts (+0.213, unreadable) and was broken in all three seeds at 32. The homophonic one failed at 8 (+0.171) and was broken at 32 in two seeds of three; the lowest-training-score rule picks a broken run.
- **Voynich stays where it was with Caesar.** Under the letter ciphers its word-order gain is +0.08–0.16, 8–12% of a real break; with Caesar it was +0.00–0.14 (Round 4). Self-citation nonsense gives +0.007 or less under the same model.
- **Meaningless text with Voynich's word-order habits leaves most of that excess too.** The three generator texts of Rounds 20–21, run under the medieval model with Round 19's seeds, leave +0.09–0.13 with glyph units, where Voynich B leaves +0.08–0.15. With prefix+suffix units they leave +0.03–0.10 and Voynich +0.14, the same unexplained word-level remainder as in Round 18.
- **The codebook, the syllabary and the ending test** put Voynich at or near nonsense, as with Caesar.

**A side finding: Voynich's dictionary hits come from one word.** In the glyph run Voynich B scored 22.5 dictionary hits per 1,000 letters, two thirds of the known cipher's 33.4. But 91% of them are one word, *super*: some frequent Voynich glyph string happens to decode to it. So a hit count was added that names the words making it, and the Round 4 runs (Caesar, Dante, Faust) were redone with it (same seeds, same scores):
- **a real break spreads its hits:** the commonest word carries 2–8% of them (*atque*, *erant*, *quest*, *accipe*);
- **Voynich (A and B) concentrates them:** in every run the commonest word carries 11–100% (*senatu* 80% of Caesar-glyph's 12.5 hits, *super* 91%, *tamen* and *iussit* 100%);
- **so does meaningless text:** 16–82% (self-citation nonsense: *inter* 63% of its 5.6 hits; the generator texts: *tamen* up to 82%).

So dictionary hits only count as evidence when they are spread over many words. In no Voynich run are they.

## Round 37: nomenclators whose spelled-out words use two glyphs per letter, plain or homophonic (`rust/solver` `nomenclator ... pairs|hompairs[N]`; `analysis/results/nomenclator_pairs_runs.txt`, `nomenclator_hompairs_runs.txt`, `nomenclator_hompairs250_runs.txt`)

Round 31 spelled the nomenclator's rarer words with one glyph per letter. A real 15th-century nomenclator could spell them more elaborately. Two such alphabets were tested here:
- **pairs:** each letter is one fixed glyph pair (24–25 forms), as in Round 28;
- **homophonic pairs:** each letter is one of several glyph pairs, more forms for commoner letters, picked at random per occurrence. One test used about 50 forms in all, another 238. Voynich B's rarer words, cut the same way, contain 256 pair types, so the second test is as rich as Voynich would need.

The attack is Round 31's: drop the 300 commonest cipher words, cut the rest into glyph pairs (Round 28), fit one key on train pages against the language's words outside its 300 commonest, and score the test pages. The scores are Round 31's: dictionary hits and the all-order gain (word order carries no information here, as Round 31 found). Every spelled word splits back into its letters' pairs exactly. Round 31's glyph-spelled control was rerun with the same program and gives the same numbers.

| text | model | dictionary hits /1000 (top word's share) | all-order gain |
|---|---|---|---|
| known Latin / Italian, pairs | own | **18.6 (3%)** / **35.0 (1%)** | **+2.749** / **+2.390** |
| known Latin / Italian, ~50 homophonic pairs | own | **24.9 (3%)** / **42.5 (1%)** | **+2.738** / **+2.406** |
| known Latin / Italian, 238 homophonic pairs | own | **25.8 (3%)** / **42.2 (1%)** | **+2.723** / **+2.393** |
| nonsense | Latin / Italian / German | 0.7 / 3.3 / 10.2 (28%) | +1.061 / +1.072 / +1.089 |
| Voynich B | Latin / Italian / German | 0.3 / 3.1 / 11.8 (37%) | +1.021 / +1.127 / +1.173 |
| Voynich A | Latin / Italian | 0.4 / 2.4 | +0.954 / +1.130 |

**Result: no decipherment.**
- **Every test nomenclator is broken at the usual search (8 restarts),** even the 238-form one. Its test pages read *…tanta iniquitate fortunae quoque eventus variis sequebantur legionis viiii sinistra acie constiterant pilis emissis…* and *…grazia grazia vede puote risponda veggio sazia intelletto…*. 32 restarts give the same decode.
- **Voynich's rarer words decode like nonsense,** on both scores and in all three languages.
- **German again shows the one-word effect from Round 36:** Voynich B's 11.8 hits are 37% the word *engen*, and nonsense's 10.2 are 28% *engen*.
- **What is ruled out (Latin, Italian, German):** a 300-word nomenclator whose other words are spelled two glyphs per letter, plain or homophonic with up to about 240 forms. Not covered: spelling alphabets with forms of mixed length (one to three glyphs) that this cut can't split.

## Round 38: nulls inside the two-letter cipher (`rust/solver` `nullps`; `analysis/results/nullps_r32_runs.txt`, `nullps_r8_runs.txt`, `nullps_greedy_failed.txt`)

Round 34 tested meaningless glyphs scattered through a letter-for-letter cipher. Here they are scattered through the two-letters-per-word cipher (word start = one letter, ending = the next). Known-answer tests: Latin and Italian two-letter ciphers with null glyphs *b*, *j*, *z* inserted anywhere in a word, before 1 glyph in 10 and at 1 word end in 10. The attack doesn't know which glyphs are nulls:
- **rank** the glyph types (50+ tokens) by how much their neighbours depend on them: the divergence of the next and previous glyph's distribution, given this glyph, from the overall one. A null dropped in at random has ordinary neighbours, so it should rank first;
- **delete** the first 0–4 types everywhere, cut the words into start+ending units, solve a key (32 restarts) and keep the deletion with the lowest TRAINING score (the Round 26 rule); score its test pages.

| text | first glyph types by neighbour dependence | deleted | word-order gain: nothing deleted → chosen | dict hits /1000 (chosen) |
|---|---|---|---|---|
| Latin test cipher + nulls | *j z b* 0.30 bits; next *o* 2.20 | *j z b* | +1.389 → **+1.942**, reads *acclivitate collis nascebatur adversus…* | **49.1** |
| Italian test cipher + nulls | *z b j* 0.30; next *o* 2.18 | *z b j* | +0.059 → **+1.658**, reads *…colui che piu s'india Moises Samuel…* | **50.0** |
| nonsense, Latin / Italian | *s* 1.73, *l* 2.32 | *s* / none | −0.003 → −0.001 / +0.001 | 2.1 / 0.4 |
| Voynich B, Latin / Italian / German | *s* 1.80, *l* 2.28 | *s* / *s* / *s l f o* | +0.083 → +0.014 / +0.010 → +0.014 / +0.016 → +0.027 | 2.5 / 1.4 / 5.3 |
| Voynich A, Latin / Italian | *s* 1.59, *o* 2.24 | *s o k t* / *s* | +0.027 → +0.001 / +0.017 → −0.007 | 1.2 / 0.7 |

**Result: no nulls of this kind in Voynich.**
- **The attack finds exactly the planted nulls in both test ciphers,** and the texts then read as Caesar and Dante.
- **No Voynich glyph behaves like a randomly inserted null.** The planted nulls' neighbours carry 0.30 bits about them. Every Voynich glyph carries at least 1.59, as every glyph of the nonsense does (1.73 and up). This part needs no key at all.
- **What the selection deletes in Voynich changes nothing:** the gains stay at nonsense level.
- **Two failures on the way, kept on record.** A first version picked nulls one at a time with quick solves. It failed its known-answer test: deleting one of three nulls leaves the text about as garbled, so no single deletion looked worth it (`nullps_greedy_failed.txt`). With 8 restarts, the Latin test cipher with all three nulls deleted was still not broken, so the rule chose wrongly (`nullps_r8_runs.txt`). At 32 restarts both test ciphers break, as in Round 26.
- **What is ruled out (Latin, Italian, German):** a two-letters-per-word cipher with whole glyph types used as nulls anywhere in the word. Not covered: nulls chosen token by token (the same glyph sometimes meaningful, sometimes not).

## Round 39: generators with Voynich's stock of word stems (`rust/junction` `... edgegrammar tight|tight1`; `rust/solver` `syllabic ... gen=`; `analysis/results/tight_fit.txt`, `tight1_fit.txt`, `syllabic_tight_runs.txt`, `syllabic_tight1_runs.txt`, `syllabic_tight_breakdown.txt`, `syllabic_tight1_breakdown.txt`)

Round 32 traced Voynich's small real-word excess over my generators (Round 30) to its tighter stock of word parts: the generators keep inventing new parts in their copy-and-change step. So the Round 21 generator (word classes read from the spelling) got a stock rule. A change of a word is accepted only if the new word's stem (the word minus its ending from the generator's list of 14 endings) is one Voynich B uses: at least twice ("stock 2"), or at all ("stock 1"). Each version was refitted to Voynich B as in Round 21 (400 settings, then the best 12 with 5 runs each), and its best text went through the Round 30 syllable test and the Round 32 breakdown.

| | Voynich B (5 seeds) | Round 30 generators | stock 1 | stock 2 |
|---|---|---|---|---|
| real words, zones Latin | 14–22% | 14–17% | 23% | 29% |
| real words, zones Italian | 31–38% | 25–26% | 39% | 47% |
| real words, zones German | 22–28% | 14–20% | 24% | 35% |
| real words, start+ending Latin | 23–30% | 16–20% | 15% | 17% |
| real words, start+ending Italian | 42–47% | 32–34% | 43% | 51% |
| words with an unmapped unit | 13% | 22–23% | 7–8% | 4–6% |
| word types per word (ttr) | 0.211 | 0.261 (Round 21 fit) | 0.132 | 0.104 |
| fit distance | – | 1.46 | 1.72 | 1.90 |
| held out: word-order gap / word pairs / edge part | 0.246 / 20.1 / 0.171 | 0.307 / 50.6 / 0.088 | 0.144 / 19.7 / 0.119 | 0.159 / 20.9 / 0.157 |

**Result: the real-word share follows the stock, and Voynich sits between the loose and the tight generators.**
- **Loose stock, too few real words; tight stock, too many.** The Round 30 generators fall below Voynich, or at the bottom of its range, in every job. Stock 2 passes it in four of five, and stock 1 lands inside Voynich's range, or within a point of it, in four of five. So most of Voynich's excess needs no meaning. Round 40 refines this: with the stock matched exactly, the zone-cut gap closes and the start+ending gap stays.
- **One job resists:** start+ending Latin. Every generator stays at 15–20% against Voynich's 23–30%, the same remainder Round 32 found.
- **The price:** the stock rule overshoots the other way on vocabulary. The tight generators make too few word types (ttr 0.10–0.13 against 0.21) and lose the page-to-page vocabulary drift (topic 0.02–0.03 against 0.22), so their fit distance is worse. No generator yet matches the stock and the vocabulary size at once.
- **A side effect on word order:** the stock-2 fit, with the held-out numbers untouched by the fit, comes closer to Voynich's edge part than Round 21 did (0.157 against 0.171; Round 21 reached 0.115), with the same word-pair preferences (20.9 against 20.1).

## Round 40: a generator whose stock matches Voynich's exactly (`rust/junction` `... edgegrammar tightq`; `analysis/results/tightq_fit.txt`, `syllabic_tightq_runs.txt`, `syllabic_tightq_breakdown.txt`)

Round 39's stock rule overshot: too few word types. Here the stock-2 rule leaks: a change that makes a stem outside the stock is still accepted with probability *q*, and the fit chooses *q* along with the other settings (0–0.4). The best fit took *q* = 0.4. Its text has exactly Voynich's share of words with an unmapped unit (13%), nearly its vocabulary size (ttr 0.187 against 0.211; topic 0.176 against 0.215) and the same split of words by unit count (zones: 13% one-unit and 34% two-unit words, against 15% and 34%). Fit distance 1.87. The syllable test was run with five seeds, like Voynich's.

| job | Voynich B | stock-matched generator | Round 30 generators |
|---|---|---|---|
| zones, Latin | 14–22% | 15–17% | 14–17% |
| zones, Italian | 31–38% | 25–33% | 25–26% |
| zones, German | 22–28% | 17–26% | 14–20% |
| start+ending, Latin | 23–30% | **13–19%** | 16–20% |
| start+ending, Italian | 42–47% | **35–40%** | 32–34% |

**Result: matching the stock closes the gap under the zone cut, not under the start+ending cut.**
- **Zones:** the stock-matched generator overlaps Voynich's range in all three languages, where the Round 30 generators fell below in two.
- **Start+ending:** Voynich stays 5–10 points above in Latin and Italian, although the generator has the same stock, the same unmapped share and the same word shapes. So Round 39's "stock 1" match there was partly bought with too small a vocabulary.
- **Where the remainder sits:** in two-unit words, that is in which start goes with which ending. Voynich's start+ending pairs decode to real words more often than the generator's, whose pairs come from glyph-level edits. Round 32's self-citation nonsense, which copies Voynich's own words more directly, also comes closer there (Italian 48–59% clean against Voynich's 48–54%).
- **Size:** a real syllabary in Latin scores 47–52% (Rounds 27, 36), Voynich 23–30%, the generator 13–19%. The remainder is a small fraction of what a real text gives. It is word-internal structure, which start goes with which ending, and the generators don't model it: their words change by single-glyph edits. It is a target for a generator that pairs starts and endings by Voynich's own table, not a sign of meaning on its own.

## Round 41: the real-word gap sits in Voynich's start-ending table (`rust/solver` `pairs`, `syllabic ... gen= [vpages]`; `analysis/results/pairs_stats.txt`, `syllabic_pairs_runs.txt`, `syllabic_pairs_breakdown.txt`, `syllabic_vpages_runs.txt`)

Round 40 left Voynich a few points ahead of a generator with exactly its stock of stems, and suspected which start goes with which ending. Two surrogate texts test that directly:
- **Voynich B, endings shuffled:** each word's ending (by the start+ending cut) is swapped with that of a random other word. The sequence of starts and the count of every ending stay exactly as they were; only the pairing is lost. No new word splits differently.
- **The Round 40 generator with Voynich's endings:** each word whose start Voynich B also uses (92% of words) gets the ending of a random Voynich B word with that start.

Two checks came first, and both changed the picture:
- **The page cut was not the same on both sides.** The generators' texts were cut into 278-word pages, Voynich into its own pages. An option now cuts any text into Voynich B's own page lengths, and Voynich's own words also went through the generator path, cut both ways.
- **Five runs were too few.** Voynich B on its own pages, through the generator path, is the same input as the default job, word for word (same unit types), so only the solver's seed differs. Its five runs gave 12–26% real words for start+ending Latin, against 23–30% for the default job's five. One text, ten runs: 12–30%. The default job reproduces its key exactly, so this is run-to-run spread, not a code change.

So every text below has 10 or 15 runs (5 seeds, each page cut), and the table gives means with the range in brackets:

| job | Voynich B (15 runs) | Round 40 generator (10) | the same with Voynich's endings (10) | Voynich B, endings shuffled (5) | self-citation nonsense (5) |
|---|---|---|---|---|---|
| zones, Latin | 20.5 (14–26) | 15.7 (14–18) | **21.7** (19–23) | 11.4 (10–13) | 19.4 (16–25) |
| zones, Italian | 32.9 (30–38) | 27.9 (24–33) | **31.9** (28–39) | 20.4 (18–22) | 27.8 (27–30) |
| zones, German | 25.9 (22–31) | 20.4 (16–26) | **26.5** (23–30) | 14.8 (14–16) | 22.8 (20–26) |
| start+ending, Latin | 20.1 (12–30) | 16.3 (13–19) | **18.6** (11–25) | 8.6 (7–11) | 17.2 (16–19) |
| start+ending, Italian | 43.7 (39–51) | 38.1 (35–44) | **42.2** (37–47) | 27.0 (26–28) | 41.4 (38–47) |

How much a word's start tells about its ending (bits, over the words that split; "excess" is above the same text with its endings shuffled, which is what the estimate gives with no link):

| text | Voynich B | Voynich A | self-citation | grille | Round 21 generator | stock 2 / stock 1 (Round 39) | Round 40 generator | the same with Voynich's endings |
|---|---|---|---|---|---|---|---|---|
| excess I(start; ending) | 1.01 | 0.73 | 1.12 | 0.05 | 0.85 | 1.37 / 1.06 | 0.92 | 1.18 |

**Result: Voynich's excess of real words is carried by its table of which start goes with which ending.**
- **Give the generator Voynich's table and the gap closes in every job**, to within 1.5 points of Voynich's mean.
- **Take Voynich's table away and Voynich falls below the generators and the self-citation nonsense,** by 4–14 points in every job. Only the grille scores lower.
- **It is the pattern of the table, not how tight it is.** The self-citation nonsense ties starts to endings more tightly than Voynich (1.12 bits against 1.01) and scores lower. The grille, with no link at all (0.05), scores lowest (zones: 7% Latin, 16% Italian).
- **The gap is smaller than Round 40 said, and the same in every job.** With 10–15 runs, the Round 40 generator sits 4–6 points below Voynich's mean in all five jobs. Round 40's split between a closed zone-cut gap and a remaining start+ending gap came from five-run ranges. The self-citation nonsense sits 1–5 points below.
- **The page cut does not matter.** Voynich's own pages against 278-word pages moves the means by 3.5 points at most, in no consistent direction, and the same holds for the generator.
- **What it means:** the excess is a property of Voynich's word list, which a meaningless text can carry as easily as a message. The decoded words still come in random order, with word-order gains of −0.02 to +0.02, as in every syllabary run before. A real Latin syllabary gives 47–55% real words. Voynich's table decodes 1–6 points better than the tables my generators and the self-citation nonsense invent, and nowhere near a real syllabary.
- **A correction to Rounds 27, 30, 39 and 40:** their real-word comparisons used five runs or one. Single runs of the same text scatter by about 5 points (one standard deviation; Voynich B start+ending Latin: 12–30% in 15 runs). Round 27's "Latin [pre+suf] 23–30% against 16–19%" becomes 20.1 against 17.2 on means. Round 39's single runs show the direction of the stock effect, not its size.

## Round 42: nulls dropped in token by token cannot bring a language down to Voynich's h2 (`rust/solver` `tokennull`; `analysis/results/tokennull_out.txt`)

Rounds 10, 34 and 38 tested nulls that are whole glyph types, so that the key deletes every token of the type. A scribe could instead drop in a null here and there in an ordinary letter, so that the same glyph is sometimes a letter and sometimes a null. Before building a solver for that, a cheaper check uses the first number in this write-up, h2: how predictable the next character is from the current one. A letter substitution leaves h2 unchanged. Every language tested sits at 3.06–3.49 bits, and Voynich B at 2.00, or 2.23 with its multi-stroke glyphs merged. Token nulls would have to close a gap of about a bit.

So nulls were inserted before each letter with probability *p*, in three kinds:
- **random:** a letter drawn from the text's own letter counts;
- **doubled:** a copy of the letter itself, as in Voynich's *ee* and *ii*;
- **own symbol:** for comparison, one symbol used only as a null, the type-null case.

| text | plain | random 10% / 50% | doubled 10% / 50% | own symbol 10% / 50% |
|---|---|---|---|---|
| Latin (Caesar) | 3.30 | 3.55 / 3.92 | 3.37 / 3.07 | 3.46 / 3.12 |
| Italian | 3.15 | 3.44 / 3.91 | 3.22 / 2.96 | 3.33 / 3.05 |
| German | 3.19 | 3.51 / 4.02 | 3.28 / 3.01 | 3.38 / 3.12 |
| medieval Latin (Round 36) | 3.24 | 3.50 / 3.90 | 3.32 / 3.04 | 3.41 / 3.09 |
| Czech | 3.31 | 3.62 / 4.09 | 3.42 / 3.14 | 3.48 / 3.18 |
| Catalan | 3.09 | 3.40 / 3.89 | 3.19 / 2.95 | 3.27 / 3.03 |
| Occitan | 3.06 | 3.37 / 3.84 | 3.17 / 2.94 | 3.24 / 3.00 |
| Greek | 3.16 | 3.46 / 3.92 | 3.27 / 3.02 | 3.33 / 3.06 |
| Hebrew | 3.49 | 3.65 / 3.94 | 3.56 / 3.25 | 3.61 / 3.18 |
| Arabic | 3.43 | 3.59 / 3.90 | 3.49 / 3.17 | 3.55 / 3.14 |
| **Voynich B** | **2.00** (EVA), **2.23** (glyphs merged) | | | |

Rates of 5%, 20% and 30% lie between these (`tokennull_out.txt`).

**Result: ruled out for letter substitutions.**
- **Random nulls only raise h2,** at every rate in every language.
- **Doubled letters lower it only at rates of 30% and more,** and not far. With half the letters doubled (*p* = 50%, so one symbol in three is a null), the lowest of the ten languages is 2.94 (Occitan), still 0.7 bits above Voynich even with its doubled glyphs merged.
- **Even a null symbol of its own, dropped in at random,** gets no lower than 3.00.
- **Only nulls placed by a fixed rule can go further.** At the limit, a null after every letter is certain and costs nothing. But a null placed by rule is a fixed two-glyph spelling or a null type the key can delete, both tested already (Rounds 7, 10, 28, 34, 38).
- **Still open:** token nulls inside a cipher whose own h2 is already low, such as the two-letters-per-word cipher (Round 38 tested whole null types there).

## Round 43: a cooler anneal breaks the Naibbe-style test cipher, and Voynich still decodes as nonsense (`rust/solver` `naibbe ... basin`, `naibbe ... tstart=1000`; `analysis/results/naibbe_basin.txt`, `naibbe_cool_runs.txt`, `naibbe_cool_controls.txt`, `naibbe_cool_r32_runs.txt`)

Round 35 left the Naibbe-style mixture "disfavoured, not ruled out": no amount of the usual search broke my own test cipher of that design, although its true key scored far better than anything found.

**Where the search fails: a basin test.** Each test cipher's true key had a share *f* of its unit types set to random letters. Then the solver ran from that key, three times per *f*, in two ways:
- its local search alone: the best letter for each unit in turn, letter swaps, and 30 random kicks;
- the anneal, started 20 times cooler than usual. Its start temperature is the training text's length in units divided by 1,000 instead of by 50.

| unit types scrambled | Italian test cipher: local search / cool anneal | Latin test cipher: local search / cool anneal |
|---|---|---|
| 10%, 25%, 50% | back at the answer 9 of 9 / 8 of 9 | 9 of 9 / 9 of 9 |
| 75% | 1 of 3 / 0 of 3 | 2 of 3 / 0 of 3 |
| 100% (a random key) | 0 of 3 / **1 of 3** | 0 of 3 / **1 of 3** |

"Back at the answer" means 94–100% of letter tokens right, with a training fit at or just below the true key's: 3.17 against 3.19 bits/char for Italian, 3.05–3.08 against 3.08 for Latin. The search optimum gives a few rare units another letter. The answer sits in a wide basin: the local search finds its way back from half the units scrambled. The usual hot anneal never reached that basin in Rounds 6 and 35, but a cooler one does from a random key about one time in three.

**The full test with the cooler anneal.** Everything else is as in Round 35: 8 restarts, and the run with the best training fit is kept.

| text | letter model | train bits/char | word-order gain | dict hits/1000 ch |
|---|---|---|---|---|
| known Italian Naibbe-style cipher, 3 seeds | Ita-70% | 3.17 / 3.17 / 3.37 | **+1.586 / +1.596** / +0.180 | 35.4 / 35.4 / 3.1 |
| known Latin Naibbe-style cipher, 3 seeds | Lat-1st | 3.05 / 3.05 / 3.05 | **+1.755 / +1.737 / +1.739** | 33.6 / 33.6 / 33.6 |
| nonsense, self-citation (Latin / Italian) | | 3.18 / 3.30 | +0.010 / −0.001 | 2.5 / 0.7 |
| nonsense, grille (Latin / Italian) | | 3.23 / 3.30 | +0.003 / −0.019 | 0.9 / 1.2 |
| Voynich B (Latin / Italian / German) | | 3.21 / 3.33 / 3.23 | +0.011 / +0.011 / −0.004 | 3.3 / 1.2 / 6.5 |
| Voynich A (Latin / Italian) | | 3.25 / 3.36 | +0.022 / −0.007 | 1.1 / 1.1 |

**With 32 restarts** (`naibbe_cool_r32_runs.txt`, one seed per job), nothing changes:

| text | train bits/char | word-order gain |
|---|---|---|
| known Italian / Latin Naibbe-style cipher | 3.17 / 3.05 | **+1.577 / +1.726** |
| nonsense, self-citation (Latin / Italian) | 3.18 / 3.30 | +0.005 / +0.005 |
| nonsense, grille (Latin / Italian) | 3.23 / 3.29 | −0.008 / +0.031 |
| Voynich B (Latin / Italian / German) | 3.14 / 3.31 / 3.23 | +0.007 / +0.030 / −0.005 |
| Voynich A (Latin / Italian) | 3.23 / 3.34 | +0.027 / −0.001 |

Voynich B's Latin key fits better with more search (3.14 against 3.21 bits/char), but it leaves no more word-order signal. The Italian seed here is one that also broke at 8 restarts, so this is not new evidence that the search is reliable; it only shows that 4 times the search does not lift Voynich.

**Result: the design is breakable, and Voynich is not it.**
- **Round 35's search problem was the start temperature.** The usual anneal starts so hot that most of its steps only scramble the key. Started cooler, 8 restarts break the known ciphers in 5 of 6 runs (all three Latin, two of three Italian). The decodes read: *…secondolasentenzadiaplatone…*, *…collisabsummoaequaliterdeclivisadfeumen…* (Caesar's *collis ab summo aequaliter declivis ad flumen*).
- **Voynich stays at nonsense level under the same search.** Its word-order gains are −0.007 to +0.022, against −0.019 to +0.010 for nonsense and +1.59 to +1.76 for the broken test ciphers. Its training fit is like nonsense too, 3.21–3.36 bits/char. The decodes are syllable soup, for example *taxercumesuetasisesariisumismererindesar…*.
- **So the Naibbe-style mixture moves from "disfavoured" to "ruled out"** for Latin, Italian and German, in the form tested: one homophonic table set for the whole text, whole-word letters drawn from Voynich's commonest words, and 40% one-letter pieces. Still untested here: tables that change from page to page or section to section (sections and scribes: Round 45), and one-letter words that cannot be told apart from two-letter ones by their form. (Round 58 rules out both, except tables that change by page.)
- **The start temperature reaches back.** Every earlier design was solved with the hot start. Its test ciphers broke anyway, so those tests stand. Whether a cooler start finds better keys for Voynich is a fair question; Round 44 checks it, and it does not change any result.

## Round 44: the cooler anneal on the earlier designs (`decipher ... tstart=1000`, `homophonic ... tstart=1000`; `analysis/results/decipher_cool_runs.txt`, `homophonic_cool_runs.txt`, `homophonic_cool_voynich_runs.txt`)

Round 43 found that a 20 times cooler start breaks the Naibbe-style cipher, which the usual hot start never did. So every earlier letter-level test was rerun with the cooler start and otherwise the same settings and seeds: the 26 jobs of `decipher` (Rounds 4–4c) and the Round 26 homophonic test at 8 restarts.

**Test ciphers.** The cooler start is a different search, not a better one:

| test | broken, hot start | broken, cool start |
|---|---|---|
| `decipher` controls (7 test ciphers) | 6 of 7 (Latin homophonic failed, +0.266) | 6 of 7 (Latin two-letter failed, +0.189) |
| Round 26 homophonic, 8 restarts (Latin, Occitan, Greek, Hebrew × 3 seeds) | 4 of 12 | 6 of 12 |
| Arabic, 3 seeds | 0 of 3 | 0 of 3 (the model prefers a wrong key, as before) |

**Voynich.** For each job, the key with the better training fit of the two runs was kept, the same rule as for the test ciphers:

| Voynich B unit rule | Latin | Italian | German |
|---|---|---|---|
| glyph | +0.142 (hot) | +0.136 (hot) | +0.016 (cool) |
| start + ending | +0.018 (cool) | +0.006 (cool) | +0.015 (cool) |
| whole word | +0.081 (hot) | +0.141 (hot) | +0.019 (tie) |

In the homophonic test, Voynich B's cool-start keys with the lowest training score give +0.007 (Latin), +0.099 (Occitan), +0.014 (Greek) and +0.102 (Hebrew), against +0.037, +0.111, +0.028 and +0.062–0.077 in Round 26. Voynich A is the same: −0.027 to +0.083 for the better-fitting keys.

**Result: nothing earlier changes.** The cooler start finds better keys for Voynich in some jobs and worse in others. Every Voynich score stays in the old range of −0.03 to +0.14, the small residue every letter-level round has found, against +1.1 to +2.6 for broken test ciphers. Using both starts and keeping the better fit is the safer search from here on; for the earlier verdicts it makes no difference.

## Round 45: Naibbe-style tables that change by section or by scribe (`naibbe ... groups=I`, `groups=H`; `analysis/results/naibbe_groups_runs.txt`, `naibbe_groups_r32_runs.txt`)

Round 43 ruled out the Naibbe-style mixture with one table set for the whole text. A cipher clerk could instead have used a new table set for each section, or each scribe his own. Voynich B's pages were grouped by the transcription's section tag ($I) and by Lisa Fagin Davis's scribe tag ($H). Groups under 3,000 words were left out:
- by section: herbal (H, 32 pages, 3,456 words), biological (B, 19 pages, 6,240 words), stars (S, 23 pages, 10,836 words);
- by scribe: hand 2 (46 pages, 10,800 words), hand 3 (28 pages, 10,908 words).

**The test ciphers** were built the same way: a fresh, shuffled table set for each group, the plaintext running on from group to group, each group cut into its own pages. Self-citation nonsense was cut into the same groups. Each group was solved on its own (train = its even pages, test = its odd pages), with the cooler anneal and 8 restarts, at two seeds.

| group | words | known Italian | known Latin | nonsense | Voynich B Latin / Italian / German |
|---|---|---|---|---|---|
| herbal | 3,456 | +0.108, +0.164 | +0.133, +0.191 | +0.041, −0.024 | +0.023, +0.027 / −0.012, −0.024 / +0.048, +0.005 |
| biological | 6,240 | +0.071, +0.095 | +0.083, +0.060 | −0.003, −0.020 | +0.113, −0.019 / +0.006, +0.074 / +0.020, +0.047 |
| stars | 10,836 | **+1.570, +1.539** | +0.264, **+1.833** | −0.002, +0.003 | +0.013, +0.026 / +0.003, +0.015 / +0.036, +0.018 |
| hand 2 | 10,800 | +0.301, +0.348 | **+1.781**, +0.248 | +0.010, −0.001 | +0.054, +0.112 / +0.024, +0.054 / +0.028, +0.014 |
| hand 3 | 10,908 | +0.115, +0.118 | **+2.035**, +0.250 | +0.026, +0.009 | +0.016, −0.003 / +0.046, +0.006 / −0.006, +0.038 |

**What the test can see.**
- **About 11,000 words per table is enough, about half the time.** In the three large groups, 5 of 12 test-cipher runs were broken. With the lowest-training-score rule over the two seeds, 4 of the 6 were: the Italian ciphers of hand 2 and hand 3 were only partly broken (+0.30 to +0.35 and +0.12).
- **Below about 6,000 words per table, the test is blind.** No test cipher in the herbal or biological group was broken (+0.06 to +0.19). A table per page, with 200–300 words each, is far out of reach of this method.

**Voynich.** In the large groups Voynich B scores −0.006 to +0.112 in single runs, and +0.015 to +0.054 for the run with the lower training score. Nonsense scores −0.002 to +0.026. The test ciphers score +1.5 to +2.0 when broken and +0.12 to +0.35 when partly broken. Voynich's chosen runs stay below even the weakest partial break.

**With 32 restarts** (seed 1000, `naibbe_groups_r32_runs.txt`):

| group | known Italian | known Latin | nonsense | Voynich B Latin / Italian / German |
|---|---|---|---|---|
| herbal | **+1.359** | +0.201 | +0.023 | +0.002 / +0.041 / +0.045 |
| biological | +0.104 | +0.054 | +0.042 | +0.030 / +0.066 / +0.037 |
| stars | **+1.555** | **+1.847** | +0.013 | +0.028 / −0.003 / −0.000 |
| hand 2 | **+1.605** | **+1.811** | +0.035 | +0.032 / +0.036 / +0.036 |
| hand 3 | +0.084 | **+2.078** | −0.021 | +0.015 / −0.005 / +0.014 |

More search helps: 6 of 10 test ciphers are broken, among them the herbal Italian one with only 3,456 words. Voynich B scores −0.005 to +0.066 and nonsense −0.021 to +0.042.

**Result.**
- **Ruled out for Latin:** one table set per scribe (both hands' test ciphers broken, Voynich at nonsense level in both), and a separate table for the stars section.
- **Ruled out for Italian:** a separate table for the stars section, the herbal section, or hand 2.
- **Not tested reliably:** the biological section in either language, hand 3 in Italian, and the herbal section in Latin, where no test cipher broke. German has no test cipher here; Voynich's German scores are at nonsense level like the rest.
- **Out of reach:** a new table for every page. With 200–300 words per page this method cannot break even a known cipher.
- **Update (Round 58):** a model that adds up both readings of every word broke the test ciphers of every section and scribe in all three languages, and Voynich stayed at nonsense level in each. A table per page is still out of reach.

## Round 46: Voynich's start-ending table comes down to a one-glyph spelling rule (`pairs`, `syllabic ... gen=B_lastglyph.txt`; `analysis/results/pairs_stats_r46.txt`, `syllabic_lastglyph_runs.txt`, `syllabic_lastglyph_breakdown.txt`)

Round 41 found that Voynich B's real-word share under a syllabary lives in which word start goes with which ending: shuffling the endings among words removed it. The question left open: how much of that table is needed?

**The surrogate.** Voynich B with every ending redrawn at random from Voynich B's endings that follow a start with **the same last glyph**. For example, a start ending in *d* only gets an ending seen after a *d*-final start somewhere in Voynich B. Every word re-splits as built (no word had to be left as it was). The full table, with about 4,600 start-ending pairs, is replaced by a rule that looks one glyph back.

| text | start-ending dependence, bits (share of H(end)) | real words, zones Lat / Ita / Ger | start+ending Lat / Ita |
|---|---|---|---|
| Voynich B (15 runs, Round 41) | 1.008 (22.4%) | 20.5 / 32.9 / 25.9 | 20.1 / 43.7 |
| **same-last-glyph surrogate (10 runs)** | **0.836 (18.5%)** | **18.9 / 33.1 / 26.3** | **17.1 / 42.3** |
| endings shuffled (5 runs, Round 41) | 0.047 (1.0%) | 11.4 / 20.4 / 14.8 | 8.6 / 27.0 |

Both texts leave 14% of test words with a unit the key has not seen, so the shares compare fairly. Word-order gains are −0.02 to +0.01, as for every text in this test.

**Result.** A one-glyph rule keeps 83% of Voynich B's start-ending dependence, and the real-word share falls by at most 3 points, within the scatter of single runs (about 5 points). So the part of Voynich's word structure that a syllabary can turn into "real words" is a local spelling rule: which endings may follow which glyph. Such a rule fits a real language written with spelling habits. It fits equally well a scribe who builds words by a rule of thumb. It does not need a full table of which start goes with which ending, and it carries no evidence of meaning by itself.

## Round 47: how real medieval scribes end a line, against Voynich (`rust/solver` `scribelines`; `analysis/results/scribelines_out.txt`)

Rounds 11 and 24 found that Voynich's line ends follow their own rules. Line-final words take *-am* and *-y* far more often, and only the last word adapts to the room left. Round 24 said Latin scribes also abbreviated at line ends, but that had never been measured. Every Latin text used so far was a modern edition, with lines reflowed and abbreviations written out.

**The comparison text** is CREMMA Medii Aevi (HTR-United, CC BY 4.0, `github.com/HTR-United/CREMMA-Medieval-LAT`). It holds 21 Latin manuscripts of the 12th–16th century, about 120 pages transcribed line by line, with abbreviation signs kept. Seven manuscripts are 15th-century and five medical (12th–14th century); none is a herbal. Only the per-page `.txt` files were downloaded (121 files, 0.6 MB).
- **The same filter for every text:** lines of 4 or more words, at least 0.6 of the page's median width. This drops headings, glosses and paragraph ends; for Voynich, paragraph-last lines go too.
- **Word length** counts letters as written, abbreviation marks not counted.
- **A word counts as abbreviated** if it has a combining mark or a sign that is not a plain letter: *ẽ*, *ꝑ*, *⁊*, *ꝰ*, and so on.

| text | line-width variance, real / null | first word, narrowest → widest third | last word, narrowest → widest third | commonest line-end ending, share of last words vs mid-line | last word + next first word = a word of the text, real vs null |
|---|---|---|---|---|---|
| Voynich B (corrected, Round 53) | 0.37 | 6.03 → 5.13 | **5.20 → 3.82** | ***-am* 17.3% vs 0.5%** | 2.0% vs 1.4% |
| Voynich A (corrected) | 0.50 | 5.71 → 4.97 | 5.20 → 4.11 | *-am* 7.5% vs 1.0% | 1.4% vs 1.4% |
| CREMMA, all 21 manuscripts | 0.16 | 5.00 → 2.88 | 5.27 → 3.25 | *-es* 2.3% vs 1.3% | **8.2% vs 1.4%** |
| CREMMA, 15th century (7) | 0.16 | 5.50 → 2.88 | 5.71 → 3.86 | *-̃s* 1.2% vs 0.5% | **5.4% vs 0.7%** |
| CREMMA, medical (5) | 0.19 | 5.03 → 2.99 | 5.39 → 3.14 | about 1% vs 0.4% for any ending | **8.9% vs 0.4%** |

The thirds sort lines by how wide the words between the first and last word are, relative to the page, as in Round 24. The last column joins each line's last word to the next line's first word and asks whether the result is a word used elsewhere in the same text. The null joins it to the first word of a random line on the same page. This misses most split words, since a split word must also occur whole in the same short text, so the CREMMA rate is a lower bound.

**What the scribes do:**
- **They fill the width much more tightly** (0.11–0.19 of the null, against 0.37–0.50 for Voynich).
- **They fit the whole line, not its end.** The first word shrinks with a full line as much as the last word does, by about 2 letters each, as in wrapped modern prose (Round 24). In Voynich the adjustment is smaller and leans to the end: the first word shrinks by 0.9 glyphs in B and 0.7 in A, the last by 1.4 and 1.1.
- **Their main tool is breaking words over the line.** In 12 of 21 manuscripts a line's last word plus the next line's first word forms a known word far more often than chance: 4–13% of line pairs against 0–1%. Most of the others, among them the verse texts (Priapea, Prudentius and Tibullus), show none. In Voynich it is at chance (+0.7 and +0.1 points). Voynich words are never broken at the line end, to the precision of this test.
- **Abbreviating at the line end is not the general habit** (of these Latin scribes; vernacular scribes do it twice as often, Round 49). Pooled, last words are abbreviated less often than mid-line words: 52% against 61%, and in the medical manuscripts 59% against 70%. In the 15th-century group they are abbreviated about as often (32.5% against 32.8%), a little more when the line is full (30% → 37%).
- **But one scribe does it.** In a 15th-century Donatus commentary (Laur. Plut. 53.09), 23% of last words are abbreviated against 2% elsewhere, rising from 20% to 29% as the line fills. Examples are *dic̃*, *obloquẽ*, *insciẽs*. That is a real line-end abbreviation habit, the same kind of thing as Voynich's *-am*. It is weaker, though: its commonest line-end form, *-ẽ*, is 4.9% of last words, against 17.3% for Voynich B's *-am*. No ending in any of the 21 manuscripts is anywhere near as dominant at the line end as *-am*.

**Result.**
- **Voynich's line ends are not like these scribes' line ends.** Voynich's lines are looser. Its adjustment is smaller and leans to the last word, and its words are never broken over a line. Medieval Latin scribes break words all the time, adjust the whole line, and mostly do not abbreviate more at the line end.
- **The "scribe abbreviating at the line end" explanation of *-am* is weaker than Round 24 assumed.** The habit exists (one manuscript in 21), but at a quarter of Voynich's strength at most, and alongside word-breaking, which Voynich lacks.
- **What fits Voynich better** is a writer who treats each word as an unbreakable unit and fits the line by choosing shorter words, most of all at its end. That suits whole-word code groups, generated words, or a script whose words are not split. It does not decide meaning.
- **Limits:** Latin only, 21 manuscripts with about 5 pages each, no herbal, and no vernacular texts.

## Round 48: null words dropped in token by token, inside the two-letters-per-word cipher (`rust/solver` `wordnulls`; `analysis/results/wordnulls_runs.txt`, `wordnulls_r32_runs.txt`)

> **Corrected in Round 57 (2026-12-29).** The null rates in this round were too low: what the first version called 10, 20, 30 and 40% was 11, 25, 43 and 67%. The numbers below are the real rates; the output files still show the old labels. The blind spot itself is closed: Round 57 breaks these ciphers.

Round 38 tested nulls the key can mark: glyphs or word types that never mean anything. A cipher clerk could instead insert **null words drawn from the cipher's own words**: the same word is sometimes a letter pair and sometimes a null. No key can mark those. Round 42 ruled them out inside a glyph substitution, using h2. Inside the two-letter cipher, h2 cannot see them, since the nulls are copies of real cipher words.

**The test ciphers.** Two-letter ciphers (plain and homophonic, Latin and Italian), with 11%, 25%, 43% or 67% of all words being nulls, each a copy of a random cipher word from elsewhere in the text. The attack is the usual start-plus-ending solve, which does not know about the nulls. It ran with 8 restarts at both start temperatures (Round 44), then with 32 restarts at the cool one.

| null words | runs broken, 8 restarts (2 temperatures × 4 ciphers) | runs broken, 32 restarts (4 ciphers) | best unbroken word-order gain |
|---|---|---|---|
| 11% | 4 of 8 (+1.24 to +1.51) | **4 of 4** (+1.25 to +1.52) | +0.17 |
| 25% | 0 of 8 | 0 of 4 | +0.09 |
| 43% | 0 of 8 | 0 of 4 | +0.04 |
| 67% | 0 of 8 | 0 of 4 | +0.01 |

Unbroken runs also show no dictionary signal: 0.3–2.9 hits per 1,000 characters, against 29–36 for broken ones.

**A second problem shows up at 11%.** In Latin, the broken keys fit the training pages worse than some wrong keys: 3.24–3.26 against 3.09–3.15 bits/letter. The nulls break up the letter sequence at random, and a wrong key that smooths over them scores better than the true one. So the lowest-training-score rule would pick a wrong key there. In Italian the broken keys still score best (3.32–3.35 against 3.36).

**Result: this is a blind spot of the method, not a verdict.**
- **With one word in four or more a null, this solver can no longer break the known two-letter ciphers**, in either language, with or without homophones and with 4 times the search. With one in nine, they break given enough search, but in Latin the scoring cannot tell the right key from wrong ones.
- **So a two-letter cipher with 25% or more null words, drawn from its own vocabulary, is not ruled out** by anything in Rounds 4–47. Voynich's scores under this cut (+0.01 to +0.14) say nothing about it.
- **What could test it:** a score that does not depend on word order across the nulls. One example is the share of decoded words that are real words, which nulls copied from real words do not spoil. That is a different solver, added to TODO.

## Round 49: line ends in 306 medieval manuscripts and 11 languages (`rust/solver` `catmus_tsv`, `scribelines ... <catmus table>`; `analysis/results/scribelines_catmus_out.txt`)

Round 47 used 21 Latin manuscripts. This round adds CATMuS Medieval (CC BY 4.0, `huggingface.co/datasets/CATMuS/medieval`). It has 194,808 lines from 306 manuscripts of the 9th–16th century, transcribed with abbreviations kept: French 56,048 lines, Middle Dutch 47,046, Latin 45,749, Castilian 33,745, Italian 8,005, and smaller amounts of Catalan, Navarrese, Occitan, Galician, English and Venetian. Each line carries tags for language, century, genre, verse or prose, and page zone.
- **Only the text and tags were fetched,** through the dataset viewer API: 1,950 requests of 100 rows, without the line images.
- **Main-text lines only:** lines from the main writing zone; margins and headings were left out.
- **The rows are not in reading order** within a manuscript: consecutive rows do not continue each other. So the word-break test of Round 47 cannot be run. Widths are compared within each manuscript, using random samples of 25 of its lines in place of pages.

| text (prose unless said) | lines | width variance real / null | first word, narrow → wide | last word, narrow → wide | abbreviated, mid-line / last word | strongest line-end ending: last words vs mid-line |
|---|---|---|---|---|---|---|
| **Voynich B** (corrected, Round 53) | 1,935 | 0.37 | 6.03 → 5.13 | 5.20 → 3.82 | — | ***-am* 17.3% vs 0.5% (+16.9 points)** |
| Voynich A (corrected) | 1,246 | 0.50 | 5.71 → 4.97 | 5.20 → 4.11 | — | *-am* 7.5% vs 1.0% (+6.5) |
| Latin | 26,297 | 0.20 | 5.76 → 3.45 | 6.03 → 3.65 | 43.5% / 41.7% | +0.6 |
| Castilian | 30,825 | 0.12 | 5.61 → 2.82 | 5.41 → 2.78 | 27.4% / 26.5% | +1.6 |
| French | 24,005 | 0.13 | 5.22 → 2.83 | 5.81 → 3.39 | **9.8% / 19.2%** | +1.8 |
| Italian | 2,310 | 0.13 | 5.64 → 3.26 | 6.04 → 3.32 | **9.4% / 21.3%** | +1.1 |
| Catalan | 927 | 0.11 | 5.73 → 3.19 | 5.91 → 3.31 | **9.1% / 18.9%** | +2.6 |
| Middle Dutch | 21,439 | 0.21 | 4.87 → 2.82 | 5.58 → 3.52 | 43.5% / 45.9% | +4.3 (a word broken with a hyphen) |
| Navarrese | 698 | 0.08 | 5.33 → 2.79 | 5.31 → 2.70 | **14.2% / 30.1%** | +2.7 |
| 15th century, Latin / French / Italian | 5,666 / 9,991 / 712 | 0.24 / 0.13 / 0.14 | | | 33.6 / 38.6%; 6.6 / 19.4%; 7.0 / 19.1% | +2.3 / +1.8 / +1.7 |
| treatises, all languages | 58,043 | 0.14 | 5.48 → 2.95 | 5.65 → 3.17 | 31.4% / 30.4% | +0.8 |
| verse, all languages | 35,154 | 0.17 | 4.43 → 2.64 | 6.53 → 4.54 | 14.3% / 18.1% | +2.7 pooled; up to +32 in one manuscript (rhyme) |

The "strongest line-end ending" is the word ending (last two signs) whose share among line-final words most exceeds its share mid-line, in percentage points.

**What the larger sample adds:**
- **The width findings of Round 47 hold in every language.** Lines are filled tightly (0.08–0.24 of the null, against 0.37–0.50 for Voynich; the loosest single prose manuscripts reach 0.40, so Voynich B is at the loose end of what scribes do, not outside it). The first word shrinks with a full line as much as the last word does, by 2–3 letters each. Voynich's first word shrinks by 0.7–0.9, its last by 1.1–1.4.
- **Vernacular scribes do abbreviate at the line end.** In French, Italian, Catalan and Navarrese, the last word is abbreviated about twice as often as a mid-line word, for example 9.8% against 19.2% in French. Latin and Castilian scribes do not do this (41.7% against 43.5%; 26.5% against 27.4%), which matches Round 47's Latin result. This corrects Round 47's "not their general habit", which holds for Latin only.
- **No prose scribe has a line-end ending as strong as Voynich's *-am*.** Among the 171 manuscripts with 200 or more lines, the strongest prose cases are +10.4 points (a Middle Dutch manuscript breaking words with a hyphen) and +8.7 (a 15th-century Latin incunable, Mazarine Inc. 59, with *-io*). Voynich B's *-am* is +16.9.
- **What does reach Voynich's strength:**
  - rhyme and assonance in verse: −*ee* 32.5% (BnF fr. 12563), −*nt* 32.0% (Vatican Reg. lat. 1616), −*ez* 23.0% (Cologne, Bodmer 168);
  - a line-filler sign. In Oxford, Bodleian, MS Digby 94 (Italian, 15th century), 14.6% of lines end in a separate *x* that never occurs mid-line. Its lines read as prose, although the dataset tags it verse.

**Result.**
- **Voynich's line-end *-am* is not an ordinary scribe's abbreviation habit.** Vernacular scribes abbreviate the last word twice as often, but no prose scribe's line-end ending is as concentrated as *-am*. The scribes also fit the whole line, break words, and fill the width far more tightly, none of which Voynich does.
- **Its strength matches two other things scribes did at the line end:** rhyme, and a line-filler or end mark. Rhyme is unlikely, since Voynich's lines are fitted to the page and its line-final stems vary (Rounds 11 and 24). A line-end marker fits better: *-am* replaces other endings of the same stems (Round 11), as an end form would.
- **This is a lead, not a reading.** It is one more sign that Voynich's line is a unit with its own end form, like a line in a register or a list. It does not show meaning.
- **Limits:** no page order in CATMuS, so no word-break test. Genre tags are coarse ("Treatises" includes medical and herbal texts, which are not separated). One dataset tag (Digby 94) looks wrong.

## Round 50: is line-final *-am* a filler sign? (`rust/solver` `amfill`; `analysis/results/amfill_out.txt`)

Round 49 found only two things at line ends as concentrated as Voynich's *-am*: rhyme, and a filler sign (the *x* ending 14% of the lines of Oxford, Bodleian, MS Digby 94). The two readings make opposite predictions:
- **A filler** goes where the text runs short. The rest of its line should be shorter than usual.
- **A space-saving end form** goes where the line is full. The rest of its line should be longer than usual.

Paragraph-last lines tell a third thing. They end early and need no fitting, so an ending used there is a line-end convention, not a fitting device.

| text | full lines ending in the mark | rest of the line (without the last word), vs page mean | share of full lines / of paragraph-last lines | last word's length, mark / other |
|---|---|---|---|---|
| Voynich B, *-am* | about 339 of 1,969 | **−0.15 ± 0.37 glyphs** (*-y*: +0.03, others: +0.03) | **17.2% / 6.8%** | 4.58 / 4.37 |
| Voynich A, *-am* | about 94 of 1,269 | +0.78 ± 0.69 glyphs (*-y*: −0.32, others: +0.08) | 7.4% / 6.4% | 4.36 / 4.64 |
| Digby 94, lone *x* | 37 of 265 (all lines) | **−1.05 ± 0.43 letters** (line ≈ 50 letters) | 14.0% of lines (no paragraph tags) | — |

Lines of 4 or more words; ± is one standard error. For Voynich, full lines are compared within their page. "Others" in the last column are last words ending in neither *-am* nor *-y*.

**Corrected in Round 53.** The first version of this round said *-am* comes in lines that are already full (+2.58 glyphs in B, +1.36 in A). That was wrong. Most paragraph-last lines, which end early and rarely take *-am*, had been counted as full lines and pulled the page mean down. With the paragraph marks read properly, lines ending in *-am* are as full as any other line.

**Result: *-am* does not react to the space left, in either direction.**
- **It is not a space-saver.** Its lines are no fuller than others, and the *-am* word is no shorter in B.
- **It does not look like a filler either.** A filler goes into short lines, as Digby 94's *x* does. Voynich B's *-am* lines are at the average, about 1.6 standard errors from Digby's −1.05, so this half of the answer is weaker than the first.
- **It is a fixed convention for line ends.** Even paragraph-last lines, which need no fitting, take it in 6–7% of cases, against 0.5% (B) and 1.0% (A) of mid-line words (Round 11).
- **In B it prefers lines whose paragraph goes on:** 17.2% against 6.8% on a paragraph's last line. In A the two rates are the same (7.4% and 6.4%). So in B it acts partly like a sign that the text runs on.
- **So *-am* is a line-end form of the word** (Round 11). No scribe in CREMMA or CATMuS has a prose ending that does this as strongly (Round 49). That makes it one of Voynich's most distinctive habits, and any reading has to explain it.

## Round 51: a solver that tolerates null words (`rust/solver` `nulltol`; `wordnulls ... mix=0.3`; `analysis/results/nulltol_failed_runs.txt`, `wordnulls_mix_runs.txt`, `wordnulls_truth_runs.txt`, `wordnulls_skip_runs.txt`)

> **Corrected in Round 57 (2026-12-29).** As in Round 48, the null rates were mislabelled, and the text below now gives the real ones. The main conclusion was also wrong. It said that at high null rates the true key loses to wrong keys, so no search can help. That holds only for the two scores used here. With a complete model of how such a text is made, the true key wins clearly, and Round 57 finds it.

Round 48 left a blind spot. If 25% or more of the words in a two-letters-per-word cipher are nulls (copies of the cipher's own words, dropped in at random), even the known test ciphers do not break. This round tried to close that gap, using the same Round 48 ciphers (Latin and Italian, plain and homophonic, with 0–67% nulls), the cool start and 8 restarts.

**Attempt 1: find the nulls, then solve without them** (`nulltol`). The tool solves, marks every word the letter model would rather skip, and solves again without the marked words, four times over.
- **Result: it fails.** From a wrong key no word looks like a null, so it marks only 0–3% of the words, and no cipher with 25% or more nulls breaks.
- It was stopped after 15 of its 23 jobs, all of them test ciphers; it never reached nonsense or Voynich.

**Attempt 2: a letter model that forgives stray letters** (`wordnulls ... mix=0.3`). The key is solved under the 4-gram model mixed with plain letter frequencies, 0.7 P4 + 0.3 P1, so the letters a null puts into the stream cost less.
- **At 11% nulls it helps.** All four ciphers break at 8 restarts (+1.25 to +1.49); Round 48 needed 32 restarts for that.
- **At 25–67% it does not help.** Scores stay at −0.006 to +0.09. A heavier mix (0.6) is worse: it breaks none of the 11% ciphers and misses the 0% Latin homophonic one.
- **One known failure repeats:** the 0% Latin plain cipher did not break (+0.165), the same failure the cool start gave in Round 44.

**Diagnosis: score the true key.** Each found key was compared with the true key, rebuilt from the cipher tables. Two scores were used:
- **The plain model:** bits per letter on the training pages.
- **A score that may skip any word as a null:** the best path by dynamic programming, with null prior ε, a null's letters scored by letter frequency, and the context running across the skipped words. The table shows ε = 0.4, the setting kindest to the true key in every case; the files also hold ε = 0.1 and 0.25.

In the table, a positive number means the true key scores worse than the wrong key the solver found.

| cipher | nulls | plain model: true − found | skip-a-word score: true − found |
|---|---|---|---|
| Italian, plain | 25% / 43% / 67% | +0.33 / +0.71 / +1.04 | **−0.095** / +0.073 / +0.264 |
| Italian, homophonic | 25% / 43% / 67% | +0.30 / +0.67 / +1.05 | **−0.096** / +0.064 / +0.283 |
| Latin, plain | 25% / 43% / 67% | +0.52 / +0.85 / +1.34 | +0.040 / +0.209 / +0.512 |
| Latin, homophonic | 25% / 43% / 67% | +0.47 / +0.83 / +1.25 | +0.023 / +0.197 / +0.452 |

At 0% and 11% nulls, found and true agree to within 0.04 wherever the cipher broke.

**What it shows:**
- **At 43% nulls or more, these scores prefer wrong keys.** The true reading scores worse than a wrong key's, even under a score built to skip nulls. Much of it is random insertions, and the true key reads them as random letters. A wrong key can make every word look somewhat like Latin.
  - The found keys were solved under the mixed model, not the skip score, so a search on the skip score could only widen this gap.
  - No search on these two scores fixes that. What was missing is a score that charges a null by how common its cipher word is, not by the letters a key gives it (Round 57).
- **At 25% it is mixed.** Under the skip score the true Italian keys beat the found ones, so a solver built on that score might break Italian at 25%. The true Latin keys still lose.
- **On the Voynich** (mixed model, 8 restarts), the scores are −0.005 to +0.074 for Voynich B in Latin, Italian and German and Voynich A in Latin and Italian. The self-citation nonsense scores −0.004 and −0.001. That covers only what this solver can break: about 11% nulls.

**Verdict:** this changed nothing for Voynich. The open item it left, a two-letters-per-word cipher with 25% or more null words, was tested in Round 57.

## Round 52: the Kober test, does word order reach past the next word? (`rust/solver` `kober`; `analysis/results/kober_k1.txt` to `kober_k3.txt`, `kober_strict_k1.txt` to `kober_strict_k3.txt`, `kober_*calib.txt`, `kober_more.txt`)

Alice Kober's way into Linear B was grammar: she found word families that differ only in their endings. This is the version that needs no guess about the language. In a language, words hang together over more than one step (*bonum* ... *vinum*). Rounds 13–21 only looked at neighbouring words, and a meaningless generator can copy that. So: **are two words with one word between them related, more than their neighbours explain?**

**The test:**
- **Classes:** a word's ending is its last 1, 2 or 3 letters, its start its first 1, 2 or 3 (the 14 commonest, else "other").
- **Pairs:** words of the same line at distance 1 to 4. The line's first and last word are left out, and so are pairs of the same word or one-letter variants.
- **The null ("chain"):** the words of each line are put in a new order, drawn from a fitted model. It keeps what each line contains, and it keeps the text's counts of neighbouring endings and starts, of repeats, and of words next to the line's edges. Whatever is left at distance 2 is not one of those habits leaking through.
- **"Strict" version:** also keeps where in the line each class stands, and leaves out all pairs of words that look alike.
- **The score, "misfit":** how far the table of pairs lies from the null's table, in millibits, minus the same for null texts. The figure below is the mean of six (ending–ending and ending–start, at 1, 2 and 3 letters).

| text (about 23,000 words unless noted) | distance 2 | strict | distance 3 | repeats at distance 2, points above the null |
|---|---|---|---|---|
| Latin (Caesar, 20,000 words) | +3.5 | +3.3 | +2.3 | −0.25 |
| Italian (Dante, three parts) | +4.7, +3.5, +2.6 | +4.6, +3.4, +2.5 | +1.5, +1.7, +0.4 | −0.62, −0.30, −0.57 |
| German (Goethe) | +2.5 | +2.3 | −0.2 | −0.25 |
| medieval manuscripts: French, Castilian, Italian, Dutch | +5.6, +5.5, +4.4, +2.4 | +5.2, +5.1, +4.1, +2.2 | −0.4 to +0.7 | −0.22 to −0.77 |
| medieval manuscripts: Latin | **+0.3** | +0.0 | −0.7 | −0.10 |
| two-letters-per-word cipher of Latin, Italian | +8.4, +4.9 | +8.0, +5.0 | +3.9, +2.1 | −0.64, −0.27 |
| meaningless: self-citation (two), fitted generators of Rounds 18–21 (four) | **−1.0 to +0.4** | −1.7 to +0.1 | −0.8 to +0.4 | −0.28 to +0.17 |
| **Voynich B** | **+1.3** | **+1.1** | +1.3 (strict −0.3) | **+0.24** |
| Voynich A (10,000 words) | −1.5 | −1.8 | +0.3 | +0.43 |

**How sure is the +1.3?** 60 texts were drawn from Voynich B's own null and scored from scratch.

| null texts drawn from | null texts, mean ± sd | as high as Voynich B |
|---|---|---|
| one model for all of B | −0.50 ± 0.48 | 0 of 60 (strict: 1 of 60) |
| a separate model for each section and scribe | −0.42 ± 0.45 | 0 of 60 (strict: 0 of 60) |

**Can meaningless text do it?** The table has one text per generator setting, too few to tell. So five settings of the Rounds 18–21 generators wrote 20 fresh texts each, each with its own random word-class table.

| generator setting | mean ± sd | highest | as high as Voynich B (+1.3) |
|---|---|---|---|
| junction habit only | −0.3 ± 0.5 | +0.7 | 0 of 20 |
| classes unrelated to spelling, K = 16, d = 2 | −0.1 ± 0.4 | +0.8 | 0 of 20 |
| classes from spelling, K = 32, d = 1 (closest to Voynich in Round 21) | −0.2 ± 0.4 | +0.7 | 0 of 20 |
| classes from spelling, K = 16, d = 2 | +0.1 ± 0.7 | +1.4 | 2 of 20 |
| classes from spelling, K = 32, d = 2 | +0.5 ± 0.7 | **+2.3** | 2 of 20 |

**Result: Voynich B has a weak link between words two apart. It is unusual for meaningless text, but not out of its reach.**
- **Meaningless texts get there in 4 of 100 tries,** all with word classes read from the spelling and a strong table of preferred class pairs. Those generators only ever look one word back. Probably their classes are finer than the endings and starts this test sees, so a little leaks through to distance 2.
- **It is not chance.** The neighbour habits the null keeps don't produce it, and neither does a mix of sections and scribes with different habits. Position in the line explains the distance-3 score but not this one.
- **It is weak.** Measured from the null's level, it is about 35–60% of what the printed Latin, Italian and German show, and 30–65% of the manuscripts in living languages. In Voynich terms: a planted ending agreement in 5% of the pairs scores +0.4, in 10% it scores +3.3.
- **It has no clear shape.** No ending pair stands out (the strongest, at three letters: *-hey ... -eol* 19 times against 11 expected). Kober had visible families; this is a faint tilt over many pairs. The parts of B are too small to show it on their own steadily.
- **One thing is unlike every language here.** Languages avoid repeating a word, or a near-copy, two places later. Voynich does not avoid it.

**What it does not show:**
- **It is not a sign of grammar.** The Rounds 18–21 kind of nonsense can produce it. Those strong-table settings do overshoot Voynich's word-order gap (Round 21), so no single setting has been shown to match both.
- **It does not look like the languages' link either.** Every readable language of this size scores +2.4 or more, and only the manuscript Latin falls below Voynich.
- **The test has a blind spot.** Manuscript Latin, a real language with heavy abbreviation, scores near zero. So a low score does not mean "no language" either.
- **Voynich A can't be judged.** At its size, Latin scores −0.2, German +0.6 and only Italian +2.6.

**On record: the score was changed on the way.** The first score was the usual one, mutual information. With it Voynich B already stood out (z = 2.4 and 3.0 for ending–ending at 2 and 3 letters). But in the strict version it went *down* when agreement was planted, so it could not be trusted there. The misfit score replaced it, after the first Voynich results were seen. Both are in the result files. The first draft of this round said that no meaningless text has the link; the 100 fresh texts were run to test that sentence, and refuted it. The generator texts were made again, because the originals were lost: the Round 20 and 21 fits came out identical, the Round 18 fit similar.

**Verdict:** no change. Voynich B's word order reaches a little past the next word, at 35–60% of a printed language's strength, and a meaningless procedure can do the same now and then. The ceiling of Round 21 holds: this test cannot tell a rule-driven generator from a language.

## Round 53: the Grotefend test, do Voynich's paragraphs open with a formula? And a paragraph-mark error, corrected (`rust/solver` `openers`; `analysis/results/openers_out.txt`)

Georg Friedrich Grotefend got into Old Persian by guessing that a phrase repeated at the start of inscriptions was a royal formula. Recipe books have formulas too: *Recipe*, *Item*, *Accipe*, *Ad*, *De*. Quire 20 of the Voynich, with its starred paragraphs, is often taken for a recipe collection. So: **do its paragraphs start with a small set of words?**

**The test:**
- **Openers:** the first word of every paragraph, compared with the first words of all other lines, because Voynich's line starts have habits of their own.
- **Match:** the chance that two openers are the same word. "×" is that chance divided by the same for the other line starts.
- **"Bare":** the same after taking a gallows letter off the front (*pchedal* → *chedal*), in case it is an ornament, like a painted initial.
- **Known texts:** two 14th-century Latin cookery books (Gloning's digital text of Mulon's edition, downloaded again with the user's OK), as printed and enciphered with my two-letters-per-word cipher; and seven medieval and early printed books in CATMuS and CREMMA with 40 or more paragraphs marked by a pilcrow (¶) at the start of a line.

| text | openers | commonest opener | match | × other line starts |
|---|---|---|---|---|
| **Voynich, stars section (Quire 20)** | 282 | *tchedy*, 2% | **0.19%** | **0.2** |
| the same, bare | 282 | *chedy*, 3% | 0.33% | 0.4 |
| Voynich, biological section / bare | 86 | *pol*, 5% / *ol*, 6% | 0.30% / 0.57% | 0.3 / 0.6 |
| Voynich, herbal A / bare | 167 | *tchor*, 2% / *chor*, 6% | 0.25% / 0.76% | 0.5 / 1.4 |
| Voynich, herbal B / bare | 65 | *pchedar*, 5% / *chedar*, 6% | 0.24% / 0.53% | 0.4 / 0.8 |
| Voynich, pharmaceutical section / bare | 40 | *pcheol*, 5% / *cheol*, 8% | 0.13% / 0.38% | 0.2 / 0.5 |
| *Liber de coquina* | 171 | *de*, 60% | 37.3% | 23 |
| *Tractatus de modo preparandi* | 82 | *ad*, 13% | 2.2% | 1.2 |
| the two, enciphered, one form per letter | 171 / 82 | 13% or more | 37.4% / 3.8% | 45 / 4.7 |
| the two, enciphered, several forms per letter | 171 / 82 | 6% or more | 12.3% / 1.3% | 62 / 6.4 |
| seven books with marked paragraphs | 45–119 | 9–86% | 2.1–74% | 1.3–673 |

**Result: no formula. The idea dies cheaply, as the TODO hoped it would if it was wrong.**
- **Voynich's openers are more varied than its other line starts, not less.** In the stars section 84% of them are different words, and two openers match five times less often than two ordinary line starts do.
- **Every known text repeats its openers more:** at least 11 times the stars section's rate as written, and at least 6 times when enciphered, even in the weakest case (the *Tractatus* with several forms per letter).
- **Taking off the gallows doesn't uncover a formula.** The commonest bare opener starts 3% of the stars paragraphs. In herbal A the bare openers match slightly more often than other line starts (×1.4, p = 0.04), the only one of ten comparisons to do so, which chance can produce.
- **What openers do share is their first letters.** In the stars section the same first two letters turn up twice as often as at other line starts: the paragraph gallows of Round 1.
- **No formula word deeper in the first line either.** In the cookery books *recipe* or *accipe* stands in about one first line in five, against 1–4% of other lines. In the stars section the words most typical of first lines are *opchedy* (8%, against 0%), *shedy* (15% against 8%) and *qopchedy* (6% against 0%): the *p* spellings of the paragraph's first line (Round 24), not one shared word.
- **So there is no crib here,** and the crib-constrained solve planned in the TODO has nothing to fix in place.
- **What this does not rule out:** a recipe book without a set opening, or a cipher in which a repeated word looks different each time, with far more forms per letter than the one tested.

### An error found on the way, and what it changes

The transcription marks a paragraph start with `<%>`. My parser used another sign, `@`, which only marks the first line of a block of text. So 480 of the 740 paragraph starts passed for ordinary lines, more than half of them in the stars section, and the lines before them for full lines. The parser is fixed, and every round that uses paragraph marks was run again. The corrected outputs replace the old ones in `analysis/results` (the `_rust_` files, `linestats_out.txt`, `amfill_out.txt`, `firstline_runs.txt` and the two `scribelines` files); the old ones are in the first public version (commit `aa93dfb`); the Python originals in `analysis/python_legacy` still have the error.

| round | claim | first version | corrected |
|---|---|---|---|
| 1 | paragraph-first lines that open with a gallows, against other lines | 75% against 18% | **82% against 9%** |
| 1, 13 | *p-* at line starts | a line-start habit | **a paragraph habit:** 1.3% of ordinary lines start with *p* |
| 13, 15 | junction link across a line break, B | 0.023 bits, "a tenth" | **0.005 bits, all but gone** |
| 24 | first line's own word forms, B / A | z = +16 / +13 | **z = +26 / +17** |
| 24, 47 | "only the last word adapts to the room left" | first word −0.2 glyphs, last −1.3 (B) | **wrong:** first −0.9, last −1.3 |
| 24, 50 | "*-am* is used more when the line is full" | +2.58 glyphs (B) | **wrong:** −0.15 ± 0.37 |
| 47, 49 | line-width variance, B, against chance | 0.49 | **0.37**, at the loose end of what scribes do |
| 8 | position-dependent cipher tables, best Voynich gain against the weakest broken test cipher | +0.115 against +1.22 | **+0.114 against +1.24** |
| 10 | "the key nulls more of Voynich's line edges than of the nonsense's" | 17–21% against 6% | **withdrawn:** 12–19% against 33% |
| 25 | the first line as its own cipher table, the same comparison | +0.126 against +1.15 | **+0.104 against +1.21** |

- **Three claims fall:** that only the last word adapts, that *-am* marks full lines, and that the key nulls Voynich's line edges more than it nulls nonsense. The third had already failed in the saved Rust run from December 16; I only noticed it now.
- **The rest gets stronger:** the first line as a class of its own, and the line as a closed unit.
- **Not affected:** Rounds 9 and 11 (rerun, identical) and every round that never looks at paragraphs, Round 52 included. Round 12 was not rerun: its rule only looks at line ends.
- **A leftover in Rounds 17, 18, 20 and 21:** those generators were fitted to line-first *p-* over all lines, paragraph starts included, so they put *p-* at any line start. A better generator would know where paragraphs begin.
- **No cipher test changes its answer:** every test cipher still breaks and Voynich still does not. **The verdict stays the same.**

## Round 54: the Ventris test, plant names as cribs (`rust/solver` `ventris`; `analysis/results/ventris_out.txt`)

Michael Ventris tested his sound values for Linear B on something known from outside the script: the names of Cretan towns. The nearest thing in the Voynich is its plants. Medieval herbals usually open a plant's page with its name, and 69 of the Voynich's 117 herbal pages with a readable first word open with a word found on no other page. So: **is there one key that turns the first words of many herbal pages into the names of the plants drawn there?**

**The test:**
- **Plants:** 41 pages where two early identifiers name the same plant, nearly always Theodore Petersen and Ethel Voynich ([table by René Zandbergen](https://voynich.nu/extra/herb_oldid.html), and the notes in the transcription file). On 39 the first word is readable.
- **Names:** 2–8 medieval Latin and Italian spellings per plant. The list is my own compilation, not taken from one herbal.
- **Key:** every sign stands for one letter; several signs may share a letter. A page scores its right letters minus twice its wrong ones. The program looks for the key with the highest total.
- **Fair comparison:** the same search with the names dealt out to the wrong pages, 999 times. If the names are really there, the true dealing must beat the wrong ones.
- **16 variants, fixed before the run:** the name as first word, anywhere in the first line, or running on from the first word; with or without the opening gallows; in full, cut short, or consonants only; glyph for letter, or two letters per word.

**Known answers first.** I enciphered the names with a random key, planted them on some of the pages and left the other pages as they are:

| names planted on | glyph for letter (12 variants) | two letters per word, in full (2) | two letters per word, consonants (2) |
|---|---|---|---|
| 5% of the pages (about 2) | noticed in 25–80% of 20 texts | 10–40% | 0–5% |
| 10% (about 4) | 65–100% | 65–70% | 10–15% |
| 25% (about 10) | **100%** | **95–100%** | **80–85%** |

So most of the identifications may be wrong and the test still works. **Voynich, 39 pages:**

| the name is … | true dealing | wrong dealings | p |
|---|---|---|---|
| the first word, in full | 9 | 9.8 ± 1.8 | 0.76 |
| the first word without its gallows, in full | 4 | 7.3 ± 2.0 | 0.98 |
| running on from the first word, in full | 21 | 15.4 ± 1.8 | **0.011** |
| any word of the first line, in full | 14 | 15.5 ± 1.9 | 0.88 |
| two letters per word, in full | 79 | 74.2 ± 4.6 | 0.19 |
| the other eleven variants | | | 0.049–0.97 |

**Result: no plant names.**
- **The best variant is a false friend.** Its key reads three pages perfectly: f13r (coltsfoot) as *farfara*, f29r (burdock) as *lappa* and f31r (henbane) as *cassilago*, 21 letters without an error. Unchanged, the same key reads **none** of the pages in the second set.
- **The second set says no as well.** On 43 readable pages where only one identifier names a plant, or the two disagree, that variant gives p = 0.98. Over both sets, 3 of 32 runs reach p ≤ 0.05, where chance gives 1.6, and no variant does so twice.
- **This is how false decipherments start.** Wrong dealings of the names give keys just as good: 15 letters right on average, and up to 21 or more about once in a hundred deals.
- **Same plant, same word? No.** Four plants are drawn on two pages each: scabious, thistle, knotgrass and bindweed. Three of the pairs share no rare word at all. The scabious pages share two, *kam* and *okaly*, as 15% of comparable page pairs do. This part needs no key and no list of names.

**What this does not rule out:**
- plants identified wrongly on more than three quarters of the pages, which is possible: Voynich's plants are notoriously hard to name, and Petersen knew some of Ethel Voynich's suggestions, so the two are not fully independent;
- names in another language, or in a spelling missing from my list;
- names that stand further down the page, or a cipher whose signs change their value.

**The 1857 test** in the TODO (two separate solves must read the same) has nothing to work on yet: no crib gave a reading that survives other pages.

## Round 55: can one nonsense recipe match all of Voynich's word-order numbers at once? (`rust/junction` `joint`, `measure`; `analysis/results/joint_out.txt`)

Rounds 20, 21 and 52 found meaningless generators that reach each of Voynich B's word-order numbers, but never all in one text. This round looks for a single setting that does. If there is none, that is a real limit on this kind of nonsense.

**The test:**
- **The generator** is the one of Round 21: words copied from recent lines and changed, a junction habit, and a random table of preferred word classes read from the spelling.
- **Fitted:** the 12 properties of Round 18 and three word-order numbers: the word-order gap, the word-pair preferences, and the part of the order kept by first and last glyphs.
- **Held out:** the link between words two apart (Round 52). It played no part in the search.
- **Search:** 800 random settings, then 60 variants of each of the three best. The two best settings then wrote 40 fresh texts each.

| | fit distance | word-order gap | word pairs | kept by first/last glyphs | link two apart (held out) |
|---|---|---|---|---|---|
| **Voynich B** | – | **0.246** | **20.1** | **0.171** | **+1.3** |
| best setting, K = 8, d = 1.2 | 1.64 ± 0.19 | 0.232 ± 0.037 | 22.5 ± 7.1 | 0.131 ± 0.022 | **−0.27 ± 0.52** |
| second, K = 64, d = 1.2 | 1.55 ± 0.19 | 0.242 ± 0.027 | 27.2 ± 8.0 | 0.126 ± 0.020 | **−0.41 ± 0.47** |
| Round 52, K = 16, d = 2 | 1.28 ± 0.16 | 0.294 ± 0.033 | 43.9 ± 9.1 | 0.117 ± 0.028 | +0.13 ± 0.73 |
| Round 52, K = 32, d = 2 | 1.82 ± 0.26 | 0.392 ± 0.034 | 63.4 ± 13.9 | 0.137 ± 0.026 | +0.51 ± 0.73 |

**Result: no setting matches everything.**
- **The gap and the word pairs can be matched together.** Both best settings do it, closer than any setting before.
- **The held-out link then disappears.** 0 of the 80 fresh texts reach Voynich's +1.3; the highest is +1.04. On average they score like texts with no such link at all.
- **The link only comes with too strong a table.** The four texts of Round 52 that reach +1.3 have word-pair preferences of 36 to 84, against Voynich's 20.
- **The edge part stays low.** The two best settings average 0.13 against 0.171, and 3 of their 80 texts reach Voynich's value.
- **No text gets all four.** Counting the 100 texts of Round 52 as well, 0 of 180 come near Voynich on all four numbers (gap within 0.05, pairs within 10, edge part within 0.03, link within 0.8; set before the new links were scored).

**What it means:**
- **This kind of nonsense needs one more rule.** The generator only looks one word back. Voynich B's words also lean, weakly, on the word before that.
- **It is not evidence of a message.** A rule that looks two words back would very likely add the link, because it would be built in. So this limits one family of generators, not nonsense in general.
- **The search has gaps.** It tried about 1,000 settings, with one or two texts each, so a better setting may have been missed.

**Verdict:** no change. The simplest copying recipe with a neighbour rule falls short of Voynich B in two places, both small.

## Round 56: do the zodiac pages name their sign or month? (`rust/solver` `starnames`; `analysis/results/starnames_out.txt`)

Round 54 looked for plant names, but the plants may have been named wrongly. The zodiac pages have no such doubt: the drawing shows the sign, and a later hand wrote the month's name beside it. So this is the safest set of names in the book: 12 pages, 10 signs (Aries and Taurus fill two pages each).

**The tests:**
- **Zodiac pages.** Is there one key that finds the right name on each page? The names are the signs and the months in Latin, Italian, French and German, in my own list of medieval spellings. A name may be any word, any label, a label that cuts the name short, or the words that open a ring of text at two letters a word. Key and score are those of Round 54. The comparison is the same search with the names dealt to the wrong pages, 499 times.
- **Round diagrams.** Four sets of 12 labels (f67r1, f67r2 twice, f67v1) and one set of 28 (f69v). Do they spell the 12 signs, the 12 months or the 28 mansions of the moon in order, from any starting point, in either direction? The comparison is 199 shuffled orders.
- **Twin pages.** Do the two Aries pages, or the two Taurus pages, share words found on no other zodiac page? This needs no key.

**Known answers first:** with names planted on every page or label, the right names beat 19 wrong dealings in 100% of the trials, for every way of writing them. With names on half of them it is 60–95% on the zodiac pages and 90–100% on the diagrams. Two letters a word *anywhere* in the text cannot be tested: with that many places to choose from, wrong names fit as well as planted ones.

**Result: nothing.**
- **Zodiac pages:** 40 searches (8 lists of names, 5 ways of writing them). The best has p = 0.104.
- **Diagrams:** 33 searches. The best has p = 0.090. By chance alone, about 4 of the 73 searches would fall below 0.05; none does.
- **Twins:** the two Aries pages share no word of their own. The two Taurus pages share two (*chal*, *okeodaly*), but 10 of the 64 pairs of pages with different signs share as much.

**What it means:** in these four languages, written with one sign or a few signs per letter, the zodiac pages don't name their sign or month in the places tested, and the labels don't list them in order. That doesn't show the text is empty: a scribe may see no need to name what the drawing shows.

**Verdict:** no change.

## Round 57: ciphers full of null words can be broken after all, and Voynich isn't one (`rust/solver` `nullmarg`; `analysis/results/nullmarg_out.txt`)

Rounds 48 and 51 left a blind spot: a two-letters-per-word cipher in which many words are nulls, copies of the cipher's own words that mean nothing. Round 51 even concluded that no search could break it, because the true key scored worse than wrong ones. This round set out to try one small leftover of that and found that the conclusion was wrong.

**What was wrong with the old scores:** they charged a null by the letters it spells under the key. So a key could make its nulls cheap, and wrong keys did.

**The new score** is a complete model of how such a text would be made. Each word is one of two things:
- **A null,** drawn from the text's own words. It costs what that cipher word's frequency says, whatever the key.
- **A real word:** two letters from the 4-gram letter model, given the real words before it, each written with one of the signs the key gives that letter.

The score adds up every way of choosing the nulls, so nobody has to say which words they are. The key search climbs this score directly. It assumes 30% nulls throughout.

**Known answers first.** The ciphers are Latin and Italian with 1–3 signs a letter (as in Round 48), and Latin, Italian and German with 4 or 8 signs a letter in each place, used unequally. The last kind has 314–344 signs, about as many as Voynich text has (277 in B, 337 in A). Each was solved from 5,000 words and checked on other pages.

| test ciphers | 0–40% nulls | 50% nulls | word-order gain on unseen pages, where broken |
|---|---|---|---|
| 1–3 signs a letter, 2 languages | **20 of 20 broken** | **4 of 4** | +0.49 to +1.87 |
| 4 signs a letter, 3 languages | **15 of 15** | **3 of 3** | +0.43 to +1.71 |
| 8 signs a letter, 3 languages | **15 of 15** | 1 of 3 | +0.45 to +1.42 |

"Broken" means 96–100% of the signs read correctly. The two failures read 45% and 64% of them and gain +0.07 and +0.12.

**Voynich, with the settings that break the 8-sign ciphers:**

| text | Latin | Italian | German |
|---|---|---|---|
| Voynich B | +0.011 | +0.021 | +0.052 |
| Voynich A | −0.026 | −0.004 | −0.021 |
| self-citation nonsense | +0.016 | +0.005 | −0.007 |

**Result: Voynich decodes like nonsense.** Its gains stay below +0.06, where every broken cipher reaches at least +0.43. So a two-letters-per-word cipher with up to 40% null words copied from its own words is **ruled out** in Latin, Italian and German, plain or with up to 8 signs a letter.

**Corrections to earlier rounds:**
- **The null rates in Rounds 48 and 51 were mislabelled.** The program was handed p/(1 − p) where it needed p, so the ciphers called 10, 20, 30 and 40% had 11, 25, 43 and 67% nulls. Both rounds now give the real rates, and the shared code checks its own rate.
- **"No search can fix that" (Round 51) was wrong.** It held for the two scores tried there, not for the evidence.

**Limits:**
- The Latin is Caesar's, not medieval recipe Latin (Round 36), and other languages weren't tried.
- At 50% nulls or more, with as many signs as Voynich has, the test isn't reliable.
- The first search settings broke only one of the five 8-sign Latin ciphers that finished. I tuned the settings on the 20% one. Voynich and the nonsense had been run once before that, with the weaker settings and the same outcome.
- The signs are cut by the fixed start + ending rule of Round 4. A cipher cut another way isn't covered, nor one whose nulls are parts of words.

**Next:** other designs whose test ciphers never broke may fall to the same idea, a complete model instead of a patched score. The first candidate is the Naibbe mixture with tables that change by page (Round 45). Added to TODO.

## Round 58: Naibbe-style ciphers with a new table per section or scribe can be broken now, and Voynich isn't one (`rust/solver` `naibbemarg`; `analysis/results/naibbemarg_out.txt`)

In the Naibbe-style mixture each word stands for one plaintext letter (the whole word is the sign) or for two (its start and its ending are). Rounds 43 and 45 left three gaps in it:
- **One-letter words that look like two-letter ones.** The old solver had to decide which words were one letter before solving, by their form, so its test ciphers never had such words.
- **A new table set for each section.** The herbal and biological sections were too short for the old test.
- **A new table set for every page.** Out of reach of every test so far.

**The model**, built the way Round 57's was. Every word can be read two ways:
- **One letter:** the whole word is a sign. Any of the 200 commonest words can be read this way, and so can any repeated word that doesn't split.
- **Two letters:** its start and its ending are signs, cut by the rule of Round 4.

The score adds up both readings of every word, assuming 40% one-letter words, with the letter model's context running on from word to word. So the solver never has to decide which words are one letter, even where a one-letter word looks exactly like a two-letter one.

**Test ciphers** in Latin, Italian and German, with 1–3 forms a letter in each place and 40% one-letter words:
- **"plain":** a one-letter word never looks like a start and ending from the tables (as in Round 43);
- **"ambiguous":** it may.

Tables per section, scribe or page are shuffled afresh for each group, and the plaintext runs on from group to group, as in Round 45. Each cipher was solved from at most 5,000 words of its even pages, with 8 restarts of 20,000 steps, and checked on its odd pages. The settings were chosen after one quick check (2 restarts broke three of the one-table ciphers) and not tuned on any failure.

**Controls**, all cut to Voynich B's own pages:
- self-citation nonsense;
- the two meaningless texts of Round 55 whose word order is closest to Voynich B's;
- the four of Round 52 that reach Voynich's link between words two apart.

The word-order gain shuffles each test page on its own, as Rounds 4–51 did. (Round 57 shuffled the whole test text. Here that change moved Voynich B's Latin gain from +0.183 to +0.182, so Round 57's numbers should stand.)

**The test ciphers:**

| table sets | broken | signs read right | word-order gain on unseen pages | dictionary words per 1,000 decoded letters |
|---|---|---|---|---|
| one for the whole text, plain | **3 of 3** | 99–100% | +2.99 to +3.52 | 50–63 |
| one for the whole text, ambiguous | **3 of 3** | 99–100% | +2.67 to +3.10 | 50–60 |
| one per scribe (hands 2 and 3) | **6 of 6** | 95–100% | +2.73 to +3.46 | 43–59 |
| one per section (herbal, biological, stars), broken | **5 of 9**: Italian in all three, German in biological and stars | 94–100% | +2.75 to +3.38 | 49–60 |
| the same, not broken: Latin in all three, German herbal | 4 of 9 | 19–33% | +0.43 to +0.90 | 0.7–4.3 |
| one per page (12 pages) | 0 of 36 | 3–26% | – | – |

"Broken" means 94% or more of the signs read right. A broken cipher reads as its plaintext: the Latin one-table cipher's unseen pages come out as *teneris arboribus incisis atque inflexis…* (spaces added), Caesar's own words. The true keys fit at +1.05 to +1.52 bits a word, against −1.9 to −3.2 for keys half shuffled or matched by frequency. Where the search failed, the true key still fit far better than the key it found (+1.32 to +1.48 against −0.18 to −0.39), so the search fell short, not the model.

**More search breaks the other four.** With 20 restarts of 40,000 steps, the settings of Round 57, all four were broken:
- Latin in the herbal section (96% of signs right, from only 1,708 words), the biological section (97%) and the stars section (99%);
- German in the herbal section (98%).

They gain +3.04 to +3.34 on unseen pages. So every section and scribe cipher broke, 15 of 15. Round 45's old test broke 6 of its 10 even with 32 restarts and none in the biological section, and its ciphers had no one-letter words that looked like two-letter ones.

Voynich B's same four sections, given the same harder search, gain +0.01 to +0.17, with 0.9–1.4 dictionary words per 1,000 decoded letters. Six meaningless herbal texts given it gain −0.04 to +0.10.

**A table per page stays out of reach.** Each of 12 pages of 250–560 words was solved alone and scored on itself. The true key fit better than the key the search found on all 36 cipher pages (+0.23 against −0.60 bits a word on average). But meaningless pages fit about as well as a real cipher read with its true key: Voynich B −0.01, self-citation nonsense −0.08, Round 55's texts +0.16. On one page, this method can neither break the cipher nor tell it from nonsense.

**Voynich and the meaningless texts**, with the same settings, on the same pages:

| text | runs | word-order gain on unseen pages | dictionary words per 1,000 decoded letters |
|---|---|---|---|
| broken test ciphers (with the six of other shares below) | 27 | **+2.41 to +3.52** | 43–63 |
| the four test ciphers, before more search broke them | 4 | +0.43 to +0.90 | 0.7–4.3 |
| Voynich B, one table set (Latin and Italian three seeds each, German one) | 7 | +0.05 to +0.18 | 1.3–5.4 |
| Voynich B, a table set per section | 9 | −0.02 to +0.15 | 0.8–5.7 |
| Voynich B, a table set per scribe | 6 | +0.07 to +0.16 | 0.9–4.8 |
| Voynich B, more search, or the model set to 20% or 60% one-letter words | 10 | +0.01 to +0.21 | 0.6–6.3 |
| Voynich A, one table set | 3 | +0.02 to +0.05 | 1.2–2.6 |
| meaningless texts, one table set | 17 | −0.02 to +0.11 | 0.6–4.1 |
| meaningless texts, per section and per scribe | 45 | −0.09 to +0.15 | 0.0–4.7 |
| meaningless herbal texts, more search | 6 | −0.04 to +0.10 | 0.4–6.4 |

**Result: Voynich decodes like nonsense.**
- **Its decodings hold no more dictionary words than nonsense does:** 0.6–6.3 per 1,000 letters, against 0.0–6.4 for the meaningless texts and 43–63 for a broken cipher.
- **Its word-order gain is small:** at most +0.21 in any of its 32 runs, where every broken cipher gains +2.41 or more. Even the four test ciphers the usual search failed on, with a fifth to a third of their signs right, gained +0.43 or more.
- **It is a little above the meaningless texts' on average,** +0.08 to +0.11 against +0.03. This is the small residue every decipherment has left on Voynich since Round 16 (+0.08 ± 0.04). About half of it comes from the junction habit (Round 19), and no meaningless text made so far copies all of Voynich B's word order (Round 55). A partly right key shows far more.
- **Its keys disagree from run to run.** Three Latin searches from different seeds read the same stretch of Voynich B in three wholly different ways (*ergleanamie…*, *ersbebeulidi…*, *ducfsprexure…*), with gains of +0.07 to +0.18. Each broken test cipher reads as its own plaintext.

**What it rules out,** in Latin, Italian and German, adding to Rounds 43 and 45:
- the Naibbe-style mixture with one table set for the whole text, also when one-letter words look like two-letter ones;
- a new table set for each scribe (Round 45: Latin only) or for each section, herbal, biological or stars (Round 45: some of these).

In each case all the test ciphers were broken and Voynich decoded like nonsense.

**Still out of reach:** a new table set for every page.

**Limits:**
- **The model assumes 40% one-letter words, but the share hardly matters.** Test ciphers with 20% or 60% broke just as well (6 of 6, 99–100% of signs right, gains +2.41 to +3.40). With the model set to 20% or 60%, Voynich B still reads as nonsense (gains +0.07 to +0.21, 0.6–6.3 dictionary words per 1,000 letters).
- A one-letter word must be one of the 200 commonest words, or a repeated word that doesn't split. The test ciphers have 1–3 forms a letter; a cipher with many more forms for its one-letter words isn't covered.
- The start and ending are cut by Round 4's fixed rule. A cipher cut another way isn't covered.
- The plaintexts are the Latin, Italian and German texts of Rounds 4–57, not medieval forms of them (medieval Latin: Round 36).
- The search settings were chosen after one quick check and not tuned on a failure. The harder search was then run on the four ciphers that hadn't broken, on Voynich B's same sections and on six meaningless herbal texts.

**Next:** the same kind of model for nomenclators whose spelled-out words mix letter forms of different lengths (Round 37), and a generator that looks two words back, to see whether it carries Voynich's small residue. Both are in TODO.

## What the rounds so far rule out

At the machines' demonstrated sensitivity:
- **Ruled out (Latin, Italian, German):**
  - a glyph-for-letter substitution;
  - a two-letters-per-word verbose cipher, plain or homophonic (Latin homophonic: broken with 32 restarts and the lowest-training-score rule, Round 26);
  - every two glyphs one letter, or every run of one Stolfi-style layer one letter (Latin, Italian, German; Round 28);
  - one Voynich word per plaintext letter, homophonic;
  - a Naibbe-style mixture of whole-word letters and start-plus-ending letter pairs, with one homophonic table set for the whole text (broken in known ciphers once the anneal starts cooler, Round 43), also when its one-letter words look like two-letter ones (Round 58);
  - the same mixture with a new table set for each scribe or for each section, herbal, biological or stars (Round 58, with a model that adds up both readings of every word; Round 45 for some of these);
  - a word-for-word codebook over the 300 commonest words (five seeds, Round 27), or the 1,000 commonest (Italian; Latin only weakly tested; Round 29);
  - a nomenclator: 300 code words, the other words spelled out with a glyph substitution (Round 31), or with two glyphs per letter, plain or homophonic with up to about 240 forms (Round 37);
  - a syllabary read with either unit rule above and the syllable rule above (five seeds, Round 27), or with open (CV.CV) syllables (Round 28);
  - a glyph substitution or two-letter verbose cipher whose tables change at line starts, line ends and paragraph starts, or with the whole paragraph-first line as its own table (Round 25);
  - either of those with null gallows or *m* at line edges, or (two-letter cipher) with filler words at every line edge;
  - either of those with nulls the key chooses itself among edge unit types, or among all glyph types anywhere in the line (glyph substitution, Round 34; two letters per word, Round 38);
  - a glyph substitution with nulls dropped in token by token, as random or doubled letters: they cannot bring any of ten languages down to Voynich's h2 (Round 42);
  - either of those after line-final *-am* is restored to its likeliest full *a-* ending;
  - word endings as a relabeled Latin, Italian or German ending system (Round 22);
  - herbal pages that open with the plant's Latin or Italian name, in a letter-for-sign or two-letters-per-word cipher, as long as a quarter of the 39 plant identifications used are right (Round 54).
- **Ruled out (Czech, Catalan, Occitan, Greek, Hebrew, Arabic; Round 23):**
  - a glyph-for-letter substitution;
  - one Voynich word per plaintext letter, homophonic;
  - a word-for-word codebook over the 300 commonest words;
  - word endings as a relabeled ending system of any of these languages;
  - a two-letters-per-word cipher: plain in all six (Occitan in Round 26); homophonic in all but Arabic (Occitan, Greek and Hebrew in Round 26);
  - a syllabary: Czech, Catalan, Occitan and Greek (Greek in Round 33); Hebrew and Arabic have no written vowels to cut syllables at.

  For each design, a cipher I built was broken on unseen pages, while Voynich decoded like nonsense.
- **Ruled out (Latin, Italian and German; Round 57):** a two-letters-per-word cipher, plain or homophonic with up to 8 signs a letter, in which up to 40% of the words are nulls copied from the cipher's own words.
- **Ruled out in part (Latin, Italian, French and German; Round 56):** the zodiac pages naming their sign or month, and the 12- and 28-part diagrams listing signs, months or moon mansions in order, in the places and spellings tested.
- **Ruled out (medieval recipe and herbal Latin, 14th–15th century; Round 36):** a glyph-for-letter substitution; a two-letters-per-word cipher, plain or homophonic (32 restarts); one Voynich word per plaintext letter, homophonic; a 300-word codebook; word endings as a relabeled ending system. Same rule: each test cipher was broken first. A syllabary only weakly: its test cipher was only partly broken.
- **Not ruled out:**
  - Naibbe-style mixtures with a new table set for every page (Round 58: on one page the method can neither break its test cipher nor tell it from nonsense), or with many more forms a letter than the 1–3 tested;
  - syllabaries cut into units some other way;
  - codebooks beyond the 1,000 commonest words, or nomenclators whose spelled-out words use letter forms of mixed length (two-glyph forms, plain or homophonic: Round 37);
  - other languages, a dialect, or medieval forms of Italian and German (medieval recipe and herbal Latin: Round 36); the homophonic two-letter cipher in Arabic, where the letter model prefers a wrong key (Round 26); a syllabary in Hebrew and Arabic (written without vowels, so this test cannot cut syllables);
  - a two-letters-per-word cipher in which half or more of the words are nulls copied from its own words (Round 57 breaks its test ciphers up to 40%), or whose nulls are parts of words chosen token by token, or in other languages than Latin, Italian and German;
  - structured nonsense.

## Why "prove it" has a ceiling

- **Deliberate nonsense cannot be proven from the text alone.** Any string is the ciphertext of some message under some key, for example a codebook. Proving there is no message needs outside evidence, such as the maker's working notes or a period generating tool that reproduces every measured property.
- **A hidden message can only be proven by a decipherment that meets the conditions in the last section.** Statistics can narrow the field, as above, but cannot deliver the plaintext.

So the question as posed has one branch that cannot be proven in principle, and one that is still open.

**Verdict: MS 408 is an artificial, rule-driven writing system, not a known European language and not random.** Whether a message sits underneath cannot be decided from the statistics alone.

After Rounds 4 to 12, the remaining space is narrower:
- in Latin, Italian and German it is none of these: a glyph substitution, a plain or homophonic two-letter verbose cipher, a word-per-letter homophonic cipher, a 300-word codebook, a syllabary (under my unit and syllable rules), a cipher whose tables change at line edges or that pads line edges with nulls, a two-letter cipher with up to 40% null words (Round 57), or a Naibbe-style mixture with one table set or a new one for each scribe or section (Rounds 43 and 58);
- if it carries a message, the encoding is something else (larger codebooks, page-dependent tables, other unit cuts) or the language is another one;
- otherwise it is structured nonsense. A copying generator with a junction habit and a fixed table of preferred word-class pairs comes close on every measured property, including word order (Rounds 20 and 21). But such a procedure is formally the same as a language whose word classes are marked by endings and kept in preferred orders, so statistics cannot separate the two.

Rounds 13 to 16 sharpen both branches:
- **Lines are units.** The word-junction link inside a line, about 0.24 bits in B, all but vanishes across a line break (0.005 bits). Verse written line by line does this, and prose wrapped at the margin does not. Every scribe's hand shows it (Rounds 13 and 15).
- **The decipherment residue is real but small.** Every decipherment leaves a word-order gain of +0.08 ± 0.04 on Voynich, against +0.004 for nonsense and +1.2 to +2.6 for a broken cipher (Round 16).
- **Half of that residue comes from the junction habit, not from meaning.** Meaningless text with a Voynich-strength junction habit leaves +0.042 (Round 19). The rest is within reach of the word-order structure measured in Round 18.
- **The zodiac labels are not a day count** (Round 14).
- **Voynich word order can be generated.** A fixed random table of preferred word-class pairs, added to the copying generator, reaches Voynich's word-order gap and word-pair preferences (Round 20). With classes read from the word's first glyph and ending, one setting also matches the share carried by word edges, at about two thirds of Voynich's strength (Round 21). No setting of that generator matches all the word-order numbers at once: when the gap and the word pairs fit, the weak link between words two apart is missing (Round 55).
- **Voynich word order has two levels.** A junction habit fitted to Voynich explains only a quarter to a half of it (Round 18). Of the rest, 57–70% sits in the words' first and last glyphs, as in Latin and Italian. Among common words, the remaining word-level part is as strong as Latin's and spread over the whole text. No generator tested reproduces it.
- **Voynich's small excess of real words under a syllabary is a property of its word list.** It depends on the stock of word parts (generators that invent stems freely fall short, Round 30; generators held to Voynich's stems reach or pass it, Round 39) and on which start goes with which ending. A generator given Voynich's start-ending table matches Voynich in all five jobs, and Voynich with its endings shuffled falls below every meaningless text (Round 41). On means of 10–15 runs the excess is 1–6 points; single runs of one text scatter by about 5 points.

No glyph has a stable letter value. Each line is a self-contained unit: the word-junction rule does not cross line breaks, as in verse and unlike wrapped prose (Round 13). Line-final *-am* is a line-end variant of the *-ar/-aiin/-al* endings, with the same stems and no shortening (Round 11). Only a decipherment that meets the conditions below can decide it, and none exists. The 2026 claims I found are self-published (Sinhala, Italian anagrams, an alchemy compendium, an "industrial manual"). One academic report from November 2026 explicitly withdrew its own earlier claims.

## The test that would settle it

A real decipherment must do all of the following:
- Fix one key in advance.
- Apply the key to pages it was not tuned on.
- Produce grammatical text in a single real language.
- Leave no free choices, such as anagrams or a different language word by word.

The cheaper plant-label test has now been run (Round 3). Its result counts against the labels being plant names. Plant names at the head of the herbal pages have been tried too, with the same answer (Round 54).

Sources: [Greshko 2025, Cryptologia](https://tandfonline.com/doi/full/10.1080/01611194.2025.2566408) · [Schneier on the Naibbe cipher](https://www.schneier.com/blog/archives/2025/12/substitution-cipher-based-on-the-voynich-manuscript.html) · [The Art Newspaper, Jan 2026](https://www.theartnewspaper.com/2026/01/07/can-a-new-cipher-help-to-explain-the-mysterious-voynich-manuscript) · [arXiv 2608.17096](https://arxiv.org/pdf/2608.17096) · 2026 Zenodo claims: [20198001](https://zenodo.org/records/20198001), [20109175](https://zenodo.org/records/20109175), [20253105](https://zenodo.org/records/20253105), [18223681](https://zenodo.org/records/18223681) · [withdrawn-claims report (academia.edu)](https://www.academia.edu/180128705) · [voynich.nu ZL transcription](https://www.voynich.nu/data/ZL3b-n.txt)

Round 22: `junction endings <data dir> <generator text dir>` (in `rust/junction`). Round 24: `linestats <data dir>` (in `rust/solver`). Round 25: `firstline <data dir> k/3`. Round 26: `homophonic <data dir> k/3 latin,occitan,greek,hebrew,arabic 8,32 3` (test ciphers), with `voynich` appended (Voynich B), and `homophonic <data dir> k/3 occitan 32 3 plain` (plain Occitan). Round 27: `codebook_run <data dir> k/3 - <seed>` and `syllabic <data dir> k/3 - 0 <seed>`, seeds 1-4. Round 28: `glyphpairs <data dir> k/3 [layers]` and `syllabic <data dir> k/3 - 0 0 open`. Round 29: `codebook_run <data dir> k/3 - 0 1000`. Round 30: `syllabic <data dir> 0/1 - 0 0 x gen=<generator text>` for each of the three generator texts. Round 31: `nomenclator <data dir> k/3`, then `nomenclator <data dir> 9/10` (the German nonsense baseline). Round 33: `syllabic <data dir> k/3 greek`. Round 34: `nullsolve <data dir> k/3 anywhere`. Round 35: `naibbe <data dir> 0/1 <seed> <restarts> 0,1 [staged|truth|-] [iters=N]` for seeds 1000, 2000, 3000 (32 restarts; 8 staged; 8 with iters=300000; truth). Round 36: `prep_langs <data dir>` writes `medrec_*` and `medlat_*` from `dl_la_liber`, `dl_la_tract` and `dl_la_ahe` (the herbal page saved from the browser); then, for each of medrec and medlat, `decipher`, `codebook_run` and `syllabic <data dir> k/3 <lang>`, and `junction endings <data dir> <generator text dir> latin,italian,german,<lang>`; `homophonic <data dir> k/3 medlat 32 3 [plain|voynich]`; `residue <data dir> <efit_grammar.txt>,<gfit_grammar.txt>,<jfit_junction.txt> k/3 medlat`; and `decipher <data dir> k/3` again for the hit breakdown. Round 38: `nullps <data dir> k/3 32` (and `8`). Round 39: in `rust/junction`, `junction <data dir>/B_lines.txt <out_prefix> 400 3 edgegrammar tight` (and `tight1`), then `syllabic <data dir> k/3 - 0 0 x gen=<out_prefix>_grammar.txt` and the same with `breakdown`. Round 40: the same with `tightq`, and the syllable test for seeds 0-4. Round 41: `pairs <data dir> <out dir> <generator texts>` (in `rust/solver`), then `syllabic <data dir> k/3 - 0 <seed> x gen=<out dir>/B_same.txt` for seeds 0-4, with and without `vpages`, and the same for `B_shufend.txt`, `tqfit_grammar.txt` and `tqfit_grammar_voyend.txt`. Round 42: `tokennull <data dir>`. Round 43: `naibbe <data dir> k/3 <seed> 8 all - tstart=1000` (seeds 1000, 2000, 3000 for the test ciphers), with 32 restarts for the 32-restart table, and `naibbe <data dir> k/3 1000 8 0,1 basin` for the basin test. Round 44: `decipher <data dir> k/3 tstart=1000`, `homophonic <data dir> k/3 latin,occitan,greek,hebrew,arabic 8 3 tstart=1000`, and the same with `voynich` before `tstart=1000` for Voynich B. Round 45: `naibbe <data dir> k/3 <seed> 8 all - tstart=1000 groups=I` (or `groups=H`), seeds 1000 and 2000, and seed 1000 with 32 restarts. Round 46: `pairs <data dir> <out dir>` writes `B_lastglyph.txt`; then `syllabic <data dir> k/3 - 0 <seed> x gen=<out dir>/B_lastglyph.txt`, seeds 0–9. Round 48: `wordnulls <data dir> k/3 8 tstart=50` and `tstart=1000`, and `wordnulls <data dir> k/3 32 tstart=1000`. Round 50: `amfill <data dir> <table.tsv>`. Round 53: `openers <data dir>`, with the two cookery books in `<data dir>/dl_la_liber` and `dl_la_tract` and the manuscripts of Rounds 47 and 49; the reruns use the commands of their own rounds. Round 54: `ventris <data dir> <power|real|single|twins|names>`. Round 55 (in `rust/junction`): `junction joint <data dir>/B_lines.txt 800`, the same with `60` and the three settings printed in the output file, `junction more` for 40 texts of each of the two best settings, then `junction measure <data dir>/B_lines.txt <folder>` and `kober <data dir> 2 200 texts=<folder>`. Round 56: `starnames <data dir> <twins|power|orderpower|zodiac|order>`. Round 57: `nullmarg <data dir> truth`; `nullmarg <data dir> solve k/3 "only=8-sign"` (any part of a job's name; `, as ` picks nonsense and Voynich; the ciphers with fewer signs ran with `restarts=6`). Round 58: `naibbemarg <data dir> truth <one|groups=I|groups=H|pages>`; `naibbemarg <data dir> solve <one|checks|pages|groups=I|groups=H> k/3 restarts=8 steps=20000`; the repeat searches `naibbemarg <data dir> solve checks restarts=8 steps=20000 seed=1580 "only=VOYNICH B, as Latin"` (and `as Italian`, and `seed=2580`); the harder search `naibbemarg <data dir> solve groups=I restarts=20 steps=40000 "only=<job name>"`; the other shares `naibbemarg <data dir> solve one restarts=8 steps=20000 only=ambiguous share=0.2` (and `share=0.6`) and `naibbemarg <data dir> solve one restarts=8 steps=20000 "only=VOYNICH B" one=0.2` (and `one=0.6`). Round 52: `ab_lines <data dir>`; in `<data dir>/gen`, `junction ../B_lines.txt jfit 1200 3`, the same with `gfit 1200 3 grammar` and `efit 1200 3 edgegrammar`; then `kober <data dir> <1|2|3> 300 [strict]`, `kober <data dir> 2 200 calib=60 [bygroup] [strict]`; `junction more <data dir>/B_lines.txt <folder>/<name> 20 "<setting>"` for the five settings (exact strings in the Round 18 and 21 fit logs), then `kober <data dir> 2 200 texts=<folder>`. Round 51: `nulltol <data dir> k/3 8 4`; `wordnulls <data dir> k/3 8 tstart=1000 mix=0.3` (and `mix=0.6`), with `voynich` appended for the nonsense and Voynich jobs (that run also prints the true keys' scores). Round 47: `scribelines <data dir> <cremma dir>`, where `<cremma dir>` holds the `data/<manuscript>/*.txt` files of CREMMA-Medieval-LAT, one folder per manuscript. Round 49: fetch `https://datasets-server.huggingface.co/rows?dataset=CATMuS/medieval&config=default&split=<split>&offset=<k*100>&length=100` for every block into `<json dir>/<split>.<offset>.json`, then `catmus_tsv <json dir> <table.tsv>` and `scribelines <data dir> <cremma dir> <table.tsv>`. Round 37: `nomenclator <data dir> k/3 300 pairs`, `nomenclator <data dir> k/3 300 hompairs`, and `nomenclator <data dir> j/10 300 hompairs250 <restarts>` for jobs 0 and 1 (8 restarts) and job 0 (32 restarts). Round 32: `syllabic <data dir> 0/1 - 0 <seed> x breakdown` for seeds 0-4, and with `gen=<generator text>` (reloads the saved keys in `analysis/results/keys`). Round 23 (all Rust): `prep_langs <data dir>` writes the six language files from the downloads (`dl_*` folders); then, from `analysis/`, `decipher <data dir> k/3 czech,catalan,occitan,greek,hebrew,arabic` (the 60 letter jobs), `codebook_run` with the same arguments, `syllabic <data dir> k/3 czech,catalan,occitan`, and `junction endings <data dir> <generator text dir> latin,italian,german,czech,catalan,occitan,greek,hebrew,arabic`. Reproduce: the Python scripts now live in `analysis/python_legacy/` and are run from that folder (data and results paths may need adjusting). Each has a Rust port of the same name in `rust/solver/src/bin`, built to `D:\rust\target\release`, run from `analysis/`, with outputs in `analysis/results/*_rust_runs.txt`. The original commands: `python analysis/python_legacy/<script>.py <data dir>` for vms, lines, meaning, generator, label_match, hints and codebook; `python analysis/python_legacy/naibbe.py <data dir> k/11 [seed]` runs Naibbe-style job k; `python analysis/python_legacy/syllabic.py <data dir> k/17` runs syllabary job k; `python analysis/python_legacy/linepos.py <data dir> k/16` runs line-position job k; `python analysis/python_legacy/nulls.py <data dir> k/18` runs edge-nulls job k; `python analysis/python_legacy/nullsolve.py <data dir> k/10` runs solver-chosen-nulls job k (needs the saved Round 8 keys); `python analysis/python_legacy/abbrev.py <data dir>` runs the line-end counts; `linebreak.py`, `zodiac.py`, `hands.py` and `junction.py` (same usage) run Rounds 13–15 and 17; `python analysis/python_legacy/residue.py <data dir> <text prefix> k/3` runs the Round 19 solver jobs; Round 18 is Rust: `cargo build --release` in `rust/junction`, then `junction <B_lines.txt> <out_prefix> 1200 3` for the fit and `junction shuffle <out_prefix> <lines.txt>...` for the edge-keeping shuffle, `junction pairs <lines.txt>...` for the word pairs (`B_lines.txt` holds the Voynich B paragraph lines, one per row); `python analysis/python_legacy/spread.py <data dir> k/16` runs seed job k of Round 16; `python analysis/python_legacy/amfix.py <data dir> k/12` runs -am job k; `python analysis/python_legacy/decipher.py <data dir> k/10` runs part k of the 20 decipherment jobs. The data directory must hold the transcription and the three Gutenberg files (pg218, pg1012, pg2229).
