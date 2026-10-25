# S4 homes gate and deployment

[observed] Lane `sc-s4hgate` starts at `2026-10-25T23:24:18Z` on the
provided proved-headline tree. Hard deadline: `2026-10-26T01:54:18Z`.
No proof changes, frozen IR edits, index operations, commits or subagents.

[observed] Governing context: empty foundation; current/Draft LLP 0002.003
§§11.5, 11.7, 11.8; SEARCH.md and LOWERING.md. The gate preserves S3's
sources, image, receipt and default selection. Documentation hand-off: none;
the orchestrator records LLP §11.

| Milestone | UTC (`date -u`) |
|---|---|
| Start | 2026-10-25T23:24:18Z |
| Literals pinned (all eight kernel checked) | 2026-10-25T23:27:29Z |
| Audit building (first successful full audit) | 2026-10-25T23:28:24Z |

[observed] Exact export: 11,542 words / 46,168 bytes, 11,464 code words,
78 pool/padding words, SHA-256
`650cbfbd6c967fe8af445653fd79959b78503bbc6c10f6a9ef59df9e1557252c`.
This equals the session-1 digest; pool offset 45,856, length 309,
frame 25,904 bytes, alignment 16, entry offset zero.

[observed] First successful S4 audit: zero admissions, only standard axioms,
27,545 reachable declarations with no project overrides, eight whole-type
literal pins, exact headline pin, and 1,990 Lean sources scanned.

[inferred] Decisions: reserve `ARM_D_IMAGE=s4homes` (also accept `s3`), retain
existing explicit JSON/words path overrides for S3; keep separate S4 receipt
format and image directory; pin the session-1 S4 SHA in the independent checker.
Use R1's proved image equality before `snapshot_rfl` so literals name exactly
the public headline image without rerunning the compiler in kernel conversion.

[observed] Receipt + both independent image checks passed by
`2026-10-25T23:34:12Z`. The S4 receipt has 1,997 hashes: 22 frozen-IR Lean
sources, 1,479 validator Lean sources, 489 S4 Lean sources, six package
configuration files and one S4 words file. The four bounded replays pass;
maximum reported peak RSS is 1,743,667,200 bytes. `ps` is denied by the
sandbox, so no other measured RSS claim is made.

[observed] `python3 -I showcase/lexer/arm-d/test_check_literal.py` passes
32/32 tests (33.961 s): all 15 original cases for each image, plus receipt/
export substitution and sibling source-addition/deletion cases. The original
S3-only class also passes 15/15 (15.258 s).

[observed] First S4 linked and loaded comparison: all 46,168 bytes equal;
executable SHA-256
`b9c1dc0483921ed8949fb234f46a19ad0a13f1cb66dc7faf209eb733743656d2`.
The same executable is used for differential checks and timing. It agrees
with b/c on all 310 dev files and passes all 32 projected goldens.

[observed] Verification retries: the first export-build shell command had a
wrong relative log path and never launched Lake; it was rerun from the
sibling package. The first audit build found an elaborator-name collision
with S3 and an IO return mismatch; both were fixed, then the audit passed.
The first receipt completed all four replays but tried reading its not-yet-
created output; the writer now handles initial creation. The rebuilt receipt
passes. A separate new-file whitespace check caught generated trailing spaces;
the exporter and literal were corrected and the receipt rebuilt. b/c do not
support `--goldens` (exit 1, usage); the shared drivers' explicit golden
inputs and `--project` provide those checks instead.

[inferred] Additional hardening beyond the brief: compare the complete
elaboration-time source path set, including additions/deletions, before and
after replay; require exactly one occurrence of each of R1 Actual's two
allowed insertion lines; exercise altered/duplicated insertion lines in
restored source scanner regressions. No S3 source or receipt change.

[observed] Arm (d) option span-equal milestone: `2026-10-25T23:38:03Z`.
Four arms pass all 310 dev comparisons and 32 golden span comparisons;
128 golden JSONL projections match exactly. The two timing inputs also match
across all four arms. The fresh native exporter reproduces the current S4
literal/exports byte for byte and both independent image checks remain current.
S3's linked/loaded extent is 71,140 bytes; its timed executable SHA-256 is
`e09b1e1ecdfb6684b1561110423f30435993a2ed0384d8f83bb4328e549ebfac`.

[observed] Direct execution of the already-built S4 receipt executable rejects
an added source, an edited source and a deleted source before any kernel
replay. Temporary changes were restored in `finally` clauses and every receipt
hash was rechecked afterward; no difference remains. The negative probes touch
only new gate-owned files and a temporary sibling module, never shared proofs.

[observed] Exact full-closure command for the orchestrator after merge (not run):

```sh
(cd validator-s4homes && LEAN_NUM_THREADS=1 lake env leanchecker --fresh S4Homes.Axioms)
```

## Unofficial Studio B timing

[observed] Timing milestone: `2026-10-25T23:43:06Z`. Two interleaved
sessions, nine rotated rounds each, 50 samples/arm/input/round, five warmups,
`bench/run.mjs --unofficial`; reverse initial arm order in session 2.
Every run consumes the complete input, with 259,741 / 113,601 tokens and
zero refusals respectively. Both sessions pass 72/72 runs (144 total), with
no inconsistent observations or executable/image digests. Session 1's
one-minute load averages span 9.53–10.07; session 2's span 9.90–10.07.
No other work from this lane ran during the timed sessions.

[observed] Median of round medians, milliseconds; ratios are elapsed-time
ratios. Controls use the repository's default b features and C `-O3`, all
built with `RUSTFLAGS='-C target-cpu=native'`.

| Session | Input / consumed bytes | b | c | S3 d | S4 d | S4/S3 | S4/b | S4/c |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | dev-accepted.cat / 1,451,061 | 1.513 | 2.908 | 32.252 | 24.747 | 0.7673 | 16.36 | 8.51 |
| 2 | dev-accepted.cat / 1,451,061 | 1.522 | 2.890 | 32.295 | 24.687 | 0.7644 | 16.22 | 8.54 |
| 1 | input.exact / 330,800 | 0.406 | 0.774 | 12.690 | 8.562 | 0.6747 | 21.07 | 11.06 |
| 2 | input.exact / 330,800 | 0.403 | 0.773 | 12.700 | 8.571 | 0.6749 | 21.28 | 11.09 |

[observed] Paired per-round S4/S3 median ratios: dev 0.7688 / 0.7652;
input.exact 0.6753 / 0.6750. Relative median absolute deviations are
0.229% / 0.214% for dev and 0.178% / 0.074% for input.exact. Thus twice
that dispersion is below the SEARCH 3% floor in both sessions; the observed
latency reductions (about 23% / 32.5%) exceed it. This is unofficial shared-
machine evidence, not Studio A acceptance or completion of all S4 search.

[observed] Evidence under `showcase/lexer/arm-d/experiments/raw/s4hgate/`
(ignored bulk): binaries, logs, two JSONL sessions and `timing-summary.json`.
JSONL SHA-256:

- Session 1: `18e538025ab97b662a43f5ef445f609e171ce5536f1830f15fdf75e5f585e13b`.
- Session 2: `0ea33ec5681cd1010abde46334faea2924b51bc3c4990d51bd93d225b308b7a6`.

## Files

[observed] Created nine Lean modules in `validator-s4homes/S4Homes/`:
`Axioms.lean`, `DeployExport.lean`, `KernelReplay.lean`, `Literal.lean`,
`LiteralPins.lean`, `LiteralReceipt.lean`, `MetadataLiteral.lean`,
`SourceAudit.lean`, `StatementPins.lean`; and this lane report.
Created `showcase/lexer/arm-d/image/s4homes/{lexer-image.json,
lexer-image.words,literal-receipt.json}`.
Changed `validator-s4homes/lakefile.toml` and arm-d's `build.rs`,
`check_literal.py`, `test_check_literal.py`, `README.md`.
No protected S4 proof, S3 source/export/receipt, frozen IR or LLP prose changed.
All Lean files are under 1,500 lines (new maximum: Literal, 742).

## Verification commands and results

[observed] All paths below are repository-relative. Lake commands run in the
named package with `LEAN_NUM_THREADS=1`. Logs are in the raw evidence directory.
No fresh/full-closure leanchecker command ran. Each elaborating Lake/Lean or
bounded replay ran serially, foreground, without a detached monitor.

| Command | Result |
|---|---|
| `(cd validator-s4homes && LEAN_NUM_THREADS=1 lake build S4Homes.DeployExport)` | Pass, 4,617 jobs. |
| `(cd validator-s4homes && LEAN_NUM_THREADS=1 lake env lean --run S4Homes/DeployExport.lean)` | Pass; actual image export, full persisted word equality; independent Python LE serialization asserts session-1 digest. |
| `(cd validator-s4homes && LEAN_NUM_THREADS=1 lake build S4Homes.Axioms)` | First build failed with two integration errors recorded above; corrected build passes, 4,622 jobs, zero admissions and eight literal pins. |
| `(cd validator-s4homes && LEAN_NUM_THREADS=1 lake exe s4homes-receipt)` | First output-creation attempt failed after successful replays; corrected build passes, four bounded replays, 1,990 sources / 1,997 receipt hashes. |
| `python3 -I showcase/lexer/arm-d/check_literal.py` | Pass; unchanged S3 17,785 words / 71,140 bytes / expected SHA. |
| `python3 -I showcase/lexer/arm-d/check_literal.py --image s4homes` | Pass; 11,542 words / 46,168 bytes / session-1 SHA. |
| `python3 -I showcase/lexer/arm-d/test_check_literal.py LiteralCheckTests` | 15/15 pass. |
| `python3 -I showcase/lexer/arm-d/test_check_literal.py` | 32/32 pass. |
| `RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/arm-b/Cargo.toml` | Pass; default features. |
| `LASER_CLI=/Users/ccheever/projects/laser/target/debug/laser RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/arm-c/Cargo.toml` | Pass; C -O3 control regenerated from this tree. |
| `RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml` | Pass; S3 receipt/replays and independent check run by the hook. |
| `ARM_D_IMAGE=s4homes RUSTFLAGS='-C target-cpu=native' CARGO_TARGET_DIR=showcase/lexer/arm-d/target/s4homes cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml` | Pass; S4 receipt/replays and independent check run by the hook. |
| `RUSTFLAGS='-C target-cpu=native' cargo test --release --manifest-path showcase/lexer/arm-d/Cargo.toml -- --skip deployed_exports_match_lean_theorem_literals` | 15 Rust tests pass; the skipped Python suite was run separately (32/32). |
| `ARM_D_IMAGE=s4homes RUSTFLAGS='-C target-cpu=native' CARGO_TARGET_DIR=showcase/lexer/arm-d/target/s4homes cargo test --release --manifest-path showcase/lexer/arm-d/Cargo.toml -- --skip deployed_exports_match_lean_theorem_literals` | Same 15 Rust tests pass against the selected S4 image. |
| `(cd validator-s4homes && LEAN_NUM_THREADS=1 lake exe s4homes-export)` | Pass; current native exporter reproduces the literal/export after whitespace correction. Both receipt checkers still pass. |
| `python3 showcase/lexer/arm-d/experiments/raw/s4hgate/receipt-negative.py` | Addition/edit/deletion all rejected by the old compiled receipt before replay; files restored and all receipt hashes current. |
| `(cd validator && LEAN_NUM_THREADS=1 lake build)` | Pass, 4,394 jobs; exact zero admissions, 26,632 reachable declarations, 127 owned declarations, 1,501 source files. |
| `(cd validator-s4homes && LEAN_NUM_THREADS=1 lake build)` | Pass, 4,622 jobs; exact zero admissions, 27,545 reachable declarations, 78 owned declarations, 1,990 source files. |
| `rustfmt --edition 2021 --config skip_children=true --check showcase/lexer/arm-d/build.rs` | Pass. |
| `git diff --check` and separate untracked-file line-cap/whitespace checks | Pass. |
| `git diff --exit-code -- validator showcase/lexer/fragment/ir` plus protected S4 files and S3 exports/receipt | Pass; unchanged. |
| `npm run check` | Pass; 22/22 cap regressions, issues pass, 127 LLP documents / 2,613 refs / 4,733 files, zero errors, 4.43 s. New files remain untracked; orchestrator reruns after staging. |

[observed] Additional exact deployment/differential commands (the `bins/`
executables are exact copies of the newly built release binaries):

```sh
showcase/lexer/arm-d/target/s4homes/release/arm-d-image check showcase/lexer/arm-d/image/s4homes/lexer-image.json showcase/lexer/arm-d/image/s4homes/lexer-image.words showcase/lexer/arm-d/experiments/raw/s4hgate/bins/s4homes
showcase/lexer/arm-d/experiments/raw/s4hgate/bins/s4homes --image-info
showcase/lexer/arm-d/target/release/arm-d-image check showcase/lexer/arm-d/image/lexer-image.json showcase/lexer/arm-d/image/lexer-image.words showcase/lexer/arm-d/experiments/raw/s4hgate/bins/s3
showcase/lexer/arm-d/experiments/raw/s4hgate/bins/s3 --image-info
node showcase/lexer/bench/same-spans.mjs showcase/lexer/arm-d/experiments/raw/s4hgate/bins/arm-b showcase/lexer/arm-d/experiments/raw/s4hgate/bins/arm-c showcase/lexer/arm-d/experiments/raw/s4hgate/bins/s4homes
node showcase/lexer/bench/same-spans.mjs showcase/lexer/arm-d/experiments/raw/s4hgate/bins/arm-b showcase/lexer/arm-d/experiments/raw/s4hgate/bins/arm-c showcase/lexer/arm-d/experiments/raw/s4hgate/bins/s3 showcase/lexer/arm-d/experiments/raw/s4hgate/bins/s4homes
showcase/lexer/arm-d/experiments/raw/s4hgate/bins/s4homes --goldens ladder/02-lexer/fixtures
python3 showcase/lexer/arm-d/experiments/raw/s4hgate/goldens.py
node showcase/lexer/bench/same-spans.mjs showcase/lexer/arm-d/experiments/raw/s4hgate/bins/arm-b showcase/lexer/arm-d/experiments/raw/s4hgate/bins/arm-c showcase/lexer/arm-d/experiments/raw/s4hgate/bins/s3 showcase/lexer/arm-d/experiments/raw/s4hgate/bins/s4homes --input showcase/lexer/bench/raw/dev-accepted.cat --input ladder/02-lexer/bench/input.exact
```

[observed] Both file/loaded checks pass their full extents; first dev command
passes 310 files / three arms, final dev command 310 / four arms; goldens
32 projected plus 32 span inputs / four arms and 128 projections, all equal;
timing inputs two / four arms, all equal. `goldens.py` calls the repository
span driver on exactly the 32 golden inputs and compares each arm's
`--project` bytes with its expected JSONL. The corpus held-out set is untouched;
the requested established 32 goldens are the only golden fixtures used.

[observed] Exact timing commands:

```sh
node showcase/lexer/bench/run.mjs showcase/lexer/arm-d/experiments/raw/s4hgate/bins/arm-b showcase/lexer/arm-d/experiments/raw/s4hgate/bins/arm-c showcase/lexer/arm-d/experiments/raw/s4hgate/bins/s3 showcase/lexer/arm-d/experiments/raw/s4hgate/bins/s4homes --input showcase/lexer/bench/raw/dev-accepted.cat --input ladder/02-lexer/bench/input.exact --rounds 9 --iters 50 --warmup 5 --unofficial --out showcase/lexer/arm-d/experiments/raw/s4hgate/session-1.jsonl
node showcase/lexer/bench/run.mjs showcase/lexer/arm-d/experiments/raw/s4hgate/bins/s4homes showcase/lexer/arm-d/experiments/raw/s4hgate/bins/s3 showcase/lexer/arm-d/experiments/raw/s4hgate/bins/arm-c showcase/lexer/arm-d/experiments/raw/s4hgate/bins/arm-b --input showcase/lexer/bench/raw/dev-accepted.cat --input ladder/02-lexer/bench/input.exact --rounds 9 --iters 50 --warmup 5 --unofficial --out showcase/lexer/arm-d/experiments/raw/s4hgate/session-2.jsonl
python3 showcase/lexer/arm-d/experiments/raw/s4hgate/summarize.py
```

[observed] Timing results: 72/72 per session, 144/144 total, zero failures;
summary verifies every arm's consumed bytes, tokens/refusals and every d
run's image/executable digest. Both image selectors keep the existing
`arm-d` harness label; the driver's distinct binary paths identify the rows.

[inferred] Remaining decisions beyond the brief: two timing inputs matching
S3's existing report, nine rounds / 50 samples / five warmups, reversed
session-2 arm order, and relative median absolute deviation as the reported
paired-ratio dispersion. No official performance conclusion is drawn.

[observed] Done: all five requested integration items. No required lane work
remains open. Deferred by the brief: orchestrator staging/commit, full-closure
fresh replay after merge, LLP §11 prose and official quiet Studio A timing.
No one-hour/two-hour checkpoint was reached; the lane finished earlier.

[observed] Final handoff checks: `npm run check` passes again after the report
was completed; both independent literal checkers pass, S3's 1,505 receipt
hashes and S4's 1,997 hashes are current, protected-tree diff and whitespace
checks pass, 13 new files have no cap/whitespace errors (maximum Lean source
742 lines). No new file is staged, per the lane rule.

[observed] End / handoff: `2026-10-25T23:45:42Z` (`date -u` cross-check above).
