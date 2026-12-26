//! Port of analysis/naibbe.py: Naibbe-style mixture test (after Greshko 2025), four checks built in.
//! Plaintext cut at random into 1- and 2-letter pieces: a 1-letter piece is a whole cipher word (homophones), a
//! 2-letter piece is prefix(letter 1) + suffix(letter 2). Which words are which is fixed BEFORE solving by a
//! productivity rule (start and ending each combine with >= 4 partners); then the validated letter solver runs.
//! With "staged" as sixth argument (Round 36): solve the start+ending units first, with the one-letter words left out
//! of the stream, then give each one-letter word unit its best letter with that key fixed, then polish every unit by
//! coordinate ascent on the full stream.
//! With "basin" (Round 43): the known ciphers only; their true key with a share f of unit types set to random letters
//! is handed to the solver's local search (polish, letter swaps, kicks) and to a cool anneal, to see how far from the
//! answer the search still finds it.
//! Usage: naibbe <data_dir> [k/n] [search seed] [restarts=8] [job,job,...|all] [staged|truth|basin|-] [iters=60000] [tstart=50]   (restarts and jobs: Round 35; tstart: Round 43)
use solver::{dec::*, letters::{solve, solve_from, S, K}, setup::*, *};
use std::collections::{HashMap, HashSet};

/// returns the cipher words and the true letter (0-25) of every unit the cipher's tables define: "=w" (one-letter word),
/// "x-" (start), "-y" (ending)
fn naibbe_cipher(plain: &[String], n: usize, vb: &Pages, rng: &mut Rng) -> (Vec<String>, HashMap<String, usize>) {
    let lt: Vec<char> = letters(plain).chars().collect();
    let (out, truth, _) = naibbe_from(&lt, 0, n, vb, false, rng);
    (out, truth)
}
/// the cipher of the letters from `start` on, until n words. With `shuffled` (Round 45) the start, ending and whole-word
/// lists are shuffled first, so that each call makes a new table set. Also returns the index of the next unused letter.
fn naibbe_from(lt: &[char], start: usize, n: usize, vb: &Pages, shuffled: bool, rng: &mut Rng) -> (Vec<String>, HashMap<String, usize>, usize) {
    let freq = freq_order(&lt.iter().collect::<String>());
    let (mut pre, mut sufs) = (owned(&PRE), owned(&SUFS));
    if shuffled { rng.shuffle(&mut pre); rng.shuffle(&mut sufs); }
    let (p, s) = (homophone_table(&freq, &pre, true), homophone_table(&freq, &sufs, true));
    let combos: HashSet<String> = p.values().flatten().flat_map(|a| s.values().flatten().map(move |b| format!("{a}{b}"))).collect();
    let mut pool: Vec<String> = most_common(&vb.concat()).into_iter().map(|x| x.0).filter(|w| !combos.contains(w)).take(60).collect();
    if shuffled { rng.shuffle(&mut pool); }
    let u = homophone_table(&freq, &pool, true);
    let li = |c: &char| (*c as u8 - b'a') as usize;
    let mut truth: HashMap<String, usize> = HashMap::new();
    for (c, v) in &u { for w in v { truth.insert(format!("={w}"), li(c)); } }
    for (c, v) in &p { for w in v { truth.insert(format!("{w}-"), li(c)); } }
    for (c, v) in &s { for w in v { truth.insert(format!("-{w}"), li(c)); } }
    let suf = suffixes();
    let (mut out, mut i) = (Vec::new(), start);
    while out.len() < n && i + 1 < lt.len() {
        if rng.unit() < 0.4 { let v = &u[&lt[i]]; out.push(v[rng.below(v.len())].clone()); i += 1; }
        else {
            let (a, b) = (lt[i], lt[i + 1]);
            let ok: Vec<(&String, &String)> = p[&a].iter().flat_map(|x| s[&b].iter().map(move |y| (x, y)))
                .filter(|(x, y)| ps_units(&format!("{x}{y}"), &suf) == vec![format!("{x}-"), format!("-{y}")]).collect();
            let (x, y) = if ok.is_empty() { (&p[&a][0], &s[&b][0]) } else { ok[rng.below(ok.len())] };
            out.push(format!("{x}{y}")); i += 2;
        }
    }
    (out, truth, i)
}

/// coordinate ascent: each movable unit type in turn takes the letter that maximises the solver's objective (4-gram
/// log-likelihood of the stream minus the letter-frequency penalty, as in letters::solve), until no unit changes.
/// Without the penalty the 4-gram model alone prefers degenerate keys ("ererer..."; first staged run).
fn ascend(u: &[usize], key: &mut [usize], l: &[f64], p1: &[f64], movable: &[bool]) {
    let n = u.len();
    let mut pos = vec![Vec::new(); key.len()];
    for (i, &t) in u.iter().enumerate() { pos[t].push(i); }
    let aff: Vec<Vec<usize>> = pos.iter().map(|p| { let mut e: Vec<usize> = p.iter().flat_map(|&i| i..i + 4).filter(|&e| e >= 3 && e < n).collect(); e.sort_unstable(); e.dedup(); e }).collect();
    let mut p: Vec<usize> = u.iter().map(|&t| key[t]).collect();
    let at = |p: &[usize], e: usize| l[((p[e - 3] * K + p[e - 2]) * K + p[e - 1]) * K + p[e]];
    let nf = n as f64;
    let pen = |c: &[f64]| LAMBDA * nf * c.iter().zip(p1).filter(|(c, _)| **c > 0.0).map(|(c, q1)| { let q = c / nf; q * (q / q1).log2() }).sum::<f64>();
    let mut cnt = vec![0.0; K];
    for &x in &p { cnt[x] += 1.0; }
    let mut changed = true;
    while changed {
        changed = false;
        for t in 0..key.len() {
            if !movable[t] || pos[t].is_empty() { continue; }
            let (mut best, mut bc, f) = (f64::NEG_INFINITY, key[t], pos[t].len() as f64);
            cnt[key[t]] -= f;
            for c in 0..K {
                for &i in &pos[t] { p[i] = c; }
                cnt[c] += f;
                let s: f64 = aff[t].iter().map(|&e| at(&p, e)).sum::<f64>() - pen(&cnt);
                cnt[c] -= f;
                if s > best + 1e-12 { best = s; bc = c; }
            }
            for &i in &pos[t] { p[i] = bc; }
            cnt[bc] += f;
            if bc != key[t] { key[t] = bc; changed = true; }
        }
    }
}

/// from the train pages' word forms only: start+ending (2 letters) when both parts are productive, else one whole unit
fn mixture_rule(train: &Pages, suf: &[&str]) -> impl Fn(&str) -> Vec<String> {
    let types: Vec<String> = counter(train.iter().flatten()).into_iter().filter(|x| x.1 >= 2).map(|x| x.0.clone()).collect();
    let (mut pp, mut sp): (HashMap<String, HashSet<String>>, HashMap<String, HashSet<String>>) = (HashMap::new(), HashMap::new());
    for w in &types { let u = ps_units(w, suf); if u.len() == 2 { pp.entry(u[0].clone()).or_default().insert(u[1].clone()); sp.entry(u[1].clone()).or_default().insert(u[0].clone()); } }
    let suf: Vec<&'static str> = suffixes();
    move |w: &str| {
        let u = ps_units(w, &suf);
        let n = |m: &HashMap<String, HashSet<String>>, k: &String| m.get(k).map_or(0, |s| s.len());
        if u.len() == 2 && n(&pp, &u[0]) >= 4 && n(&sp, &u[1]) >= 4 { u } else { vec![format!("={w}")] }
    }
}

/// Round 43: from the true key with each unit type set to a random letter with probability f, run the local search
/// (no anneal) and a cool anneal (start temperature 1/20 of the usual); print training fit and the share of unit tokens
/// whose letter is the true one, before and after
fn basin_test(name: &str, tk: &[usize], u: &[usize], vi: &HashMap<String, usize>, train: &Pages, unit: UnitFn, lm: &Lm, iters: usize, r: &mut Rng) {
    let s = S { l: &lm.l, p1: &lm.p1, n: u.len(), lambda: LAMBDA };
    let agree = |k: &[usize]| u.iter().filter(|&&x| k[x] == tk[x]).count() as f64 / u.len() as f64;
    println!("{name:28}true key: train bits/char {:.3}", evaluate_f(tk, vi, train, unit, lm, r).h);
    for f in [0.1, 0.25, 0.5, 0.75, 1.0] {
        for rep in 0..3 {
            let mut k0 = tk.to_vec();
            for c in k0.iter_mut() { if r.unit() < f { *c = r.below(K); } }
            let (k1, _) = solve_from(u, &s, 0, 1, ILS, TSTART, Some(&k0), r);
            let (k2, _) = solve_from(u, &s, iters, 1, ILS, 20.0 * TSTART, Some(&k0), r);
            let (h1, h2) = (evaluate_f(&k1, vi, train, unit, lm, r).h, evaluate_f(&k2, vi, train, unit, lm, r).h);
            println!("{name:28}f {f:.2} rep {rep}: start: letters right {:4.0}% | local search: train {h1:.3}, right {:4.0}% | cool anneal: train {h2:.3}, right {:4.0}%",
                     100.0 * agree(&k0), 100.0 * agree(&k1), 100.0 * agree(&k2));
        }
    }
}

/// Round 45: Naibbe-style test ciphers with a new table set for each group of Voynich B pages (by $I section or $H
/// hand), cut into that group's own page lengths, and each group solved on its own: train = its even pages, test = its
/// odd pages. Groups under 3,000 words are skipped. Self-citation nonsense and Voynich B are cut into the same groups.
fn grouped(dt: &Data, gv: char, part: usize, nparts: usize, seed0: u64, restarts: usize, iters: usize, tstart: f64) {
    let mut groups: Vec<(char, Pages)> = Vec::new();
    for p in dt.pages.iter().filter(|p| p.v.get(&'L') == Some(&'B')) {
        let w = page_words(p);
        if w.is_empty() { continue; }
        let g = *p.v.get(&gv).unwrap_or(&'?');
        match groups.iter_mut().find(|x| x.0 == g) { Some(x) => x.1.push(w), None => groups.push((g, vec![w])) }
    }
    groups.retain(|g| g.1.iter().map(|p| p.len()).sum::<usize>() >= 3000);
    let size = |g: &Pages| g.iter().map(|p| p.len()).sum::<usize>();
    let cut = |words: &[String], g: &Pages| -> Pages { let mut it = words.iter().cloned(); g.iter().map(|p| it.by_ref().take(p.len()).collect()).collect() };
    let cipher = |plain: &[String], rng: &mut Rng| -> Vec<Pages> {
        let lt: Vec<char> = letters(plain).chars().collect();
        let mut i = 0;
        groups.iter().map(|(_, g)| { let (w, _, next) = naibbe_from(&lt, i, size(g), &dt.vb, true, rng); i = next; cut(&w, g) }).collect()
    };
    let mut rng = Rng(45);
    let (ita, lat) = (cipher(dt.ita2(), &mut rng), cipher(dt.lat2(), &mut rng));
    let sc = dt.nonsense_lines(&mut Rng(11)).concat();
    let mut k = 0;
    let nons: Vec<Pages> = groups.iter().map(|(_, g)| { let p = cut(&sc[k..], g); k += size(g); p }).collect();
    if part == 0 {
        println!("groups by ${gv}: {}", groups.iter().map(|(c, g)| format!("{c} = {} pages, {} words", g.len(), size(g))).collect::<Vec<_>>().join(" | "));
    }
    let mut jobs: Vec<(String, &Pages, &str)> = Vec::new();
    for (gi, (c, vbp)) in groups.iter().enumerate() {
        jobs.push((format!("KNOWN Italian ${gv}={c}"), &ita[gi], "Ita-70%"));
        jobs.push((format!("KNOWN Latin ${gv}={c}"), &lat[gi], "Lat-1st"));
        jobs.push((format!("NONSENSE self-cit ${gv}={c}"), &nons[gi], "Latin"));
        for lm in ["Latin", "Italian", "German"] { jobs.push((format!("VOYNICH B ${gv}={c}"), vbp, lm)); }
    }
    let suf = suffixes();
    for (j, (name, pg, lm_name)) in jobs.iter().enumerate() {
        if j % nparts != part { continue; }
        let lm = &dt.lms[lm_name];
        let mut r = Rng(seed0 + j as u64);
        let (train, test) = train_test(pg);
        let unit = mixture_rule(&train, &suf);
        let vi = vocab_f(&train, &unit);
        let u = encode_f(&train, &unit, &vi);
        let key = solve(&u, &S { l: &lm.l, p1: &lm.p1, n: u.len(), lambda: LAMBDA }, iters, restarts, ILS, tstart, &mut r).0;
        let (ev, tr) = (evaluate_f(&key, &vi, &test, &unit, lm, &mut r), evaluate_f(&key, &vi, &train, &unit, lm, &mut r));
        println!("{name:26}{lm_name:8} R{restarts} tstart {tstart} words {:5} unit types {:4} | train bits/char {:.2} | TEST bits/char {:.2}  word-order gain {:+.3}  dict hits/1000ch {:5.1} (x{:.2})",
                 size(pg), vi.len(), tr.h, ev.h, ev.gain_word, ev.dict_per_k, ev.dict_ratio);
        println!("{:26}test sample: {}", "", ev.sample.chars().take(150).collect::<String>());
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (part, nparts) = part_arg(a.get(2));
    let seed0: u64 = a.get(3).map_or(1000, |s| s.parse().unwrap());
    let restarts: usize = a.get(4).map_or(8, |s| s.parse().unwrap());
    let only: Option<Vec<usize>> = a.get(5).filter(|s| *s != "all").map(|s| s.split(',').map(|x| x.parse().unwrap()).collect());
    let staged = a.get(6).is_some_and(|x| x == "staged");
    // "truth": no solving; the known ciphers' true key (units the unit rule invents get their best letter given it)
    let truth_mode = a.get(6).is_some_and(|x| x == "truth");
    let basin = a.get(6).is_some_and(|x| x == "basin");
    let iters: usize = a.iter().find_map(|x| x.strip_prefix("iters=")).map_or(60000, |x| x.parse().unwrap());
    // Round 43: the anneal's start temperature is total log-likelihood / tstart; the basin test found the answer from
    // random keys only with a cooler start (tstart=1000) than the usual 50
    let tstart: f64 = a.iter().find_map(|x| x.strip_prefix("tstart=")).map_or(TSTART, |x| x.parse().unwrap());
    let dt = Data::load(&a[1]);
    // Round 45: "groups=I" (sections) or "groups=H" (hands): one table set per group of Voynich B pages
    if let Some(gv) = a.iter().find_map(|x| x.strip_prefix("groups=")).and_then(|x| x.chars().next()) {
        return grouped(&dt, gv, part, nparts, seed0, restarts, iters, tstart);
    }
    let mut rng = Rng(5);
    let (ci, ti) = naibbe_cipher(dt.ita2(), dt.n_tok, &dt.vb, &mut rng);
    let (cl, tl) = naibbe_cipher(dt.lat2(), dt.n_tok, &dt.vb, &mut rng);
    let (naib_ita, naib_lat) = (paginate(&ci), paginate(&cl));
    let mut grng = Rng(11);
    let neg_sc = paginate(&dt.nonsense_lines(&mut grng).concat()[..dt.n_tok]);
    let neg_gr = paginate(&grille_gen(&dt.blines.concat(), dt.n_tok, &mut grng));
    let mut jobs: Vec<(&str, &Pages, &str)> = vec![("KNOWN Italian Naibbe-style", &naib_ita, "Ita-70%"), ("KNOWN Latin Naibbe-style", &naib_lat, "Lat-1st"),
        ("NONSENSE self-citation", &neg_sc, "Italian"), ("NONSENSE grille", &neg_gr, "Italian")];
    for lm in ["Latin", "Italian", "German"] { jobs.push(("VOYNICH B", &dt.vb, lm)); }
    for lm in ["Latin", "Italian"] { jobs.push(("VOYNICH A", &dt.va, lm)); }
    jobs.push(("NONSENSE self-citation", &neg_sc, "Latin")); jobs.push(("NONSENSE grille", &neg_gr, "Latin"));
    let suf = suffixes();
    for (j, (name, pg, lm_name)) in jobs.iter().enumerate() {
        if j % nparts != part || only.as_ref().is_some_and(|o| !o.contains(&j)) { continue; }
        let lm = &dt.lms[lm_name];
        let mut r = Rng(seed0 + j as u64);
        let (train, test) = train_test(pg);
        let unit = mixture_rule(&train, &suf);
        let vi = vocab_f(&train, &unit);
        let u = encode_f(&train, &unit, &vi);
        let firsts: Vec<bool> = train.iter().flatten().map(|w| unit(w)[0].starts_with('=')).collect();
        let whole = firsts.iter().filter(|x| **x).count() as f64 / firsts.len() as f64;
        let key = if truth_mode || basin {
            let tm = if name.starts_with("KNOWN Italian") { &ti } else if name.starts_with("KNOWN Latin") { &tl } else { continue };
            let mut key = vec![0; vi.len()];
            let mut free = vec![false; vi.len()];
            for (k, &i) in &vi { match tm.get(k) { Some(&c) => key[i] = c, None => free[i] = true } }
            let nf = free.iter().filter(|x| **x).count();
            let share = u.iter().filter(|&&x| free[x]).count() as f64 / u.len() as f64;
            println!("{name:28}true key: {nf} of {} unit types ({:.0}% of unit tokens) are not in the cipher's tables", vi.len(), 100.0 * share);
            ascend(&u, &mut key, &lm.l, &lm.p1, &free);
            if basin { basin_test(name, &key, &u, &vi, &train, &unit, lm, iters, &mut r); continue; }
            key
        } else if staged {
            let mut is_eq = vec![false; vi.len()];
            for (k, &i) in &vi { is_eq[i] = k.starts_with('='); }
            let u1: Vec<usize> = u.iter().copied().filter(|&x| !is_eq[x]).collect();
            let mut key = solve(&u1, &S { l: &lm.l, p1: &lm.p1, n: u1.len(), lambda: LAMBDA }, iters, restarts, ILS, TSTART, &mut r).0;
            key.resize(vi.len(), 0);
            ascend(&u, &mut key, &lm.l, &lm.p1, &is_eq);
            ascend(&u, &mut key, &lm.l, &lm.p1, &vec![true; vi.len()]);
            key
        } else { solve(&u, &S { l: &lm.l, p1: &lm.p1, n: u.len(), lambda: LAMBDA }, iters, restarts, ILS, tstart, &mut r).0 };
        let ev = evaluate_f(&key, &vi, &test, &unit, lm, &mut r);
        let tr = evaluate_f(&key, &vi, &train, &unit, lm, &mut r);
        println!("{name:28}{lm_name:8} R{restarts} iters {iters} tstart {tstart} seed {seed0}{} unit types {:5} one-letter words {:.0}% | train bits/char {:.2} | TEST bits/char {:.2}  word-order gain {:+.3}  dict hits/1000ch {:5.1} (x{:.2})",
                 if truth_mode { " TRUE KEY" } else if staged { " staged" } else { "" }, vi.len(), 100.0 * whole, tr.h, ev.h, ev.gain_word, ev.dict_per_k, ev.dict_ratio);
        println!("{:28}test sample: {}", "", ev.sample.chars().take(150).collect::<String>());
    }
}
