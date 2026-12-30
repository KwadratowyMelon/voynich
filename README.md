# Solving the Voynich Manuscript with Claude

The Voynich manuscript is a 600-year-old book in a script nobody can read. I'm trying to work out what it is together with Claude, an AI, and I post the progress as short videos on [YouTube](https://www.youtube.com/@voynich67), [TikTok](https://www.tiktok.com/@voynich67), [Instagram](https://www.instagram.com/voynich_67/) and [X](https://x.com/voynich_67). Everything we've tested is in this repo, including the parts that didn't work.

You can join in, and you don't need to code.

## How to take part

- **You have an idea what it is.** [Submit a theory](../../issues/new?template=theory.yml). It's a short form.
- **You think you can read some of it.** Same form. Send the whole key, so we can run it ourselves.
- **You found a mistake.** [Open an issue](../../issues/new/choose) and say which round it's in.
- **You know a good old text.** We need medieval Italian and German to compare against: free to share, ideally about plants or medicine.
- **You can code.** Pick something from [Still open](#still-open) or [TODO.md](TODO.md) and send a pull request.

I can't promise to test everything. Ideas we can actually test go first, and some will end up in a video. We'll only name you there if you want us to.

## The two rules

A codebreaker always gives you some answer, even when there's nothing there. We asked ours to read pure gibberish as German, and it found more real German words in that than in the Voynich. So every method has to:

1. **Crack a code we already know the answer to,** before it touches the manuscript.
2. **Run on gibberish too,** so we know what "nothing" looks like.

To count as solved, a reading also needs all of these:

- one key, fixed in advance;
- it works on pages you didn't use to find it;
- what comes out is grammatical text in one real language;
- no free choices on the way, like anagrams or a different language for each word.

## Where we are

58 rounds of tests so far (December 2026).

- **It isn't random.** The words follow strict rules, and how a word looks depends on where it sits in the line.
- **It isn't Latin, Italian or German with the letters swapped.** The text is far too predictable for that.
- **No cipher we could test fits.** We made about ten kinds of test cipher from real texts, cracked them, then ran the same attack on the manuscript, in up to nine languages. It came out like gibberish every time.
- **It could still be meaningless.** A program that writes nonsense gets close to everything we can measure.

So we don't know yet whether there's a message in it. When we say something is ruled out, we mean as far as these tests can see. Every round is written up in [VERDICT.md](VERDICT.md). Claude ran the tests and wrote that file, so "I" in there is Claude.

## Still open

- **A new cipher table on every page.** There's too little text per table for our tests.
- **Decoy words.** If half or more of the words are fakes, our codebreaker can't reliably crack even our own test cipher. Up to 40% fakes is ruled out.
- **Big codebooks,** beyond the 1,000 most common words.
- **Other languages and dialects,** including medieval Italian and German.
- **Nonsense on purpose.** Nobody can prove that from the text alone, but a better nonsense machine would still tell us something.

## Run it yourself

You need [Rust](https://rustup.rs); the code uses no other libraries. On Windows, say yes if the installer offers Microsoft's C++ build tools, and use PowerShell, because Git Bash picks the wrong linker.

The programs read their texts from the `data` folder. Most rounds need these four, and they're already in there:

| file | what it is |
|---|---|
| [ZL3b-n.txt](https://www.voynich.nu/data/ZL3b-n.txt) | the manuscript, typed out (Zandbergen-Landini transliteration) |
| [pg218.txt](https://www.gutenberg.org/ebooks/218) | Latin: Caesar, *De Bello Gallico* |
| [pg1012.txt](https://www.gutenberg.org/ebooks/1012) | Italian: Dante, *La Divina Commedia* |
| [pg2229.txt](https://www.gutenberg.org/ebooks/2229) | German: Goethe, *Faust* |

Round 1, the manuscript's fingerprint:

```
cd analysis
cargo run --release --manifest-path ../rust/solver/Cargo.toml --bin vms -- ../data
```

You should get the numbers in `analysis/results/vms_rust_out.txt`.

To see rule 1 at work, let the codebreaker crack a code we made from Caesar. It takes well under a minute on a laptop:

```
cargo run --release --manifest-path ../rust/solver/Cargo.toml --bin decipher -- ../data 0/30
```

The test sample it prints starts with *acclivitate collis nascebatur*, which is Caesar with the spaces taken out. Now change `0/30` to `12/30`, and it tries the same attack on the manuscript.

The command for every other round is at the end of [VERDICT.md](VERDICT.md). If a round asks for `B_lines.txt`, run `ab_lines` the same way as `vms` first; it writes that file. The rounds in other languages need more texts, which VERDICT.md lists.

## What's in here

| where | what |
|---|---|
| [VERDICT.md](VERDICT.md) | every round: what we tested and what came out |
| [TODO.md](TODO.md) | what's done and what's left |
| `rust/solver`, `rust/junction` | the programs |
| `data` | the texts they read |
| `analysis/results` | the raw output of every run |
| `analysis/python_legacy` | the first versions, in Python, no longer used |

## Credits

- **The manuscript** is MS 408 at the [Beinecke Rare Book and Manuscript Library, Yale University](https://collections.library.yale.edu/catalog/2002046).
- **The transliteration** is by René Zandbergen and Gabriel Landini, from [voynich.nu](https://www.voynich.nu) (CC0).
- **Work we build on.** Prescott Currier found the manuscript's two "dialects" and saw that its lines behave as units. William Bennett measured how predictable the text is. Jorge Stolfi mapped how its words are built, and Lisa Fagin Davis told its scribes apart. Gordon Rugg, and Torsten Timm with Andreas Schinner, showed how nonsense could look like this. Michael Greshko made the Naibbe cipher, which one of our test ciphers follows.
- **Caesar, Dante and Goethe** come from [Project Gutenberg](https://www.gutenberg.org).
- **Medieval comparison texts.** [CREMMA Medieval LAT](https://github.com/HTR-United/CREMMA-Medieval-LAT) and [CATMuS Medieval](https://huggingface.co/datasets/CATMuS/medieval), both CC BY 4.0, plus Thomas Gloning's Latin cookery texts and Marco Ponzi's herbal transcription. Those last two aren't ours to pass on, so they're not in here.

## Licence

Our code, notes and results are under the [MIT licence](LICENSE): use them however you like, just keep the credit. The files in `data` have their own terms. The transliteration is CC0, and each Project Gutenberg text has its licence at the end of the file.

This is a hobby project. It isn't connected to Anthropic or Yale.
