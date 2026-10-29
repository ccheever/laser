# Layer 3 handoff

**Status:** Draft report; M0–M3 split handoff complete, four universal rows open
**Author:** Codex, lane sc-tune
**Date:** 2026-10-29 UTC

[observed] All new source lives in `validator-tune/`. Existing validator
packages, headlines, experiment sources and frozen IR are unchanged. No commit,
staging, subagent, remote command, held-out input, table, or layout pass was
used. The bench harness is the existing `showcase/lexer/bench/run.mjs`.

## Result

[observed] The selected target applies operand/result routing, indexed
addresses and NZCV branches after the proved clean image. It has **4,419 code
words**, **1,608 non-code zero gap words**, the original **78 pool/padding
words**, **6,105 total words**, **24,420 bytes**. Its pool stays at byte
**24,108**. SHA-256:
`1d99836c6885d4f59027925249aef8bcc1be303cf5ce0aaba5c8294d80d5428b`.
`STune.ImageCheck` compares every byte and hashes its typed reconstruction.

[observed] Two corrected, reversed, nine-round shared Studio B sessions measured
**4.85354 / 4.85408 ms**, **1.6005 / 1.5915× arm (c)**. Clean was
**1.8285 / 1.9013×**; the historical PARITY range control was
**1.4138 / 1.3998×** in these same sessions. These are unofficial development
concatenation results, not official Studio A numbers. All 306 timing rows are
retained. Counter totals are **99,169,949** instructions for tuned and
**133,065,920** for clean, a **25.47%** reduction. Sources:
`raw/tune/safe-{1,2}.jsonl`, `safe-results.json`, `{clean,tuned}-dynamic.json`.

[observed] The unconditional `STune.lexer_tuned_refines` is **not proved**.
The delivered exact conditional theorem is:

```lean
STune.Split.lexer_tuned_refines_of_rows :
  STune.Split.ControlRow → STune.Split.SafetyRow →
  STune.Split.MemoryRow → STune.Split.ValuesRow →
  Refines lexerS3 STune.tunedImage.toArtifact
```

[observed] The sole pre-split premise is `STune.TunedPathLift`;
`lexer_tuned_refines_of_path_lift` proves the canonical refinement from it.
The source adapter is closed: every admitted tuned entry has a real located,
safe, returning clean path, a matching frozen-IR observation, initialized IR
safety and immutable preservation. It composes with `SClean.lexer_clean_refines`
through `Reference`, `SourceIR` and `SourceWitness`; no earlier layer is opened.

[observed] The finite checker rederives all typed instruction effects,
coordinates, memory-access shapes, branch/ADR relocations and abstract demand
closure at **6,027 sites**. Local scalar/address/Boolean calculations, the
source-block partition and incoming Boolean claims are checked for **964
blocks**. Scalar/address interpretation is proved using the existing ISA and
normalization theorems. Decoder and placement cover all code, gap, pool and
padding words. `Sound`, `Lookup` and `ValueSound` expose total checked facts.

[inferred] The four rows are the remaining **semantic** lifting, not missing
Python facts. They must interpret fresh load names in real memories, carry
code-origin values through saved links, and handle actual callees/returns.
The symbolic checker explicitly cuts at calls rather than assuming GP equality
for a single BL instruction. The fixed target path is shared by all rows.
`SPLIT.md` gives each exact statement, allowed directory, reuse interfaces and
price. `Split.Vacuity` and `Split.ExampleRun` check a concrete caller and path
without assuming universal tune rows.

## Reproducing the inputs

[observed] From a checkout with no `validator-tune/raw/`, run this from the
repository root:

```sh
showcase/lexer/build-route-b.sh
```

[observed] The wrapper first runs `showcase/lexer/regenerate-route-b.sh`,
whose chain is tune → clean → promote → inline. Each package verifies its
own `inputs.sha256`. It then runs `lake build` sequentially in
`validator-inline/`, `validator-promote/`, `validator-clean/` and
`validator-tune/`, with `LAKE_JOBS=1` and `LEAN_NUM_THREADS=1` exported for
the entire chain. Requirements are Lean 4.34.1, Python 3, Apple's `clang`,
`nm`, `xcrun llvm-objdump` and `shasum`. No corpus, ignored historical inputs,
benchmark executables or sibling worktrees are needed. Source: the two route
scripts and the four package regeneration scripts.

[inferred] The build wrapper is the chosen fix for current-directory-relative
file readers: upstream modules must elaborate in their own package directory
before downstream packages build. Use this wrapper for a fresh build or after
an upstream change; a bare `lake build` in `validator-tune/` can still fail if
it needs to rebuild an upstream file reader. This preserves all existing Lean
sources and the bytes they read, while making the complete build command
explicit.

[observed] To regenerate inputs alone, run
`showcase/lexer/regenerate-route-b.sh` or `validator-tune/regenerate.sh`.
Tune's script first regenerates cleanup, then runs these commands in
`validator-tune/`:

```sh
python3 screen.py prepare --inputs-only
python3 screen.py transform clean tuned routing addresses flags
python3 screen.py build tuned --inputs-only
python3 certificate.py
shasum -a 256 -c inputs.sha256
```

[observed] `prepare --inputs-only` copies only the regenerated clean source
image, assembly and metadata. `build tuned --inputs-only` assembles and binds
the selected image without building or copying benchmark executables. The
certificate producer calls `flag_proposal.py`; neither `generate.py` (which
rewrites Lean sources) nor `bundle.py` (which consumes historical measurements)
is needed. No ablation search, timing or held-out input is used.

[observed] The complete raw input inventory for the default targets is:

| Input | Readers | SHA-256 |
|---|---|---|
| `raw/tune/tuned.bin` | `STune/Image.lean`, `STune/ImageCheck.lean` | `1d99836c6885d4f59027925249aef8bcc1be303cf5ce0aaba5c8294d80d5428b` |
| `raw/tune/certificate.json` | `STune/Certificate.lean` | `b025d8f2c01c97192f55b2c4b899e07371c9c766517e967c610e201ce355e5ae` |

[observed] `STune/Audit.lean` reads tracked `STune/**/*.lean` and
`lakefile.toml`, with no raw input. `tuned-checked-construction.bin`,
`checker-result.json` and `symbolic-result.json` are elaboration outputs, not
regeneration inputs. Source: all `readFile`, `readBinFile` and `raw/` literals
under `STune/`, and the default targets in `lakefile.toml`.

[observed] Replay verification on 2026-10-29 preserved the original raw tree
at repository-root `raw/raw-aside-validator-tune/`. Regeneration from the
absent Tune raw tree passed **15/15 pins** in 16.95 seconds; `cmp` passed for
both pinned inputs and nine intermediate files. The complete build wrapper
passed all four package builds (6,740 / 7,023 / 8,169 / 8,200 jobs, including
cached dependencies). After deleting only 28 `.olean`, `.ilean`, `.trace`,
`.c` and `.hash` artifacts for `Image`, `Certificate`, `ImageCheck` and
`Audit`, a default Tune build freshly rebuilt all four in 46.92 seconds.
ImageCheck retained **6,105 total / 4,419 code words** and the pinned hash;
Audit retained **1,506 declarations / 1,196 theorems / zero admissions**,
48 sources and 61,775 reachable declarations. Its existing report of the
absent unconditional headline is unchanged. Direct
`lake env lean -M 30000 STune/Split/Assembly.lean` passed with exactly
`propext`, `Classical.choice`, `Quot.sound` for both assembly theorems.
All 48 Lean sources and the Lake configuration were unchanged. Each monitored
run had at most one Lean compiler; peak process RSS was **3.83 GB**, below
the 30 GB stop threshold. These are shared Studio B build measurements,
not official performance numbers. Sources: repository-root
`raw/tune-replay/{commands.jsonl,regenerate.log,build-route.log,rebuild-tune.log,assembly.log}`,
the preserved raw copies and `lean-source-hashes.json` in that report directory.

## Correctness discovery and decisions

[observed] The first candidate passed every dev/golden comparison but the
symbolic checker exposed the existing experimental result router's MOVK bug:
retargeting MOVK changes its implicit destination read. A kernel-checked
counterexample is `RecipeRegression.counterexample`. The first target
`f60df65b…` is rejected and archived under `raw/rejected-movk/`. The local
producer now excludes MOVK producers; affected binaries were rebuilt,
recompared and retimed. This defect was not patched in the existing experiment
source. Failed build attempts and their corrected reruns remain in the command
ledger; no failed elaboration is accepted as a proof.

[inferred] Lane choices beyond the brief:

- Keep the clean pool coordinates and full extent using post-code zero padding;
  measure that exact padded target. This avoids fresh-pool/caller relocation.
- Select routing + indexed addresses + flag branches as the strongest measured
  bundle per prospective proof-hour. Reject scheduling and immediate/width
  additions; defer caller homes, fused newline and the PARITY shape.
- Treat historical PARITY/final-state as controls. Their difference is not a
  causal shape ablation; no new clean-image range/shape speedup is claimed.
- Use a source-PC projection and four global conclusion rows, following the
  preceding layer's split. Each row may choose its own intermediate invariant.
- Add finite incoming Boolean/NZCV claims, rechecked across edges, rather than
  assume all source/target flags agree at every block entry.
- Exclude the unsafe MOVK destination rewrite and retain a semantic regression
  proof. Do not rename the earlier tested image as the final target.

## Verification and bundle

[observed] The normal/counter executables are in `raw/tune/bins/`.
`bundle.py` writes **34 binary hashes**, `bins/SHA256SUMS`, a **44-file** bundle
manifest, and `rerun-interleaved.sh` for official Studio A handoff. The latter
omits `--unofficial` and uses only the dev concatenation. Earlier rejected
measurements are retained separately; current results are the `safe-*` files.

[observed] Reproducible commands and results are recorded in
`raw/tune/commands.txt`, `milestones.txt`, `verification-commands.jsonl`, and
`proof-logs/`. The final build/audit, repository check and whitespace results
are appended below. The lane cannot stage files; `npm run check` sees tracked
files only, so the orchestrator must repeat it after adding this package.

## Work remaining and estimate

[inferred] Remaining universal rows: Control **3–5 h**, Safety **2–4 h**,
Memory **2–4 h**, Values **3–5 h**. Central estimate **16 lane-hours** total,
independent worktrees, with factor-two uncertainty. The integration layer is
estimated at **8 additional hours** (range 6–12), including assembly of closed
rows, audit, binary handoff and official measurement. A further PARITY-shape
layer may be needed for the residual **~0.19× arm (c)**; this split does not
claim the endpoint. No needed interface remains kernel-refuted: the discovered
MOVK interface was replaced before the split was frozen.

## UTC milestones

[observed] Every milestone uses `date -u`; all times are 2026-10-29 UTC.
Start **01:28:12**. Initial M0 **01:39:28**; corrected M0 **02:01:17**.
M1, M2, M3 and end stamps follow after their checks complete. The eight-hour
stop is **09:28:12**, before the absolute **09:45:00** deadline. The authorized
early stop is a frozen split with building assembly and completed M3.

## Final checks

[observed] The final `python3 validator-tune/run-lean.py build` runs **lake
build** in the package with one Lean worker. It passes **8,200 Lake jobs**,
including warm dependency jobs, all 48 delivered Lean modules, the assembly,
ImageCheck, concrete example and audit. This is not a fresh replay of every
cached dependency. The audit covers **1,506 owned declarations**, **1,196
theorems**, **48 sources**, **61,775 reachable declarations**, **zero
admissions**, no added axioms and no execution overrides. Conditional headline
axioms are exactly `propext`, `Classical.choice`, `Quot.sound`. Final maximum
observed owned RSS across the session was **14.292 GB**; no memory stop was
needed.

[observed] Verification results:

| Command | Result |
|---|---|
| `screen.py build` (all 13 ablations), `screen.py build tuned` | Normal/counter builds and complete linked-core byte comparisons pass; corrected images rebuilt after MOVK exclusion |
| `screen.py verify` (34 corrected binaries) | 310 dev + concatenation + 32 golden spans per binary; expected golden projections pass |
| `screen.py verify tuned tuned-count` (final direct arm-c oracle) | **686/686** candidate/file span comparisons; zero execution failures; both binaries pass 32/32 expected goldens |
| `screen.py bench ... --label safe --session 1/2`; `screen.py summary --label safe` | **306/306** timing rows, nine rotations per arm; all unofficial and expected output counts |
| `screen.py count clean stack-routing stack-addresses stack-flags tuned` | Five counter totals and per-function sums reconcile; selected total 99,169,949 |
| `bundle.py`; `shasum -a 256 -c SHA256SUMS` in `raw/tune/` and `bins/` | **44/44** bundle and **34/34** binary hashes pass |
| `sh -n raw/tune/rerun-interleaved.sh` | Pass |
| `npm run check` | Pass, **22/22** caps regressions, issue format, **129 LLP docs / 7,123 refs / 9,735 tracked files**, zero errors, 6.36 s |
| `git diff --check`; protected-path `git diff --exit-code` | Pass; all existing tracked files unchanged |
| New-file supplement (Python AST/compile, whitespace, line cap, frozen hashes) | **64 files**, **48 Lean / 6 Python**; maximum source length **432**; zero failures |

[observed] The successful direct span logs are `direct-{dev,cat,golden-spans}.log`.
The new-file supplement is `source-supplement.json`; it supplements the
tracked-file-only repository gate. Hash and shell checks were rerun from their
correct bundle directories after an initial wrong-current-directory invocation.
The first supervisor attempt hit a sandbox denial for `ps`; its owned `lake
update` exited and the supervisor was changed to the working process-info API
before any later Lean launch. No overlapping owned Lean job was started.

[observed] All lake verification attempts (including intermediate failures and
successful corrected reruns) are retained below and in the JSONL ledger. The
failures were ordinary syntax/type, scalar-add bridge, generated enumeration,
concrete-example heartbeat and audit-counter typing fixes; none is an accepted
admission or a claimed proof. The MOVK counterexample was a successful proof.

| Lake command | Exit | Wall seconds |
|---|---:|---:|
| `lake build STune.ImageCheck` | 0 | 23.39 |
| `lake build STune.Placement` | 0 | 230.01 |
| `lake build STune.Checker STune.Reduction` | 1 | 44.34 |
| `lake build STune.Symbolic STune.Reduction` | 1 | 16.8 |
| `lake build STune.Split.Assembly` | 0 | 12.23 |
| `lake build STune.RecipeRegression` | 0 | 3.55 |
| `lake build STune.Symbolic STune.Split.Vacuity STune.ImageCheck` | 0 | 161.66 |
| `lake build STune.Checks.G00 STune.ValueProbe STune.ScalarSound STune.Split.Assembly` | 1 | 25.44 |
| `lake build STune.Sound STune.ValueChecks STune.ScalarSound` | 1 | 916.41 |
| `lake build` | 1 | 35.1 |
| `lake build` | 1 | 147.99 |
| `lake build` | 0 | 35.11 |

## Files created

[observed] The package has 64 non-raw, non-cache files. Its six Python sources
are `screen.py`, `certificate.py`, `flag_proposal.py`, `generate.py`,
`run-lean.py`, and `bundle.py`; its configuration is `lakefile.toml`,
`lake-manifest.json`, and `lean-toolchain`. Prose is DESIGN.md, SPLIT.md,
TUNE.md and the four row-directory READMEs. Generated Lean proof scripts
contain no bulk word/certificate data; that data stays under `raw/`.
The complete Lean module inventory is:

- `STune/All.lean`
- `STune/Audit.lean`
- `STune/Certificate.lean`
- `STune/Checker.lean`
- `STune/Checks/G00.lean`
- `STune/Checks/G01.lean`
- `STune/Checks/G02.lean`
- `STune/Checks/G03.lean`
- `STune/Checks/G04.lean`
- `STune/Checks/G05.lean`
- `STune/Checks/G06.lean`
- `STune/Checks/G07.lean`
- `STune/Checks/G08.lean`
- `STune/Checks/G09.lean`
- `STune/Checks/G10.lean`
- `STune/Checks/G11.lean`
- `STune/Checks.lean`
- `STune/DecodeAssembly.lean`
- `STune/DecodeFacts.lean`
- `STune/Endpoint.lean`
- `STune/Image.lean`
- `STune/ImageCheck.lean`
- `STune/Lookup.lean`
- `STune/PathCompletion.lean`
- `STune/Placement.lean`
- `STune/RecipeRegression.lean`
- `STune/Reduction.lean`
- `STune/Reference.lean`
- `STune/Run.lean`
- `STune/ScalarSound.lean`
- `STune/Sound.lean`
- `STune/SourceIR.lean`
- `STune/SourceWitness.lean`
- `STune/Split/Assembly.lean`
- `STune/Split/ExampleRun.lean`
- `STune/Split/Rows.lean`
- `STune/Split/Vacuity.lean`
- `STune/Symbolic.lean`
- `STune/ValueChecks/G00.lean`
- `STune/ValueChecks/G01.lean`
- `STune/ValueChecks/G02.lean`
- `STune/ValueChecks/G03.lean`
- `STune/ValueChecks/G04.lean`
- `STune/ValueChecks/G05.lean`
- `STune/ValueChecks/G06.lean`
- `STune/ValueChecks/G07.lean`
- `STune/ValueChecks.lean`
- `STune/ValueSound.lean`

## Measured completion times

[observed] UTC completion stamps and cumulative wall time from start:

| Milestone | UTC | Elapsed minutes |
|---|---|---:|
| Start | 2026-10-29T01:28:12Z | 0.00 |
| M0 first | 2026-10-29T01:39:28Z | 11.27 |
| M0 corrected | 2026-10-29T02:01:17Z | 33.08 |
| M1 | 2026-10-29T02:35:51Z | 67.65 |
| M2 | 2026-10-29T02:35:51Z | 67.65 |
| M3 | 2026-10-29T02:46:54Z | 78.70 |

[observed] Milestone work overlapped: source/certificate work started during
M0, and the split scaffold was prepared during M1. M1 and M2 therefore share
the completion/freeze second; this does not claim that split design took zero
time. The final report records the end stamp separately.

[inferred] Integration's 8-hour central estimate covers assembly, audits and
handoff after row closure. If the historical PARITY source shape is necessary
to recover the residual performance gap, DESIGN.md prices that semantic layer
at an **additional 20–40 lane-hours**; the 8-hour mechanical integration price
does not include a proved promise of the historical endpoint.

[observed] End **2026-10-29T02:50:05Z**; total wall time **81.88 minutes**. Final counter-sum, frozen-input, all-new-file whitespace/line-cap/Python checks pass. The owned Lean lock is absent. This is the authorized early stop after a frozen building split and completed M3; no commit or staging was performed.
