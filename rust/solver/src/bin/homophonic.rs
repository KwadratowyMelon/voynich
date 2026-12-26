//! Can the solver break the homophonic two-letter cipher reliably with more restarts? (TODO: Latin broke 1 time in 2
//! in Round 4b; Occitan, Greek, Hebrew and Arabic failed in Round 23.) Per language: the Round 23 homophonic control
//! (plaintext = second half, letter model = first half), solved with R restarts and several seeds. Also printed: the
//! true plaintext's bits per letter under the same model. If the found key scores worse than the truth on the train
//! pages, the search failed (more restarts can help); if better, the model cannot tell the truth apart.
//! With "voynich" as a sixth argument it runs Voynich B under the same unit rule and settings instead, against the
//! model of the whole text (the fair comparison: pick the run with the lowest TRAIN score, as for the controls).
//! With "plain" as the sixth argument the control is the plain (one form per letter pair) two-letter cipher instead.
//! Usage: homophonic <data_dir> <k/n> <lang,...> <restarts,...> <seeds> [voynich|plain] [tstart=50]   (tstart: Round 44)
use solver::{dec::*, setup::*, *};

fn main() {
    let mut a: Vec<String> = std::env::args().collect();
    tstart_arg(&mut a); // Round 44
    let (part, nparts) = part_arg(a.get(2));
    let dt = Data::load(&a[1]);
    let restarts: Vec<usize> = a[4].split(',').map(|x| x.parse().unwrap()).collect();
    let seeds: u64 = a[5].parse().unwrap();
    let voy = a.get(6).is_some_and(|x| x == "voynich");
    let hom = !a.get(6).is_some_and(|x| x == "plain");
    let mut i = 0;
    for l in a[3].split(',') {
        let w = match l { "latin" => dt.lat.clone(), "italian" => dt.ita.clone(), "german" => dt.ger.clone(), _ => gutenberg_words(&format!("{}/{l}_all.txt", a[1])) };
        let (plain, first) = (&w[w.len() / 2..], lm_entry(&w[..w.len() / 2]));
        let pages = paginate(&verbose2(plain, dt.n_tok, hom, &mut Rng(5)));
        // the plaintext letters the cipher words carry, train pages only (2 letters per cipher word)
        let n_train: usize = train_test(&pages).0.iter().map(|p| p.len()).sum();
        let truth: Vec<usize> = letters(plain).bytes().map(|b| (b - b'a') as usize).collect();
        let train_truth: Vec<usize> = pages.iter().enumerate().flat_map(|(pi, pg)| {
            let start = 2 * pages[..pi].iter().map(|p| p.len()).sum::<usize>();
            if pi % 2 == 0 { truth[start..start + 2 * pg.len()].to_vec() } else { vec![] }
        }).collect();
        assert_eq!(train_truth.len(), 2 * n_train);
        if voy {
            let full = lm_entry(&w);
            for &r in &restarts { for s in 0..seeds {
                if i % nparts == part { run(&format!("VOYNICH B R{r} s{s}"), &dt.vb, l, &full, Model::PrefixSuffix, 60000, r, &mut Rng(1000 + 97 * s + r as u64)); }
                i += 1;
            } }
            continue;
        }
        for &r in &restarts {
            for s in 0..seeds {
                if i % nparts == part {
                    let name = format!("{l} {} R{r} s{s}", if hom { "homophonic" } else { "plain" });
                    let run_ = run(&name, &pages, l, &first, Model::PrefixSuffix, 60000, r, &mut Rng(1000 + 97 * s + r as u64));
                    println!("{:28}true plaintext under the same model: train H {:.2}  (found key's TEST gain {:+.3})", "", bits_per_char(&train_truth, &first.l), run_.ev.gain_word);
                }
                i += 1;
            }
        }
    }
}
