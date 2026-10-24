# Pinned lexer corpus

[confirmed] ccheever, 2026-10-24: **held-out files are never used while tuning
arm (b) or during S1/S4 search.** Phase 1 reports only the fresh Rust arm's
aggregate accepted/refused file counts for held-out, with no per-file results
or held-out refusal ids.

[observed] [`corpus.mjs`](corpus.mjs) pins exact2 commit
`82556569ec314649609cb093cfba68e086e3c852`. Run:

```sh
node showcase/lexer/bench/corpus.mjs [exact2-path]
```

[observed] Path selection is argument, then `EXACT2`, then
`~/projects/exact2`. The script lists the pinned commit's tracked `.contract`
paths and reads every blob with `git show COMMIT:path`, independent of the
working tree. It sorts by SHA-256 of the UTF-8 path (ascending hex, path bytes
as tie-breaker): positions 0, 2, … are `dev`; 1, 3, … are `heldout`.

[observed] Generated `raw/` (the corpus) is ignored. Names use the global sorted index
(zero-based, at least four digits) and replace `/` with `__`. `dev.cat` and
`heldout.cat` concatenate their files in that order, appending LF to every
file which lacks it (including an empty file). `manifest.json` records the
commit, file counts, original byte totals, concatenated byte totals, and each
path's content SHA-256, split, byte length and generated filename. It contains
no timestamp or machine path; repeating the run produces identical bytes.

[observed] The helper crate has opt-in validation commands (not CI gates):

```sh
cargo test --manifest-path showcase/lexer/common/Cargo.toml --release -- --nocapture
cargo test --manifest-path showcase/lexer/common/Cargo.toml --release threshold_random_millions -- --ignored --nocapture
cargo test --manifest-path showcase/lexer/common/Cargo.toml --release corpus_aggregate -- --ignored --nocapture
```

[inferred] `corpus_aggregate` is a one-time phase-1 validation, not a tuning
loop. Do not use it to guide arm (b) or S1/S4 changes; the split exists to
reserve independent evaluation inputs. No benchmark driver or projection is
implemented in this phase.

[observed] Laser's `ref-check` walks ignored files rather than only tracked
files, and skips directories named `raw/` (frozen copies of inputs). The
corpus is written there because exact2's embedded LLP references belong to
exact2, not Laser.
