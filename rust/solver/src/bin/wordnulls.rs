//! Round 48 (TODO "token nulls inside a verbose cipher"): the two-letters-per-word cipher, plain or homophonic, with
//! null WORDS dropped in token by token: before each real word, with probability p, a copy of a random real cipher
//! word from elsewhere in the text. The nulls use the same word types as the message, so no key can mark a type as
//! null (Round 38 covered nulls the key can mark). The attack is the plain prefix+suffix solve of Rounds 4 and 26; the
//! question is up to which null rate the known ciphers still break. Voynich's own scores for this cut are in Rounds
//! 4, 26 and 44 (+0.01 to +0.14).
//! Round 51: with "mix=<m>" the key is solved under a null-tolerant letter model, the 4-gram model mixed with the
//! letter frequencies, P' = (1-m) P4 + m P1, so that the letters a null word puts into the stream cost little; the
//! test pages are still scored with the plain model. With "voynich" the nonsense and Voynich jobs run too.
//! Usage: wordnulls <data_dir> [k/n] [restarts=8] [tstart=50] [mix=<m>] [voynich]
use solver::{dec::*, letters::{solve, S, K}, setup::*, *};

fn with_nulls(words: &[String], p: f64, n: usize, rng: &mut Rng) -> Vec<String> {
    let mut out = Vec::with_capacity(n);
    for w in words {
        while out.len() < n && rng.unit() < p { out.push(words[rng.below(words.len())].clone()); }
        if out.len() >= n { break; }
        out.push(w.clone());
    }
    out
}

/// Round 51 diagnostic: bits per letter of the decoded train stream under a model that may skip any word as a null
/// (prior eps, a null's letters scored by letter frequency), best path by dynamic programming. The context of a kept
/// word is the last three letters of the two kept words before it; up to 3 nulls in a row.
fn skip_bits(words: &[Vec<usize>], l: &[f64], p1: &[f64], eps: f64) -> f64 {
    let n = words.len(); const G: usize = 4;
    let lp1: Vec<f64> = p1.iter().map(|p| p.log2()).collect();
    let nullc: Vec<f64> = words.iter().map(|w| eps.log2() + w.iter().map(|&x| lp1[x]).sum::<f64>()).collect();
    let ll = |ctx: &[usize], xs: &[usize]| { let mut s = ctx.to_vec(); let mut t = 0.0;
        for &x in xs { s.push(x); let m = s.len(); t += if m >= 4 { l[((s[m - 4] * K + s[m - 3]) * K + s[m - 2]) * K + s[m - 1]] } else { lp1[x] }; } t };
    // best[(i, d)]: best score with word i kept and the previous kept word at i - d (d = 0: none before)
    let mut best: Vec<[f64; G + 2]> = vec![[f64::NEG_INFINITY; G + 2]; n];
    let keep = (1.0 - eps).log2();
    for i in 0..n {
        let lead: f64 = (0..i).map(|j| nullc[j]).sum::<f64>();
        if i <= G { best[i][0] = lead + keep + ll(&[], &words[i]); }
        for d in 1..=(G + 1).min(i) {
            let j = i - d;
            let gap: f64 = (j + 1..i).map(|k| nullc[k]).sum();
            for d2 in 0..=(G + 1) {
                let prev = best[j][d2]; if prev == f64::NEG_INFINITY { continue; }
                let mut ctx: Vec<usize> = Vec::new();
                if d2 > 0 && d2 <= j { ctx.extend(&words[j - d2]); }
                ctx.extend(&words[j]);
                let c = &ctx[ctx.len().saturating_sub(3)..];
                let v = prev + gap + keep + ll(c, &words[i]);
                if v > best[i][d] { best[i][d] = v; }
            }
        }
    }
    let tail = |i: usize| (i + 1..n).map(|k| nullc[k]).sum::<f64>();
    let tot = (n.saturating_sub(G + 1)..n).flat_map(|i| best[i].iter().map(move |&b| (i, b))).map(|(i, b)| b + tail(i)).fold(f64::NEG_INFINITY, f64::max);
    -tot / words.iter().map(|w| w.len()).sum::<usize>() as f64
}

fn main() {
    let mut a: Vec<String> = std::env::args().collect();
    tstart_arg(&mut a);
    let (part, nparts) = part_arg(a.get(2));
    let dt = Data::load(&a[1]);
    let restarts: usize = a.get(3).map_or(8, |x| x.parse().unwrap());
    let mix: Option<f64> = a.iter().find_map(|x| x.strip_prefix("mix=")).map(|x| x.parse().unwrap());
    let voy = a.iter().any(|x| x == "voynich");
    let suf = suffixes();
    let mut jobs: Vec<(String, Pages, &str)> = Vec::new();
    let mut truth: Vec<Option<std::collections::HashMap<String, usize>>> = Vec::new();
    for (lang, plain, lm) in [("Latin", dt.lat2(), "Lat-1st"), ("Italian", dt.ita2(), "Ita-70%")] {
        for hom in [false, true] {
            let base = verbose2(plain, dt.n_tok, hom, &mut Rng(49 + hom as u64));
            for p in if mix.is_some() { vec![0.0, 0.1, 0.2, 0.3, 0.4] } else { vec![0.1, 0.2, 0.3, 0.4] } {
                let ws = with_nulls(&base, p / (1.0 - p), dt.n_tok, &mut Rng(4900 + (100.0 * p) as u64));
                jobs.push((format!("CONTROL {lang} {} + {:.0}% null words", if hom { "homoph 2-letter" } else { "2-letter" }, 100.0 * p), paginate(&ws), lm));
                // the true key, rebuilt from the same (deterministic) tables verbose2 uses
                let freq = freq_order(&letters(plain));
                let (pt, st) = (homophone_table(&freq, &owned(&PRE), hom), homophone_table(&freq, &owned(&SUFS), hom));
                let mut tm = std::collections::HashMap::new();
                for (c, v) in &pt { for x in v { tm.insert(format!("{x}-"), (*c as u8 - b'a') as usize); } }
                for (c, v) in &st { for y in v { tm.insert(format!("-{y}"), (*c as u8 - b'a') as usize); } }
                truth.push(Some(tm));
            }
        }
    }
    if voy {
        let neg = paginate(&dt.nonsense_lines(&mut Rng(11)).concat()[..dt.n_tok]);
        for lm in ["Latin", "Italian"] { jobs.push(("NONSENSE self-citation".into(), neg.clone(), lm)); truth.push(None); }
        for lm in ["Latin", "Italian", "German"] { jobs.push(("VOYNICH B".into(), dt.vb.clone(), lm)); truth.push(None); }
        for lm in ["Latin", "Italian"] { jobs.push(("VOYNICH A".into(), dt.va.clone(), lm)); truth.push(None); }
    }
    for (i, (name, pg, lm_name)) in jobs.iter().enumerate() {
        if i % nparts != part { continue; }
        let lm = &dt.lms[lm_name];
        let uf = |w: &str| ps_units(w, &suf);
        match mix {
            None => { run_f(name, pg, lm_name, lm, &uf, "prefix+suffix", 60000, restarts, &mut Rng(4950 + i as u64)); }
            Some(m) => {
                let l2: Vec<f64> = lm.l.iter().enumerate().map(|(j, &x)| ((1.0 - m) * x.exp2() + m * lm.p1[j % K]).log2()).collect();
                let mut r = Rng(4950 + i as u64);
                let (train, test) = train_test(pg);
                let vi = vocab_f(&train, &uf);
                let u = encode_f(&train, &uf, &vi);
                let key = solve(&u, &S { l: &l2, p1: &lm.p1, n: u.len(), lambda: LAMBDA }, 60000, restarts, ILS, *TSTART_RUN.get().unwrap_or(&TSTART), &mut r).0;
                let (ev, tr) = (evaluate_f(&key, &vi, &test, &uf, lm, &mut r), evaluate_f(&key, &vi, &train, &uf, lm, &mut r));
                let hmix = bits_per_char(&u.iter().map(|&x| key[x]).collect::<Vec<_>>(), &l2);
                let tk = truth[i].as_ref().map(|tm| { let mut k = vec![0usize; vi.len()]; for (un, &j) in &vi { k[j] = *tm.get(un).unwrap_or(&0); } k });
                let tstr = tk.map_or(String::new(), |k| { let p: Vec<usize> = u.iter().map(|&x| k[x]).collect();
                    let dec = |k: &[usize]| -> Vec<Vec<usize>> { train.iter().flatten().map(|w| uf(w).iter().filter_map(|x| vi.get(x)).map(|&j| k[j]).collect::<Vec<usize>>()).filter(|w: &Vec<usize>| !w.is_empty()).collect() };
                    let (df, dtr) = (dec(&key), dec(&k));
                    let sk = [0.1, 0.25, 0.4].iter().map(|&e| format!("eps {e}: found {:.3} true {:.3}", skip_bits(&df, &lm.l, &lm.p1, e), skip_bits(&dtr, &lm.l, &lm.p1, e))).collect::<Vec<_>>().join(", ");
                    format!(" | TRUE key: train H {:.2} (mixed {:.2}) | skip model {sk}", bits_per_char(&p, &lm.l), bits_per_char(&p, &l2)) });
                println!("{name:44}{lm_name:8} mix {m} tstart {} | train H {:.2} (mixed model {hmix:.2}) | TEST H {:.2}  gain(word order) {:+.3}  dict hits/1000ch {:5.1}{tstr}",
                         TSTART_RUN.get().unwrap_or(&TSTART), tr.h, ev.h, ev.gain_word, ev.dict_per_k);
                println!("{:52}test sample: {}", "", ev.sample.chars().take(120).collect::<String>());
            }
        }
    }
}
