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

[observed] `dev-accepted.cat` and `heldout-accepted.cat` omit the one file per
split the reference lexer refuses (listed in `corpus.mjs` and the manifest).
Benchmarks use them: any refusal makes the whole result the refusal list, so
`dev.cat` (with one refused file early on) times mostly the refusal path.

[observed] The helper crate has opt-in validation commands (not CI gates):

```sh
export RUSTFLAGS="-C target-cpu=native"
cargo test --manifest-path showcase/lexer/common/Cargo.toml --release -- --nocapture
cargo test --manifest-path showcase/lexer/common/Cargo.toml --release threshold_random_millions -- --ignored --nocapture
cargo test --manifest-path showcase/lexer/common/Cargo.toml --release corpus_aggregate -- --ignored --nocapture
```

[inferred] `corpus_aggregate` is a one-time phase-1 validation, not a tuning
loop. Do not use it to guide arm (b) or S1/S4 changes; the split exists to
reserve independent evaluation inputs. Phase 2 adds the shared projection, arm (a), and the drivers below.

[observed] Laser's `ref-check` walks ignored files rather than only tracked
files, and skips directories named `raw/` (frozen copies of inputs). The
corpus is written there because exact2's embedded LLP references belong to
exact2, not Laser.


## Phase 2 drivers

[observed] Build arm (a) and check all 32 goldens through the shared projection:

```sh
cargo build --release --manifest-path showcase/lexer/arm-a/Cargo.toml
cargo test --release --manifest-path showcase/lexer/arm-a/Cargo.toml -- --nocapture
cargo test --release --manifest-path showcase/lexer/common/Cargo.toml -- --nocapture
node --test showcase/lexer/bench/driver.test.mjs
```

[observed] Every arm's binary supports `--project FILE`, `--spans FILE`, and
`--bench FILE --iters N [--warmup W]`. Warmup defaults to 5; N must be
positive and W may be zero. The benchmark JSON has exactly the fields in the
phase-2 harness API, plus `batch` (calls per timed sample). `ns_median` averages the two middle
samples for even N; `ns_p90` is nearest-rank (ceil(0.9*N)). All buffer setup,
input validation, warmup, sample storage, sorting and output are outside the
measured batches. Calibration selects the first power-of-two batch reaching
200 µs, capped at 1,048,576 calls. Each sample's elapsed nanoseconds are divided
by `batch`; the input pointer and result are black-boxed on every call.
Loop/black-box overhead remains; clock overhead is amortized across the batch.
Source: `../common/src/harness.rs`.

[observed] `--spans` begins `ntok N nref R consumed B`, followed by numeric
`kind start end line col` or `ref id line col` records. On refusal it prints
`ntok 0` and only refusals: token-buffer contents are unspecified under the
contract. This avoids treating discarded tokens as arm differences.

```sh
node showcase/lexer/bench/same-spans.mjs /path/arm-a /path/arm-b /path/arm-c
node showcase/lexer/bench/same-spans.mjs /path/arm-a /path/arm-b --split heldout
node showcase/lexer/bench/compare-ladder.mjs /path/arm-a /path/ladder-rust
```

[observed] `same-spans.mjs` defaults to `raw/dev` beside the script; `--corpus
RAW_DIR` selects a copied corpus. Directory discovery visits held-out files only
with `--split heldout`. It compares each arm's stdout byte for byte and reports every differing
file and every failed arm, including both headers and the first differing token/refusal.
`compare-ladder.mjs` defaults to dev (optional third
argument: copied raw directory). It derives span codes and offsets from the
ladder binary's own JSONL and source bytes, compares all records/positions and
consumed counts, then compares `--project` with that JSONL byte for byte.
Both tools accept repeated `--input FILE`; explicit inputs replace directory
discovery, allowing the test fixtures and `dev-accepted.cat` to use the same checks.

[observed] The existing ladder manifest does not declare a standalone
workspace. Its unchanged source can be compiled for this comparison without
modifying it:

```sh
mkdir -p /tmp/lexer-ladder
rustc --edition=2021 -O -C target-cpu=native --crate-name exact_lexer --crate-type rlib ladder/02-lexer/rust/src/lib.rs --out-dir /tmp/lexer-ladder
rustc --edition=2021 -O -C target-cpu=native ladder/02-lexer/rust/src/main.rs --extern exact_lexer=/tmp/lexer-ladder/libexact_lexer.rlib -o /tmp/lexer-ladder/exact_lexer
```

[observed] The timing driver accepts binary and input paths independently of
this repository. Copy the script, compiled binaries and desired inputs to
the benchmark machine, then run for example:

```sh
node run.mjs /path/arm-a /path/arm-b --input /path/dev-accepted.cat --rounds 9 --iters 100 --warmup 5 --out results.jsonl
```

[observed] Repeat `--input FILE` for more inputs; `--arm BIN` is also accepted.
Every round visits every input and every arm, rotating arm order by the round
index. Before each invocation it records UTC time, `uptime` and OS load
averages (falling back to OS uptime if the command is absent). Harness rows
are written immediately both to stdout and `--out` (default:
`./bench-results.jsonl`); the summary table and progress go to stderr.
Driver-added JSON fields are `round` (1-based), `binary`, `input`,
`timestamp_utc`, `uptime`, and `load_avg`. Failed runs have those context
fields plus `error`; later runs still execute, and the driver exits nonzero.
`--unofficial` adds `official: false` to every row. Successful harness stderr is
retained as `audit_stderr` when nonempty, including arm-d's file/loaded-image check.

[observed] Summary rows group by binary and input. Time is the median of the
per-round `ns_median`; MB/s uses decimal megabytes of `bytes_consumed` per
second (`bytes_consumed * 1000 / ns`). `time/a` is time divided by arm (a)'s
time, so smaller is faster; it is `n/a` without a unique arm named `a` for
that input. Inconsistent consumed/token/refusal counts across rounds are
reported as failures. The driver reads only the explicitly named inputs.

[inferred] Smoke timings from the lane machine are unofficial. The
orchestrator's quiet benchmark machine supplies the performance evidence.

[observed] Rust builds for common, arm (a), and arm (c)'s drivers use
`export RUSTFLAGS="-C target-cpu=native"` for every Cargo command above;
release also uses Cargo's `-C opt-level=3` (arm (c) adds `-C debuginfo=1`).
Arm (c)'s measured C objects use
`clang -std=c11 -O0|-O3 -ffp-contract=off -mcpu=native -g -w
-fno-strict-aliasing -DLSR_COUNT_ALLOC -c`, with only optimization varying.
Source: `../arm-c/build.rs`. Arm (b)'s flags are coordinated by its owner.

## S3 arm (d), testing before the end-to-end proof

[observed] [`arm-d`](../arm-d/README.md) uses the real exported image by default
and the common harness/projection. Its compilation and literal equalities do not
finish the execution proof; all results here are testing, not a correctness claim.
Each process checks the complete linked and loaded extent before calling or timing it.
The shared timing driver accepts the `arm-d` name and rejects the stand-in fixture.

```sh
RUSTFLAGS="-C target-cpu=native" cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml
showcase/lexer/arm-d/target/release/arm-d --goldens ladder/02-lexer/fixtures
node showcase/lexer/bench/same-spans.mjs \
  showcase/lexer/arm-b/target/release/lexer_arm_b \
  showcase/lexer/arm-c/target/release/arm-c-O3 \
  showcase/lexer/arm-d/target/release/arm-d \
  --input showcase/lexer/bench/raw/dev-accepted.cat
node showcase/lexer/bench/run.mjs \
  showcase/lexer/arm-b/target/release/lexer_arm_b \
  showcase/lexer/arm-c/target/release/arm-c-O3 \
  showcase/lexer/arm-d/target/release/arm-d \
  --input showcase/lexer/bench/raw/dev-accepted.cat \
  --rounds 9 --iters 100 --warmup 5 --unofficial \
  --out showcase/lexer/bench/raw/session3-studio-b-unofficial.jsonl
```

[inferred] Session 3 uses only test fixtures and dev inputs. The held-out corpus
is sealed until S5 (orchestrator brief); do not run the earlier held-out example
during S3. Timings on shared Studio B are unofficial; official runs belong to the
orchestrator on quiet Studio A.
