# S4 recipe gate and deployment

[observed] Lane `sc-s4rgate` starts at `2026-10-26T02:59:07Z`, on
`3579a42e`. Hard deadline: `2026-10-26T04:59:07Z`. One agent;
no commits, index operations, frozen IR changes or full-closure fresh replay.

[observed] Governing context: foundation empty; current/Draft LLP 0002.003
§§11.5, 11.7, 11.8, `showcase/SEARCH.md`, `showcase/LOWERING.md`, and
`S4H-GATE-REPORT.md`. No LLP prose changes. S3 remains the default.

| Milestone | UTC (`date -u`) |
|---|---|
| Start | 2026-10-26T02:59:07Z |
| Audit building (initial extended build; root rechecked below) | 2026-10-26T03:03:46Z |
| Literals pinned (all eight kernel checked) | 2026-10-26T03:02:47Z |
| Audit local roots verified; receipt and checker | 2026-10-26T03:10:42Z |
| Arm (d) option span-equal | 2026-10-26T03:16:54Z |
| Timing | 2026-10-26T03:20:54Z |
| End / handoff | 2026-10-26T03:24:15Z |

[observed] Recipe export: 10,024 words / 40,096 bytes, 9,946 code words,
78 pool/padding words, SHA-256
`b742be3db0651fb600eb3388f7c99a142d9135f0294977ee420f8d94e2478b42`.
Every byte equals the pre-existing prototype
`/Users/ccheever/projects/laser-lanes/sc-s4recipe/showcase/lexer/arm-d/experiments/raw/recipe-atomic/compiler.bin`.
Pool offset 39,784, pool length 309; frame 25,904, alignment 16, entry zero.

[inferred] Integration decisions: extend the existing default S4 audit and
its exact pins; separate `s4recipe` export directory and receipt executable;
reuse R1's existing checked compilation bridge and the bounded replay guard.
Keep the source scanner and its narrow declaration-insertion allowance unchanged.

[observed] Exact full-closure command for the orchestrator after merge (not run):

```sh
(cd validator-s4homes && LEAN_NUM_THREADS=1 lake env leanchecker --fresh S4Homes.Axioms)
```

[observed] Evidence logs and bulk outputs are under
`showcase/lexer/arm-d/experiments/raw/s4rgate/` (ignored).

[observed] Extended audit passes: exact empty admission set, only the three
standard axioms, 30,655 reachable declarations without project overrides,
102 owned declarations without direct admissions/new axioms, exact homes and
recipe headline types, 16 whole-type literal pins, 2,416 Lean sources scanned after the local-root rebuild below.
`S4Homes/SourceAudit.lean` and `R1/Actual.lean` remain unchanged.

[observed] Integration retries: the first export shell redirection used a
wrong relative path and never launched Lake. The first export build found an
unqualified recipe namespace; fully qualifying the actual image fixed it.
The first native receipt correctly rejected its cached `repositoryRoot` from
`sc-s4recipe` (the initial scan counted 2,411 sources there). Only the two path-capturing source-audit `.trace` files were
invalidated to rebuild their objects in this worktree; no Lean source or
allowance changed, no tree was cleaned. Python's default bytecode-cache path
was sandbox-denied; explicit raw-directory bytecode compilation passed.
`ps` is sandbox-denied; bounded replay uses its existing PID-specific libproc
memory/time guard.

[observed] Local recipe receipt passes all five bounded kernel replays;
maximum reported peak RSS 1,859,747,840 bytes. Its 2,423 hashes cover
22 frozen-IR, 1,479 validator and 915 S4 Lean sources, six package configuration
files and the recipe words file. Independent recipe checking passes.
Direct execution of the already-built receipt rejects an added recipe source,
an edited recipe literal source and a deleted recipe source before replay.
Every temporary file was restored and all 2,423 hashes rechecked afterward.

[observed] A negative probe overlapped the initial homes-receipt rebuild,
so its compiled-input guard correctly rejected the transient source snapshot.
After restoration, only that receipt module's build trace was invalidated and
the homes receipt rebuilt serially. An early independent homes check correctly
reported its old receipt stale; the final checks below supersede it.

[observed] `python3 -I showcase/lexer/arm-d/test_check_literal.py` passes
51/51 tests in 57.761 s. The original S3 class separately passes 15/15
in 15.890 s. Cases include every code/pool/padding boundary, every metadata
field, generated-file skeleton and namespace decoys, receipt schema and all
receipt inputs, recipe source additions/deletions/edits, and pairwise
S3/homes/recipe export and receipt substitution.

[observed] Recipe file/loaded equality covers 40,096 bytes; timed executable
SHA-256 is
`35c6b4f62bc0817b0c808644a242d232d68567627d0f71c0496ebf0f2158e924`.
It passes all 32 projected goldens. Homes file equality covers 46,168 bytes;
its executable SHA-256 is
`43b7b1db023426d5f514bcc4e574f03d7a1d84be23653ddfacd5c480dc527091`.
Every comparison and timing below uses exact copies of the new release binaries.

[inferred] Measurement choices beyond the brief: use both the accepted dev
concatenation and `input.exact`, matching the homes gate; nine rotated rounds,
50 timed samples per process and five warmups per session; reverse the five-arm
initial order in session two. Report the median of round medians and the
relative median absolute deviation of paired recipe/homes ratios.

[observed] Span equality: all five freshly built arms (b, c -O3, S3 d, homes d,
recipe d) agree on all 310 dev files, the accepted concatenation, `input.exact`
and the 32 goldens. All 160 golden JSONL projections equal their expected
files. No held-out corpus input was read or executed. Native `s4recipe-export`
reproduces the pinned literal/export byte for byte; both S4 receipts remain
current. S3's unchanged image passes its complete 71,140-byte file/loaded check;
its timed executable SHA-256 is
`aff2c839edf0c49d4d3ed75aed159fb553d0251fc9c7228b415727c6ef60a216`.

## Unofficial Studio B timing

[observed] Two sessions, nine rotated rounds each, 50 samples per arm/input
per round, five warmups, `bench/run.mjs --unofficial`. Session two reverses the
initial arm order. Each session passes 90/90 runs (180/180 total); every row
has `official:false`, complete input consumption, zero refusals, matching
observations and the correct image/executable digests. No other lane work ran
during these sessions. Controls use arm (b)'s default features and arm (c)'s
ordinary C -O3 path; all Rust release builds use `-C target-cpu=native`.

[observed] Median of round medians in milliseconds; ratios divide recipe
elapsed time by the indicated arm's elapsed time.

| Session | Input / bytes consumed | b | c -O3 | S3 d | homes d | recipe d | recipe/homes | recipe/S3 | recipe/b | recipe/c |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | dev-accepted.cat / 1,451,061 | 1.493 | 2.905 | 32.175 | 24.667 | 19.495 | 0.7903 | 0.6059 | 13.06 | 6.71 |
| 2 | dev-accepted.cat / 1,451,061 | 1.489 | 2.896 | 32.158 | 24.656 | 19.524 | 0.7919 | 0.6071 | 13.11 | 6.74 |
| 1 | input.exact / 330,800 | 0.407 | 0.766 | 12.689 | 8.561 | 6.915 | 0.8077 | 0.5449 | 16.99 | 9.03 |
| 2 | input.exact / 330,800 | 0.407 | 0.779 | 12.677 | 8.561 | 6.909 | 0.8070 | 0.5450 | 16.98 | 8.87 |

[observed] Tokens: 259,741 / 113,601 respectively. Paired per-round median
recipe/homes ratios are 0.7924 / 0.7906 for dev and 0.8079 / 0.8063 for
`input.exact`; relative median absolute deviations are 0.261% / 0.207%
and 0.074% / 0.124%. Twice that dispersion stays below SEARCH's 3% floor;
the roughly 21% / 19% elapsed-time reductions exceed it in both sessions.
This is unofficial evidence on the shared Studio B; arm (c) parity remains unmet.

[observed] Session one runs from 03:18:18.981Z through 03:19:16.315Z,
load-one range 11.139–12.037; session two from 03:19:40.629Z through
03:20:38.059Z, range 11.291–14.423. JSONL SHA-256:

- Session 1: `892974426f8f7327c493210e0c09e479f50dffc791f14ed9af7478fa3ff38ac4`.
- Session 2: `9bb1e779527c4814abafd147daa336da1df100532549a203449e1d981198806f`.

[observed] Input hashes: accepted concatenation
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`;
`input.exact`
`a3bbeec7dc71d938ad33dab925435cc58f785088b0e494b48e49229c6a5d3465`.
Raw evidence retains the JSONL, logs, binaries, executable/input hashes and
`timing-summary.json`. The driver's binary paths distinguish the three d images;
their common harness label remains `arm-d`.

## Files and decisions

[observed] Created five Lean modules under `validator-s4homes/S4Homes/Recipe/`:
`DeployedImage.lean`, `DeployExport.lean`, `Literal.lean`,
`MetadataLiteral.lean`, `LiteralReceipt.lean`; three files under
`showcase/lexer/arm-d/image/s4recipe/`: `lexer-image.json`,
`lexer-image.words`, `literal-receipt.json`; and this report.

[observed] Changed S4's `Axioms.lean`, `LiteralPins.lean`,
`StatementPins.lean`, `KernelReplay.lean`, `lakefile.toml`; arm-d's
`build.rs`, `check_literal.py`, `test_check_literal.py`, `README.md`;
and the homes receipt's source/configuration hashes. No S3 source, export or
receipt, homes image/literal or semantic proof, frozen IR, LLP prose, or
source-audit allowance changed. All 915 S4 Lean files are below 1,500 lines
(maximum 742; maximum new module 647).

[inferred] Decisions beyond those dictated by the brief: extend the shared
default S4 audit rather than add a sibling; factor its literal pin builder over
an explicit namespace and source directory, retaining structural Expr equality;
use a separate recipe receipt format (`laser-s4recipe-literal-receipt-v1`),
executable and image directory; add a small public-image/snapshot equality
module for literal reduction; independently pin the prototype digest in Python;
include that equality module in the recipe's five bounded replays. Preserve
S3's paired path overrides, the original homes receipt behavior, and both
existing canonical images. Measurement choices are recorded above. Invalidating
only path-capturing build traces was a local warm-cache repair, not a source
change or a clean build.

## Verification commands and results

[observed] Commands below run from the repository root unless a package is
shown. Every Lake/Lean process and bounded replay ran serially and in the
foreground. No full-closure fresh replay ran. The first attempts and their
corrections are recorded above; the table gives the final results.

| Command | Final result |
|---|---|
| `(cd validator-s4homes && LEAN_NUM_THREADS=1 lake build S4Homes.Recipe.DeployExport)` | Pass, 5,035 jobs; actual-image equality uses only the standard three axioms. |
| `(cd validator-s4homes && LEAN_NUM_THREADS=1 lake env lean --run S4Homes/Recipe/DeployExport.lean)` | Pass; 10,024 words / 40,096 bytes; complete prototype equality checked independently. |
| `(cd validator-s4homes && LEAN_NUM_THREADS=1 lake build S4Homes.Axioms)` | Pass, 5,043 jobs; 16 whole-type literal pins, two exact headline pins, zero admissions; local-root receipt build/final default build verify 2,416 sources. |
| `(cd validator-s4homes && LEAN_NUM_THREADS=1 lake exe s4recipe-receipt)` | Pass, all five bounded replays; 2,423 hashes. |
| `(cd validator-s4homes && LEAN_NUM_THREADS=1 lake exe s4homes-receipt)` | Pass after restored-source rebuild; all four original bounded replays; 2,423 hashes. |
| `python3 -I showcase/lexer/arm-d/check_literal.py` | Pass; original S3: 17,785 words, 71,140 bytes, unchanged SHA. |
| `python3 -I showcase/lexer/arm-d/check_literal.py --image s4homes` | Pass; homes: 11,542 words, 46,168 bytes, unchanged SHA. |
| `python3 -I showcase/lexer/arm-d/check_literal.py --image s4recipe` | Pass; recipe: 10,024 words, 40,096 bytes, prototype SHA. |
| `python3 -I showcase/lexer/arm-d/test_check_literal.py LiteralCheckTests` | 15/15 pass (15.890 s). |
| `python3 -I showcase/lexer/arm-d/test_check_literal.py` | 51/51 pass (57.761 s). |
| `RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/arm-b/Cargo.toml` | Pass; default features. Binary name is `lexer_arm_b`, copied as `arm-b` in evidence. |
| `LASER_CLI=/Users/ccheever/projects/laser/target/debug/laser RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/arm-c/Cargo.toml` | Pass; generated C -O3 control `arm-c-O3`, copied as `arm-c`. |
| `RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml` | Pass; S3's original receipt, kernel replays and independent checker. |
| `ARM_D_IMAGE=s4homes RUSTFLAGS='-C target-cpu=native' CARGO_TARGET_DIR=showcase/lexer/arm-d/target/s4homes cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml` | Pass; original homes gates retained, extended default audit passes. |
| `ARM_D_IMAGE=s4recipe RUSTFLAGS='-C target-cpu=native' CARGO_TARGET_DIR=showcase/lexer/arm-d/target/s4recipe cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml` | Pass; recipe receipt/replays and independent check run by build hook. |
| `RUSTFLAGS='-C target-cpu=native' cargo test --release --manifest-path showcase/lexer/arm-d/Cargo.toml -- --skip deployed_exports_match_lean_theorem_literals` | 15/15 Rust tests pass; Python suite run separately (51/51). |
| `ARM_D_IMAGE=s4recipe RUSTFLAGS='-C target-cpu=native' CARGO_TARGET_DIR=showcase/lexer/arm-d/target/s4recipe cargo test --release --manifest-path showcase/lexer/arm-d/Cargo.toml -- --skip deployed_exports_match_lean_theorem_literals` | Same 15/15 Rust tests pass with the recipe selected. |
| `(cd validator-s4homes && LEAN_NUM_THREADS=1 lake exe s4recipe-export)` | Pass; native exporter reproduces the literal/exports and both S4 receipts stay current. |
| `python3 showcase/lexer/arm-d/experiments/raw/s4rgate/receipt-negative.py` | Addition/edit/deletion rejected before replay; all changes restored and all hashes checked. |
| `(cd validator && LEAN_NUM_THREADS=1 lake build)` | Pass, 4,394 jobs; S3 zero admissions, 26,632 reachable declarations, 127 owned declarations, 1,501 sources. |
| `(cd validator-s4homes && LEAN_NUM_THREADS=1 lake build)` | Pass, 5,043 jobs; S4 zero admissions, 30,655 reachable declarations, 102 owned declarations, 2,416 sources. |
| `rustfmt --edition 2021 --config skip_children=true --check showcase/lexer/arm-d/build.rs` | Pass. |
| `git diff --check` plus protected-source `git diff --exit-code` | Pass; exact protected paths and additional checks are in `final-checks.py` below. |
| `python3 showcase/lexer/arm-d/experiments/raw/s4rgate/final-checks.py` | Pass; all three receipt source sets/hashes current (1,505 / 2,423 / 2,423), prototype equality, all line caps, new-file whitespace/EOF, protected trees, unchanged five executable digests. |
| `npm run check` | Pass; 22/22 cap regressions, issues pass, 127 LLP documents / 3,061 refs / 5,213 files, zero errors, 4.70 s. |

[observed] Python bytecode compilation passes with explicit output files in
`raw/s4rgate/`. The initial new-file check incorrectly required a final newline
on the exporter's byte-identical JSON file; the corrected check preserves that
existing EOF format and checks source EOFs. Initial control-copy attempts used
wrong binary basenames; Cargo metadata supplied the names listed above.
New files remain untracked because the lane forbids index operations; the
orchestrator must rerun the repository check after staging them.

[observed] Exact deployment, differential and timing commands:

```sh
showcase/lexer/arm-d/target/s4recipe/release/arm-d-image check showcase/lexer/arm-d/image/s4recipe/lexer-image.json showcase/lexer/arm-d/image/s4recipe/lexer-image.words showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s4recipe
showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s4recipe --image-info
showcase/lexer/arm-d/target/s4homes/release/arm-d-image check showcase/lexer/arm-d/image/s4homes/lexer-image.json showcase/lexer/arm-d/image/s4homes/lexer-image.words showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s4homes
showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s4homes --image-info
showcase/lexer/arm-d/target/release/arm-d-image check showcase/lexer/arm-d/image/lexer-image.json showcase/lexer/arm-d/image/lexer-image.words showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s3
showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s3 --image-info
node showcase/lexer/bench/same-spans.mjs showcase/lexer/arm-d/experiments/raw/s4rgate/bins/arm-b showcase/lexer/arm-d/experiments/raw/s4rgate/bins/arm-c showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s3 showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s4homes showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s4recipe
showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s4recipe --goldens ladder/02-lexer/fixtures
python3 showcase/lexer/arm-d/experiments/raw/s4rgate/goldens.py
node showcase/lexer/bench/same-spans.mjs showcase/lexer/arm-d/experiments/raw/s4rgate/bins/arm-b showcase/lexer/arm-d/experiments/raw/s4rgate/bins/arm-c showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s3 showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s4homes showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s4recipe --input showcase/lexer/bench/raw/dev-accepted.cat --input ladder/02-lexer/bench/input.exact
node showcase/lexer/bench/run.mjs showcase/lexer/arm-d/experiments/raw/s4rgate/bins/arm-b showcase/lexer/arm-d/experiments/raw/s4rgate/bins/arm-c showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s3 showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s4homes showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s4recipe --input showcase/lexer/bench/raw/dev-accepted.cat --input ladder/02-lexer/bench/input.exact --rounds 9 --iters 50 --warmup 5 --unofficial --out showcase/lexer/arm-d/experiments/raw/s4rgate/session-1.jsonl
node showcase/lexer/bench/run.mjs showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s4recipe showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s4homes showcase/lexer/arm-d/experiments/raw/s4rgate/bins/s3 showcase/lexer/arm-d/experiments/raw/s4rgate/bins/arm-c showcase/lexer/arm-d/experiments/raw/s4rgate/bins/arm-b --input showcase/lexer/bench/raw/dev-accepted.cat --input ladder/02-lexer/bench/input.exact --rounds 9 --iters 50 --warmup 5 --unofficial --out showcase/lexer/arm-d/experiments/raw/s4rgate/session-2.jsonl
python3 showcase/lexer/arm-d/experiments/raw/s4rgate/summarize.py
```

[observed] Deployment results: complete file and loaded extents equal for all
three d images. Differential results: 310 dev files / five arms, 32 golden
span files / five arms, 160 projections, two timing inputs / five arms;
zero differences or execution failures. Timing/summary: 180/180 valid runs,
consistent observations and digests, no failures.

[observed] Done: all five requested integration items. No required lane work
remains open. The orchestrator retains staging/commit, the full-closure fresh
replay after merge, and official quiet Studio A measurements. No LLP prose
was written. No one-hour checkpoint or two-hour deadline was reached.

[observed] Final handoff: `npm run check` passes again (4.52 s), followed by
all three exact receipt/hash/source-set checks, full prototype equality,
protected-tree checks, source caps, new-file whitespace checks, unchanged
executable digests and `rustfmt --check`. The S3 receipt has 1,505 current
hashes; both S4 receipts have 2,423. New files remain untracked and unstaged.
End UTC (`date -u`): `2026-10-26T03:24:15Z`, 25 minutes 8 seconds after start.
