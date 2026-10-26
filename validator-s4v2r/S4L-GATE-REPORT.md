# V2 and V2-lite conditional deployment gate

[observed] Lane `sc-s4lgate`, base `7319bc02`, starts at
`2026-10-26T09:19:42Z`. One agent, no staging or commit. The assigned
2h15 proof cutoff is `11:34:42Z`; deadline is `11:49:42Z`.

[observed] Governing context: empty foundation; current/Draft LLP 0002.003
§§3.1, 3.3, 3.4, 11.5, 11.7, 11.8; `showcase/SEARCH.md`, `LOWERING.md`,
arm-d's README, `S4R-GATE-REPORT.md`, `V2R-NOTES.md` and shape's current
SPLIT/FACTS/report. `llp-orient` and `style` were read. S3 remains the default.
No frozen IR, S3 source, homes source, shape semantic module, lite assembly,
LLP prose, or source-scanner allowance in an existing package was edited.

[observed] Both deployment options are ready, but **neither semantic headline
is unconditional**. The exact pins currently check:

```lean
S4V2R.V2.lexer_shape_recipe_refines_of_rows :
  S4Shape.V2.SemanticRows → Refines lexerS3 S4V2R.V2.shapeRecipeImage.toArtifact

S4V2R.Lite.lexer_lite_recipe_refines_of_rows :
  ∀ (_ : S4Shape.Callee.Lite.ScanRows)
    (R : S4Shape.Callee.RootRelated S4V2R.Lite.program LaserFragment.fn_935),
    S4Shape.Callee.Lite.RootRows R →
    Refines lexerS3 S4V2R.Lite.liteRecipeImage.toArtifact
```

[inferred] Integration is one line per headline: replace its tuple in
`S4V2R/StatementPins.lean` with `(unconditionalTheoremName, shapeConclusion)`
or `(unconditionalTheoremName, liteConclusion)`. The canonical conclusion is
built from fixed constants, with structural expression equality. The literal
pins similarly construct numeric expressions explicitly, without elaborating
an imported numeral instance. No new admission, axiom or native proof evaluator
was added. Restored regression environments are the existing audit pattern.

## Images and deployment evidence

[observed] `V2/DeployExport.lean` and `Lite/DeployExport.lean` export the actual
compile-match images, check the existing checked snapshots and preserve all
pre-existing literal/deployed-image proofs. Both serializers independently
consume the image; full persisted equality is checked by the Lean exporter.
The Python checker separately parses each complete literal module skeleton.

| Selection | Words | Code words | Bytes | Complete LE-word SHA-256 |
|---|---:|---:|---:|---|
| `s4v2` | 8,324 | 8,246 | 33,296 | `f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf` |
| `s4lite` | 9,723 | 9,645 | 38,892 | `027b3c9eca126162507c393cca3c3a2643a0320f2031a2336242ede4be08b41c` |

[observed] Entry offset zero, frame 25,904 bytes, alignment 16. Threshold pool
length 309, at byte 32,984 / 38,580 respectively, followed by three padding
bytes. No new pool. Independent check, complete linked extent, complete loaded
extent and exact called address all agree. Timed executable SHA-256:

- V2: `7a310b977e4dfd05518b19a366989f54c3f3d8f67b4e8da18b7b81be185c5753`.
- V2-lite: `b12c2fcda4bb5b74dd4fd275a9663f1cad6e5784296071b252c1943059645fd7`.

[observed] The six-arm comparison (b, c -O3, frozen S3 d, recipe d, V2 d,
V2-lite d) passes all 310 dev files, the accepted concatenation, `input.exact`
and 32 golden inputs: zero differing files and zero execution failures. All
192 byte-for-byte golden JSONL projections agree. Each new d image also passes
its supported `--goldens` command, 32/32. No held-out corpus was discovered,
read or run; the nine withheld test goldens are part of the requested 32.
Sources: ignored `raw/s4lgate/verification.json`, `verify-*.{stdout,stderr}`,
`golden-verification.json` and the two image audit logs.

## Audit and receipts

[observed] The extended `S4V2R.Axioms` gate passes exact equality with an empty
admission set, only `propext`, `Classical.choice`, `Quot.sound`, both complete
conditional headline types, 16 whole-type literal pins, 30,297 reachable
declarations without project implementation overrides, and 102 owned
declarations without direct admissions or added axioms. Its source scanner
covers six imported local source roots and checks all four lakefiles and
running kernel options. Current source/hash counts and final builds are in
the final verification ledger below.

[inferred] The new scanner delegates unchanged base/homes rules to their
existing scanners. For the new roots it reuses the same conservative scanner,
adding only exact allowances for the existing shape/V2R `-M 30000` settings
(two / one occurrences) and lite bounded validation's `Elab.async false`
scheduling scope. Existing homes bridge and restored audit-probe allowances
retain their exact paths. All imported shape/recipe proof sources are covered.

[inferred] `ShapeRewrite` already exports global `main`, so a native receipt
cannot directly import the proof assembly and define its own `main`. The two
small native drivers therefore depend on the concrete `S4V2R.Axioms:olean`
Lake target without importing it. Each captures the full source/configuration
snapshot at compilation; the common receipt body requires the audit build
again before replay, checks the snapshot before and after, scans current
sources and compares before/after receipts. Using the concrete object facet
also puts the audit's content hash in the driver's build trace. The module's
default scheduling facet alone produces an empty trace and is insufficient.

[observed] Each receipt replays exactly the selected assembly, shared audit,
deployed-image equality, words literal and metadata literal, in five separate
serial `leanchecker` processes. Imported objects remain trusted by this bounded
replay. The memory/time guards are 38 GB and 900 seconds. An observed process-exit
race in libproc was repaired only in the new replay helper: an unreadable child
gets 100 ms to exit; a still-live unreadable child fails. Completed-child peak
RSS is checked too. No full-closure fresh replay ran in this lane. The
orchestrator's integration command is:

```sh
(cd validator-s4v2r && LEAN_NUM_THREADS=1 lake env leanchecker --fresh S4V2R.Axioms)
```

[observed] Both already-built native receipt executables reject an added source,
an edited literal-pin source and a deleted literal-pin source **before replay**:
6/6 negative cases pass. All source bytes are restored, and both independent
checks pass afterward. The Python regression suite passes its 51 existing tests
and 7 new V2 recipe tests (58 total). New cases cover code/pool/padding corruption,
metadata, every image/receipt substitution, whole-file/namespace decoys, all
additional source/configuration roots, and source additions/deletions.

## Unofficial Studio B timing

[observed] Shared Mac Studio / Apple M5 Ultra, nine rotated rounds, five arms,
50 timed samples per process, five warmups, common calibration batch 1. No other
work from this lane ran during timing. Controls are the exact release binaries
from the recipe gate; all 34 arm-b/arm-c/common source and configuration files
are byte-identical to their donor tree. Those Rust builds used
`-C target-cpu=native`; arm (c) is the ordinary clang -O3 path. The two new
release builds use the same Rust flag. Rust 1.99.1, Apple clang 21.0.0,
Node 26.11.1, Python 3.9.6 and Lean 4.34.1.

[observed] Every one of 45 rows has `official:false`, 1,451,061 consumed bytes,
259,741 tokens, zero refusals, and matching executable/image/loaded-call digests
where applicable. Median of the nine process medians, milliseconds:

| Arm | Median ms | Across-round min–max ms |
|---|---:|---:|
| V2-lite recipe | 16.128750 | 15.881750–16.229417 |
| V2 recipe | 8.314604 | 8.167458–8.372459 |
| recipe control | 19.671605 | 19.484626–19.961646 |
| arm (b) | 1.517750 | 1.492333–1.534021 |
| arm (c), -O3 | 2.961813 | 2.922438–3.029751 |

[observed] V2 / c = 2.8073; lite / c = 5.4456. Both miss parity with arm (c).
These are unofficial shared-machine observations, with no official performance
claim. Timing process starts span `09:31:04.672Z`–`09:31:29.235Z`, load-one
13.8135–15.6357. Input SHA-256
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
Timing JSONL SHA-256
`aa7ae2cda178aacef43139019a4e03f7de173f7e0ae6d51c75ba641e807c0e42`.
`input.exact` was correctness-only; SHA-256
`a3bbeec7dc71d938ad33dab925435cc58f785088b0e494b48e49229c6a5d3465`.

## Files, decisions and verification

[observed] Created nine Lean modules: `S4V2R/{LiteralPins,StatementPins,
SourceAudit,KernelReplay,LiteralReceipt,V2Receipt,LiteReceipt}.lean` and
`S4V2R/{V2,Lite}/DeployExport.lean`; six export/receipt files in
`showcase/lexer/arm-d/image/{s4v2,s4lite}/`; this report. Changed
`S4V2R/Axioms.lean`, `validator-s4v2r/lakefile.toml` and arm-d's
`{build.rs,check_literal.py,test_check_literal.py,README.md}`. No other
tracked source is changed. Bulk outputs and drivers stay in ignored raw/.lake
paths. Staging is prohibited, so new files remain untracked; the orchestrator
must rerun `npm run check` after adding them.

[inferred] Choices beyond the brief: separate image-specific receipt schemas
and native drivers with a shared receipt/replay body; structural conditional
headline pins with one tuple per future switch; six-root source coverage and
narrow scheduling/heap allowances; concrete audit-object build dependency to
avoid the imported global-main collision; the exiting-child monitor repair;
reuse source-identical control binaries and warm caches; use six comparison
arms (including frozen S3), 50 samples and five warmups for the requested single
nine-round timing session. No scope or semantic decision was made.

[observed] Warm-cache source comparison found all 1,479 validator, 915 homes
and 280 V2R Lean sources identical to sc-s4vint. Shape's common sources agree
except the newer root-memory row already present at this branch base; this
branch also contains its 79 added root-memory modules. Lake rebuilds changed
inputs normally. Only the two copied path-capturing base/homes SourceAudit
trace files were invalidated to rebuild those objects in this worktree;
no cache tree was cleaned and no source allowance changed.

[observed] Development failures: one export-generation command had the wrong
working directory and wrote no source; a checker skeleton adaptation initially
missed interleaved metadata axiom prints; a module-mode probe could not import the existing non-module assembly;
source inspection also found its imported global `main`; one receipt record needed standard field layout;
the original replay guard rejected the exiting-child measurement race. Old
receipts correctly failed after source/configuration edits until regenerated.
A control-only `--goldens` invocation reported usage (arm b supports `--project`);
it was replaced with byte comparisons of all 192 supported projections. No span
or golden mismatch occurred. Failed development commands are not claimed as
passing checks.

[observed] All four package defaults pass. The final receipts and exports pass
at `09:43:08Z`; the default S3 arm-d build and its complete file/loaded checks
pass at `09:44:36Z`. Final source/receipt inventory passes: six changed files,
16 new files, 13 changed/new sources (maximum 502 lines), all references and
whitespace valid. S3 retains 1,505 receipt hashes; homes/recipe retain 2,423
each; V2/lite each have 3,275 current hashes covering 3,262 Lean sources,
12 configuration files and the selected words file. The ten final bounded
replays peak at 2,032,582,656 resident bytes. Protected paths and every timed
executable digest remain unchanged. Export recorded `09:22:11Z`; first audit pass
`09:24:07Z`; independent equality recorded `09:30:59Z`; timing completion
recorded `09:31:36Z`, all `date -u` on 2026-10-26.

[observed] Verification commands already completed (paths are relative to the
repository root; `B` below denotes
`showcase/lexer/arm-d/experiments/raw/s4lgate/bins`). Every Lake/Lean invocation
used `LEAN_NUM_THREADS=1`, serially in the foreground. Logs are in
`validator-s4v2r/raw/` or `experiments/raw/s4lgate/`.

| Command | Result |
|---|---|
| `(cd validator-s4v2r && lake build S4V2R.V2.DeployExport S4V2R.Lite.DeployExport --log-level=error)` | Pass, 3,674 jobs; two actual-image exporters. |
| `(cd validator-s4v2r && lake env lean -M 30000 raw/Export.lean)` (driver subsequently moved under `.lake/`) | Pass; 8,324 / 9,723 words, full serialized/persisted equality. |
| `(cd validator-s4v2r && lake build S4V2R.Axioms --log-level=error)` | Pass, 5,691 jobs; exact conditional statements, 16 literals, zero admissions. |
| `(cd validator-s4v2r && lake exe s4v2-receipt)`; `lake exe s4lite-receipt` | Pass on the checked snapshots; five bounded replays each. Final refresh recorded below. |
| `python3 -I showcase/lexer/arm-d/check_literal.py` and with `--image s4homes`, `s4recipe`, `s4v2`, `s4lite` | All five image literals/exports checked; final current-receipt checks below. |
| `python3 -I showcase/lexer/arm-d/test_check_literal.py LiteralCheckTests S4LiteralCheckTests RecipeLiteralCheckTests` | 51/51 pass in 60.119 s. |
| `python3 -I showcase/lexer/arm-d/test_check_literal.py V2RecipeLiteralCheckTests` | 7/7 pass in 13.200 s. |
| `ARM_D_IMAGE=s4v2 RUSTFLAGS='-C target-cpu=native' CARGO_TARGET_DIR=showcase/lexer/arm-d/target/s4v2 cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml` | Pass, normal receipt/replay/checker hook; 20.87 s. |
| Same build command with image and target `s4lite` | Pass, normal receipt/replay/checker hook; 25.19 s. |
| Each selected build above with `cargo test --release … -- --skip deployed_exports_match_lean_theorem_literals` | 15/15 Rust tests pass per image; Python's 58 tests run separately. |
| Each selected `arm-d-image check <its manifest> <its words> B/<image>` | Pass; complete 33,296 / 38,892-byte file extents. |
| `B/s4v2 --image-info`; `B/s4lite --image-info` | Pass; full loaded extent at the exact called address; expected digests. |
| `node showcase/lexer/bench/same-spans.mjs B/arm-b B/arm-c B/s3 B/s4recipe B/s4v2 B/s4lite` | 310 dev files, six arms, zero differences/failures. |
| Same command with `--input showcase/lexer/bench/raw/dev-accepted.cat --input ladder/02-lexer/bench/input.exact` | Two inputs, six arms, zero differences/failures. |
| Same command with repeated `--input` for all 32 sorted `fixtures/**/*.exact` | 32 inputs, six arms, zero differences/failures. Exact argument list is in `verification.json`. |
| `B/s4v2 --goldens ladder/02-lexer/fixtures`; same with `s4lite` | 32/32 projected goldens each. |
| Each of the six binaries with `--project <fixture.exact>`, byte-compared to its `.jsonl` | 192/192 projections equal. |
| `node showcase/lexer/bench/run.mjs B/s4lite B/s4v2 B/s4recipe B/arm-b B/arm-c --input showcase/lexer/bench/raw/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --unofficial --out showcase/lexer/arm-d/experiments/raw/s4lgate/timing.jsonl` | 45/45 valid runs, zero failures; independent counts, digests, call addresses, rounds and median summary checked. |
| Inline Python native receipt addition/edit/deletion probe | 6/6 rejected before replay; exact original source bytes restored. |
| `rustfmt --edition 2021 --config skip_children=true --check showcase/lexer/arm-d/build.rs`; `git diff --check` | Pass. |
| `git diff --exit-code -- validator validator-s4homes validator-s4shape showcase/lexer/fragment/ir validator-s4v2r/S4V2R/Lite/Assembly.lean showcase/lexer/arm-d/src` | Pass; protected sources unchanged. |
| `npm run check` | Pass, 4.50 s; 22/22 cap regressions, issues, 128 LLP docs / 3,902 refs / 5,927 files, zero errors/unchecked refs. |

[observed] Final commands:

| Command | Result |
|---|---|
| `(cd validator && LEAN_NUM_THREADS=1 lake build --log-level=error)` | Pass, 4,394 jobs; local SourceAudit rebuild and S3 audit. |
| `(cd validator-s4homes && LEAN_NUM_THREADS=1 lake build --log-level=error)` | Pass, 5,043 jobs; local SourceAudit rebuild and homes/recipe audit. |
| `(cd validator-s4shape && LEAN_NUM_THREADS=1 lake build --log-level=error)` | Pass, 4,789 jobs; includes the branch's 79 newer root-memory modules. |
| `(cd validator-s4v2r && LEAN_NUM_THREADS=1 lake build --log-level=error)` | Pass, 5,691 jobs; fresh downstream source audit and exact conditional gate. |
| `(cd validator-s4v2r && LEAN_NUM_THREADS=1 lake exe s4v2-receipt)`; same with `s4lite-receipt` | Pass against final local objects/configuration; 5/5 bounded replays each, 3,275 hashes each. |
| `(cd validator-s4v2r && LEAN_NUM_THREADS=1 lake env lean -M 30000 .lake/Export.lean)` | Pass again; both actual exports unchanged. |
| `RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml` | Pass, 18.13 s; S3 remains default, unchanged receipt/replay/checker path. |
| `showcase/lexer/arm-d/target/release/arm-d --image-info`; its `arm-d-image check` on the default manifest/words/executable | Pass, unchanged 71,140-byte S3 image, `af972a8a…f9`; full linked and loaded equality. |
| `python3 showcase/lexer/arm-d/experiments/raw/s4lgate/final-checks.py` | Pass; all five literal/receipt source sets and hashes, all timed/release binary digests, protected trees, new-source caps/refs/whitespace and exact input hash. |

[observed] Default-build milestone completion timestamps from the serial driver:
S3 `09:38:05.202Z`; homes `09:38:57.824Z`; shape `09:40:51.445Z`;
V2R `09:41:52.123Z`, all 2026-10-26 UTC. Job counts include cached dependencies.
The driver records start/end wall times; milestone readings below use `date -u`.

[observed] Done against the brief: both exports/selectors, independent literal
and full deployment checks, all requested span/golden comparisons, the single
nine-round five-arm timing session, both complete conditional headline pins,
16 literal pins, deployed-image/export equalities, exact admission/override/
source audit, receipts and this report. No interface request. The semantic
hypotheses remain open as assigned to other lanes; no unconditional headline
is claimed. Staging/commit, integration full-closure replay and official quiet
Studio A timings remain the orchestrator's work. No one-hour checkpoint was
reached; no fallback or proof-budget extension was used.


[observed] Final `npm run check` passes again in **5.16 s**: 22/22 cap
regressions, issues, 128 LLP documents / 3,902 references / 5,957 files,
zero errors and unchecked references. The independent final check, rustfmt and
`git diff --check` pass again; all 22 changed/new files stay unstaged.

| Milestone | UTC from `date -u`, 2026-10-26 |
|---|---|
| Start | 09:19:42Z |
| Target 1: exports recorded | 09:22:11Z |
| First exact conditional audit pass | 09:24:07Z |
| Target 2: all independent span/golden comparisons recorded | 09:30:59Z |
| Target 3: nine-round timing recorded | 09:31:36Z |
| Target 4: final receipts, audit and reproduced exports recorded | 09:43:08Z |
| Fresh default S3 build and complete deployment checks recorded | 09:44:36Z |
| End / handoff | 09:46:36Z |

[observed] End: `2026-10-26T09:46:36Z`; 26 minutes 54 seconds of wall
clock for this single lane. No staging, commit, remote operation, subagent,
held-out corpus use, or full-closure fresh replay.


## Round 2: unconditional V2-lite

[observed] Lane `sc-s4lgate`, clean base `833fa9da`, began at
`2026-10-26T15:47:54Z`. **The full gate is not closed:** verification stopped
at its first failure, the default S3 deployment build, at `17:39:32Z`.
Both new receipts, the unconditional lite audit, all four package defaults,
all requested audits, all five literal checks, and every requested lite
span/golden comparison passed before that failure. No gate was retried.

[observed] The current pin is the premise-free theorem:

```lean
S4V2R.Lite.lexer_lite_recipe_refines :
  Refines lexerS3 S4V2R.Lite.liteRecipeImage.toArtifact
```

[observed] The rebuilt headline and audit print only `propext`,
`Classical.choice`, and `Quot.sound`. The statement regression rejects an
added premise; program/image substitutions and the conditional V2 pin's
missing-premise regression also pass. Sixteen complete literal types pass.
The audit finds zero admissions, 33,287 reachable declarations without project
implementation overrides, and 102 owned declarations without direct admissions
or added axioms. The existing word "conditional" in receipt/audit messages is
legacy text; full V2's pin remains conditional, while lite's pin is unconditional.
Source: `raw/round2/receipt-s4v2.log` and `receipt-s4lite.log`.

### Receipts and source coverage

[observed] Invalidated only the three existing compiled snapshot traces under
`.lake/build/lib/lean/S4V2R/`: `LiteralReceipt`, `V2Receipt`, and `LiteReceipt`.
Their native modules rebuilt at `17:34:10Z`, `17:34:12Z`, and `17:34:53Z`
respectively. No proof source was edited and no cache tree was cleaned.
Both native receipt executables passed their current-source checks and all
five bounded, serial kernel replays apiece. The largest of these ten measured
replay peaks was 2,090,582,016 resident bytes. Imported objects remain trusted
by this bounded replay; no full-closure fresh replay ran.

[observed] Both image receipts now contain **3,822 hashes**, up from 3,275:
3,809 Lean sources, 12 package configuration files, and one selected words file.
There are 547 added source paths: 544 in shape and three in V2R.
The independent coverage driver checks the exact source path sets, every digest,
and every one of the unconditional headline's **2,942 project import modules**,
including `VendorClosed`, `ScanLiteClosed`, and `RootLiteClosed`. The audit also
checks equality between the discovered imported roots and receipt roots.
Sources: `raw/round2/receipt-source-coverage.log` and `coverage.json`.

| Source root | Current Lean sources |
|---|---:|
| `showcase/lexer/arm-d/experiments` | 4 |
| `showcase/lexer/fragment/ir` | 22 |
| `validator` | 1,479 |
| `validator-s4homes` | 915 |
| `validator-s4shape` | 1,097 |
| `validator-s4v2r` | 292 |

### Commands and results

[observed] All commands ran serially in the foreground. Lake commands used
`LEAN_NUM_THREADS=1`. The command, working directory, UTC start/end and exit
status for every executed gate command are in `raw/round2/commands.jsonl`;
individual complete outputs are in the matching `<label>.log` files.
The full gate driver stops on a nonzero exit. No command after the failed
S3 deployment build ran.

[observed] Shorthand below: `D=showcase/lexer/arm-d`,
`B=D/experiments/raw/s4lgate/bins`,
`L=D/target/s4lite/release/arm-d`, and
`LI=D/target/s4lite/release/arm-d-image`.
The six span-comparison binaries were `B/arm-b`, `B/arm-c`, `B/s3`,
`B/s4recipe`, `B/s4v2`, and the freshly built `L`. All paths are relative to
the repository root unless a package working directory is named.

| Command | Result | UTC completion, 2026-10-26 |
|---|---|---|
| In `validator-s4v2r`: `lake exe s4v2-receipt` | Pass; 3,809 sources, 5/5 bounded replays; 6,320.964 s including dependency rebuilds | 17:34:36Z |
| In `validator-s4v2r`: `lake exe s4lite-receipt` | Pass; 3,809 sources, 5/5 bounded replays; 24.940 s | 17:35:15Z |
| `python3 -I validator-s4v2r/raw/round2/coverage.py` | Pass; 3,822 current hashes each; all 2,942 headline project modules covered | 17:35:25Z |
| `npm run check` | Pass; 22/22 cap regressions; issues; 128 LLP docs / 4,449 refs / 6,510 files, zero errors or unchecked refs | 17:35:57Z |
| In `validator`: `lake build --log-level=error` | Pass, 4,394 jobs | 17:35:59Z |
| In `validator-s4homes`: `lake build --log-level=error` | Pass, 5,043 jobs | 17:36:00Z |
| In `validator-s4shape`: `lake build --log-level=error` | Pass, 4,789 jobs, including additional root-memory rebuilds | 17:38:39Z |
| In `validator-s4v2r`: `lake build --log-level=error` | Pass, 6,062 jobs | 17:38:41Z |
| In `validator`: `lake build Validator.S3.Axioms --log-level=error` | Pass, 4,382 jobs | 17:38:42Z |
| In `validator-s4homes`: `lake build S4Homes.Axioms --log-level=error` | Pass, 5,043 jobs; homes and recipe audit | 17:38:43Z |
| In `validator-s4v2r`: `lake build S4V2R.Axioms --log-level=error` | Pass, 6,062 jobs | 17:38:45Z |
| `python3 -I D/check_literal.py --image s3` | Pass, 17,785 words / 71,140 bytes | 17:38:45Z |
| Same checker with `--image s4homes` | Pass, 11,542 words / 46,168 bytes | 17:38:46Z |
| Same checker with `--image s4recipe` | Pass, 10,024 words / 40,096 bytes | 17:38:46Z |
| Same checker with `--image s4v2` | Pass, 8,324 words / 33,296 bytes | 17:38:46Z |
| Same checker with `--image s4lite` | Pass, 9,723 words / 38,892 bytes | 17:38:47Z |
| `ARM_D_IMAGE=s4lite RUSTFLAGS='-C target-cpu=native' CARGO_TARGET_DIR=showcase/lexer/arm-d/target/s4lite cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml` | Pass, normal receipt and literal-check hooks; 25.379 s | 17:39:12Z |
| `LI check D/image/s4lite/lexer-image.json D/image/s4lite/lexer-image.words L` | Pass, complete 38,892-byte linked extent | 17:39:12Z |
| `L --image-info` | Pass, complete loaded extent; loaded and called address equal | 17:39:12Z |
| `node showcase/lexer/bench/same-spans.mjs B/arm-b B/arm-c B/s3 B/s4recipe B/s4v2 L` | Pass, 310 dev files, six arms, zero differing files or execution failures | 17:39:23Z |
| Same span command with `--input showcase/lexer/bench/raw/dev-accepted.cat --input ladder/02-lexer/bench/input.exact` | Pass, both inputs, six arms, zero differences/failures | 17:39:24Z |
| Same span command with repeated `--input` for the 32 sorted `ladder/02-lexer/fixtures/**/*.exact` files | Pass, 32 inputs, six arms, zero differences/failures; full argument list in command ledger | 17:39:25Z |
| `L --goldens ladder/02-lexer/fixtures` | Pass, 32 projected goldens | 17:39:25Z |
| Default S3 deployment build, exact command below | **Fail, exit 101**; receipt memory-measurement guard failed during `Validator.S3` replay | 17:39:32Z |
| Default S3 linked/loaded/golden checks | **Not run**, stopped after failed build | — |
| `cargo test --workspace` | **Not run**, stopped after failed S3 build; planned environment was `RUST_TEST_THREADS=1` | — |

[observed] Lite image SHA-256 remains
`027b3c9eca126162507c393cca3c3a2643a0320f2031a2336242ede4be08b41c`.
The freshly built executable SHA-256 remains
`b12c2fcda4bb5b74dd4fd275a9663f1cad6e5784296071b252c1943059645fd7`.
All 344 requested input comparisons across six arms passed. Entry is zero;
the private frame remains 25,904 bytes. No held-out corpus was read or run;
the nine withheld test fixtures belong to the requested 32 goldens.
No new timing session ran.

### Full failure and stop

[observed] The first failed gate command, started `17:39:25Z` and exited
101 at `17:39:32Z`, was:

```sh
env -u ARM_D_IMAGE -u ARM_D_WORDS -u ARM_D_STANDIN \
  RUSTFLAGS='-C target-cpu=native' \
  CARGO_TARGET_DIR=showcase/lexer/arm-d/target \
  cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml
```

[observed] The complete unabridged Cargo/Lean output is preserved in
[`raw/round2/build-default-s3.log`](raw/round2/build-default-s3.log)
(9,066 lines, 695,031 bytes). Its complete error chain, excluding the intervening
normal Lake replay/linter output, is:

```text
error: failed to run custom build command for `lexer_arm_d v0.1.0 (/Users/ccheever/projects/laser-lanes/sc-s4lgate/showcase/lexer/arm-d)`

Caused by:
  process didn't exit successfully: `/Users/ccheever/projects/laser-lanes/sc-s4lgate/showcase/lexer/arm-d/target/release/build/lexer_arm_d-307229f3cf81383d/build-script-build` (exit status: 101)
  --- stderr

  thread 'main' (41043836) panicked at build.rs:108:9:
  Lean literal receipt failed:
  uncaught exception: kernel replay failed for Validator.S3:
  replay seconds=1.229 peak_rss_bytes=1479327744
  cannot measure kernel replay memory

  note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

[observed] The same build hook had just passed the S3 audit: zero admissions,
26,632 reachable declarations without project overrides, 127 owned declarations
without direct admissions or added axioms, and 1,501 source files checked.
The receipt then failed during its first bounded replay. No retry, guard change,
proof edit, additional gate, or use of an old S3 executable followed the failure.
No cause beyond the reported inability to measure replay memory is asserted.

### Checkpoint, files, decisions, and handoff

[observed] The one-hour checkpoint was recorded with `date -u` at
`16:48:12Z` in `raw/round2/V2-GATE-NOTES.md`. Orientation, the source inventory,
and targeted receipt trace invalidation were complete; the first receipt was
still rebuilding dependencies. Both receipts, source coverage, all full-gate
commands, and this report were open. The revised estimate was 45–75 further
minutes; verification continued. No new proof row or fallback was attempted.
Sampled active-process RSS stayed between about 1.1 and 24.6 GB; these are
samples rather than a complete build peak measurement.

[observed] Changed tracked files: this report and
`showcase/lexer/arm-d/image/{s4v2,s4lite}/literal-receipt.json`.
Compiled receipts and proof dependencies were regenerated under existing
`.lake/build/` directories. New ignored evidence/drivers are under
`validator-s4v2r/raw/round2/`: `run.py`, `coverage.py`, `full_gate.py`,
`V2-GATE-NOTES.md`, `commands.jsonl`, `coverage.json`, and per-command logs.
All proof modules, frozen IR, literal words, image manifests, and source audit
allowances remain unedited. No staging, commit, remote command, or subagent.

[inferred] Operational choices beyond the requested commands: invalidate the
three precise receipt traces to refresh compiled source snapshots; use the
five existing round-1 control binaries with the newly built lite binary;
independently traverse the headline's import headers and recompute all receipt
hashes; retain a stop-on-failure command ledger under ignored `raw/`; plan serial
Rust tests with `RUST_TEST_THREADS=1` to keep any Lean subprocesses serial.
No design or semantic decision was made.

[observed] Targets: receipt regeneration and source coverage are complete;
the full gate remains incomplete at the failed default S3 deployment check,
and workspace tests were not reached. The report records the failure.
The open problem for integration is the S3 per-build replay memory guard.
Full V2's semantic premises remain outside this lite-gate assignment.
The orchestrator owns the expressly deferred full-closure replay. **Not run:**

```sh
(cd validator-s4v2r && LEAN_NUM_THREADS=1 lake env leanchecker --fresh S4V2R.Axioms)
```

[observed] UTC milestone record (`date -u` readings and the per-command UTC
ledger), all on 2026-10-26:

| Milestone | UTC |
|---|---|
| Start | 15:47:54Z |
| One-hour checkpoint | 16:48:12Z |
| V2 receipt complete | 17:34:36Z |
| Lite receipt complete | 17:35:15Z |
| Target 1 source coverage complete / recorded | 17:35:25Z / 17:35:51Z |
| All package defaults and requested audits complete | 17:38:45Z |
| All five image literal checks complete | 17:38:47Z |
| Lite linked/loaded and all span/golden checks complete | 17:39:25Z |
| First failure; full gate stopped | 17:39:32Z |
| Target 3 report updated / end of lane work | 2026-10-26T17:42:12Z |

[observed] End: `2026-10-26T17:42:12Z`. Verification stayed stopped after the first failed gate; no final rerun was made after this documentation update.


## Round 3: V2-lite gate complete

[observed] Lane `sc-s4lgate`, clean base `37b20f20`, began at
`2026-10-26T17:44:49Z`. The base includes probe fix `5a4a0e12`.
**The requested resumed gate passes.** All five native receipts were regenerated;
the default S3 deployment build, workspace tests, remaining S3 deployment checks,
four package default builds and three audits pass. No probe failed and no gate
command was retried. The unconditional V2-lite headline and the conditional full
V2 headline remain as recorded in round 2.

[observed] Governing context: `llp-orient`; empty foundation; current/Draft
LLP 0002.003 §§11.5, 11.7, 11.8, its S4 search-record continuation,
`showcase/{SEARCH,LOWERING}.md`, current shape SPLIT/FACTS/report, and the
S3/homes/recipe/lite gate reports. Scope is receipt regeneration and verification.
No proof module, probe, frozen IR, word export, manifest, package configuration,
source-scanner allowance or theorem statement was edited.

### Native receipts and coverage

[observed] The initial digest inventory found the changed S3 probe in all five
receipts, the changed homes probe in the four S4 receipts, and the changed V2R
probe in V2/lite. All were refreshed by their own native Lake executables.
Only eight precise compiled-snapshot `.trace` files were invalidated: S3
LiteralReceipt; homes Axioms and both receipt modules; V2R Axioms, LiteralReceipt,
V2Receipt and LiteReceipt. The exact list and prior traces are retained under
`raw/round3/`; no cache tree was cleaned and no object was substituted.

| Native command / package | Current hashes | Lean sources | Bounded replays | UTC completion, 2026-10-26 |
|---|---:|---:|---:|---|
| `lake exe literal-receipt` / `validator` | 1,505 | 1,501 | 4/4 | 17:46:42Z |
| `lake exe s4homes-receipt` / `validator-s4homes` | 2,423 | 2,416 | 4/4 | 17:48:28Z |
| `lake exe s4recipe-receipt` / `validator-s4homes` | 2,423 | 2,416 | 5/5 | 17:49:05Z |
| `lake exe s4v2-receipt` / `validator-s4v2r` | 3,871 | 3,858 | 5/5 | 17:50:46Z |
| `lake exe s4lite-receipt` / `validator-s4v2r` | 3,871 | 3,858 | 5/5 | 17:51:14Z |

[observed] V2 and lite each add 49 source paths already tracked at this base,
under shape's RootJoint work. Their source counts are now 4 experiment, 22 frozen
IR, 1,479 validator, 915 homes, 1,146 shape and 292 V2R files. Their receipts also
cover 12 configuration files and the selected words file. Existing digest changes
are exactly the applicable probe files; source roots, receipt schemas, all other
existing digests, and all exported words remain unchanged. No source was added
by this lane.

[observed] `python3 -I validator-s4v2r/raw/round3/coverage.py` passes at
`17:51:33Z`: exact discovered source sets and every current digest for all five
receipts; all 2,942 project modules in the unconditional lite headline's import
closure covered by both V2 receipts. Sources: `all-receipts.json`, `coverage.json`
and `receipt-source-coverage.log` in `raw/round3/`.

[observed] All 23 native-receipt bounded replays pass. The largest reported replay
peak is **2,091,581,440 bytes**. The S3 replay that failed in round 2 now passes
in **1.490 seconds**, peak **1,481,015,296 bytes**. Imported objects remain trusted
by these bounded replays. The existing 38-GB/900-second replay guards were used
unchanged; no full-closure fresh replay ran.

### Resumed gate commands and results

[observed] Every command ran serially in the foreground. Lake and Lean children
used `LEAN_NUM_THREADS=1`; workspace tests used `RUST_TEST_THREADS=1`.
The exact arguments, working directory, UTC start/end, elapsed time and status
of each gate command are in [`raw/round3/commands.jsonl`](raw/round3/commands.jsonl).
The complete unabridged outputs are the matching `<label>.log` files.
All 23 commands through the final literal check exited zero.

[observed] The default S3 deployment build was:

```sh
env -u ARM_D_IMAGE -u ARM_D_WORDS -u ARM_D_STANDIN RUSTFLAGS='-C target-cpu=native' CARGO_TARGET_DIR=showcase/lexer/arm-d/target cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml
```

[observed] In the table, `D=showcase/lexer/arm-d`, `S=D/target/release/arm-d`
and `I=D/target/release/arm-d-image` abbreviate paths only. Package build job
counts include cached dependencies. Audit modules were rebuilt by the native
receipt commands above; the explicit default/audit commands below then confirmed
the same current build graph.

| Command | Result | UTC completion, 2026-10-26 |
|---|---|---|
| Default S3 deployment build above | Pass, 14.805 s including ordinary receipt/replay and independent checker hook | 17:51:47Z |
| `env RUST_TEST_THREADS=1 cargo test --workspace` | Pass, 769 passed / 0 failed / 3 ignored across 20 harnesses, 227.700 s | 17:55:35Z |
| `I check D/image/lexer-image.json D/image/lexer-image.words S` | Pass, complete 71,140-byte linked extent | 17:55:36Z |
| `S --image-info` | Pass, complete loaded extent, exact called address equals loaded entry | 17:55:36Z |
| `S --goldens ladder/02-lexer/fixtures` | Pass, 32/32 projected goldens | 17:55:37Z |
| In `validator`: `lake build --log-level=error` | Pass, 4,394 jobs | 17:55:38Z |
| In `validator-s4homes`: same default build | Pass, 5,043 jobs | 17:55:39Z |
| In `validator-s4shape`: same default build | Pass, 4,789 jobs | 17:55:41Z |
| In `validator-s4v2r`: same default build | Pass, 6,062 jobs | 17:55:43Z |
| In `validator`: `lake build Validator.S3.Axioms --log-level=error` | Pass, 4,382 jobs | 17:55:44Z |
| In `validator-s4homes`: `lake build S4Homes.Axioms --log-level=error` | Pass, 5,043 jobs; homes and recipe audit | 17:55:45Z |
| In `validator-s4v2r`: `lake build S4V2R.Axioms --log-level=error` | Pass, 6,062 jobs | 17:55:46Z |
| `python3 -I D/check_literal.py --image s3` | Pass, 17,785 words / 71,140 bytes | 17:55:47Z |
| Same checker with `--image s4homes` | Pass, 11,542 words / 46,168 bytes | 17:55:47Z |
| Same checker with `--image s4recipe` | Pass, 10,024 words / 40,096 bytes | 17:55:48Z |
| Same checker with `--image s4v2` | Pass, 8,324 words / 33,296 bytes | 17:55:48Z |
| Same checker with `--image s4lite` | Pass, 9,723 words / 38,892 bytes | 17:55:49Z |

[observed] All three audits have zero admissions and only `propext`,
`Classical.choice` and `Quot.sound` in the audited theorem cones. S3/homes/V2R
check 26,632 / 30,655 / 33,287 reachable declarations without project overrides,
and 127 / 102 / 102 owned declarations without direct admissions or added axioms.
The S4 audits retain their sixteen complete literal pins and exact headline pins;
lite remains premise-free. Full logs are `receipt-s3.log`, `receipt-s4homes.log`
and `receipt-s4v2.log`.

[observed] Fresh S3 image SHA-256 remains
`af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9`;
frozen program hash remains
`e571fb60f5c09c7fc292ba03197a2075456b7008b04d5a7cffbc46c0c0dbf824`.
The freshly built executable SHA-256 is
`e78c256eca159f4f278d53cc56d66af2cedd098d15f536af90524974c8a83041`.
Lite's image SHA-256 remains
`027b3c9eca126162507c393cca3c3a2643a0320f2031a2336242ede4be08b41c`.
No new timing session or repeated lite span comparison was required; round 2's
successful lite comparisons remain its recorded behavioral evidence.

### Files, choices, limits and milestones

[observed] Changed files are this report and the five native-generated
`literal-receipt.json` files under `showcase/lexer/arm-d/image/`, at the root
(S3) and in `s4homes/`, `s4recipe/`, `s4v2/`, `s4lite/`. Ignored evidence and
operational drivers are under `validator-s4v2r/raw/round3/`. No tracked source or
new tracked file was created. No staging, commit, remote command or subagent.

[inferred] Operational choices beyond the brief: invalidate the eight exact
snapshot traces so native commands recapture current source hashes; retain a
stop-on-error command ledger and complete logs; repeat independent coverage and
all five literal checks after regeneration; use serial workspace tests and an
outer RSS sampler over only each launched command's child tree. No design or
semantic decision was made. Interface requests: none.

[observed] `ps` was sandbox-denied. The outer libproc monitor's initial homes
child enumeration was corrected to use the API's PID count, and supplementary
monitoring was attached to that running command. Therefore outer RSS readings
are samples, not complete build peaks. Largest sampled child RSS for receipt
work is 3,419,684,864 bytes; workspace tests reach 7,688,110,080 bytes. No process
was stopped for memory and no probe failed. No failure log or failed-child
runtime exists for round 3; every complete command log is retained.

[observed] Targets 1 and 2 are complete; target 3's stop condition never fired.
Target 4 is this section. The remaining final repository/whitespace/inventory
results and end timestamp are appended below. Full V2's semantic premises,
official quiet Studio A timing and any integration full-closure replay remain
outside this gate assignment; no claim that full V2 is unconditional is made.

| Milestone | UTC from `date -u` / command ledger, 2026-10-26 |
|---|---|
| Start | 17:44:49Z |
| All five native receipts complete | 17:51:14Z |
| Target 1 independent coverage complete | 17:51:33Z |
| Default S3 deployment build passes | 17:51:47Z |
| Workspace tests pass | 17:55:35Z |
| Remaining S3 deployment checks complete | 17:55:37Z |
| Four package defaults complete | 17:55:43Z |
| Three audits complete | 17:55:46Z |
| Five independent literal checks / resumed gate complete | 17:55:49Z |


[observed] Final verification after writing this section:

| Command | Result | UTC completion, 2026-10-26 |
|---|---|---|
| `npm run check` | Pass, 7.11 s; 22/22 cap regressions; issues; 128 LLP documents / 4,561 refs / 6,864 files, zero errors or unchecked refs | 17:57:36Z |
| `python3 -I validator-s4v2r/raw/round3/final_checks.py` | Pass; every receipt hash current, exact probe digest changes, 49 pre-existing tracked additions per V2 receipt, six authorized changed files, no untracked files, protected sources/words/manifests/configuration unchanged; workspace totals and 23 replay results independently counted | 17:57:50Z |
| `git diff --check` | Pass; report and all receipt changes have clean whitespace | Final handoff |

[observed] All 25 logged gate/final commands passed. The final inventory is in
`raw/round3/final-checks.json`; full outputs and UTC timings remain in the
per-command logs and `commands.jsonl`. The source digest checks do not hash this
report, so recording these final results leaves all five receipts current.
Targets 1, 2 and 4 are complete, and target 3's conditional stop was not needed.
No required work remains open in this round. No one-hour checkpoint was reached.

[observed] Target 4 report / end recorded with `date -u`: **2026-10-26T17:58:26Z**;
13 minutes 37 seconds after start. No staging or commit.
