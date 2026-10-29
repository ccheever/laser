# Private-home promotion: lane report

**Status:** Draft report; promotion-only M0–M4 pass, unconditional refinement checked
**Author:** Codex, lane sc-promote
**Date:** 2026-10-28 UTC

[observed] The unconditional theorem is closed:

```lean
SPromote.lexer_promoted_refines : Refines lexerS3 promotedImage.toArtifact
```

[observed] [Headline.lean](SPromote/Headline.lean) supplies the closed scoped
call-entry proof to the existing canonical composition. Its printed type has
no hypotheses. Printed axioms are exactly `propext`, `Classical.choice` and
`Quot.sound`. The exact owned audit is **0 admissions / 7,494 declarations**,
with no added axioms, **45,461 reachable declarations**, no project execution
overrides, and **298 Lean source files** checked. Sources:
[Audit.lean](SPromote/Audit.lean), `raw/promote/final-build.log`,
`final-audit.log`, `final-headline.log`.

[observed] The proved image is **9,063 words** (8,985 code words), SHA-256
`a9fd84d5ef53959f37470ea4bd7293bbd264f76ee5848a0d46f280c52622159a`.
It has **309 canonical pool bytes + 3 padding bytes**, no identifier tables,
and **no forwarding, dead-code or layout pass**. The checker reconstructs all
image bytes and compares them with the timed image, including the unchanged
pool and padding. Sources: [ImageCheck.lean](SPromote/ImageCheck.lean),
`raw/promote/promotion-only.bin`, `promotion-only-image.json`,
`final-image-check.log`, `SHA256SUMS`.

## Reproducing the inputs

[observed] From the repository root, run
`showcase/lexer/regenerate-route-b.sh`, then
`(cd validator-promote && LEAN_NUM_THREADS=1 lake build)` and
`(cd validator-clean && LEAN_NUM_THREADS=1 lake build)`, sequentially.
The standalone `validator-promote/regenerate.sh` replays only inline and
promotion. These scripts need Lean 4.34.1 (the package toolchain), Python 3,
Apple's `clang`, `nm`, `xcrun llvm-objdump`, and `shasum`; no corpus, exact2
checkout, benchmark binaries or existing `raw/` files are needed.

[observed] The inline exporter reruns the tracked recipe compiler; the fixed
allocator and proposal generators then recreate promotion's seven Lean-read
inputs. Each package verifies exactly its own Lean-read files against its
`inputs.sha256` and exits nonzero on a mismatch. The pins were captured from
the original artifacts, not updated to match the generators. Audit reads
tracked Lean/configuration sources; ImageCheck reads `promotion-only.bin`.
The full inline → promotion → cleanup replay took **19.9 seconds** on Studio B
with warm Lean dependencies (unofficial; initial Lean compilation adds time).
All **13 inputs** matched the preserved originals byte for byte. This replays
proof inputs, not historical timing binaries, logs or measurements.

## What was proved

[observed] The translation validator checks the existing allocator's proposed
rewrites, complete static placement, live scalar placement, actual Arm64 steps,
initialization, frame disjointness, call spills/reloads, borrowed pointers,
link origins and control correspondence. The concrete demand certificate has
**22 return-matched contexts / 8,607 positions / 135 checked blocks**; the
complete image decoder has **141 blocks**. All source expressions, statements,
call argument families, callee prologues, explicit/implicit nested returns,
caller resumption, ingress and terminal execution now retain actual public
access scope. Shifted source placement preserves the canonical pool addresses;
finite execution, target safety, source observations and ABI compose into the
frozen source refinement. Sources: [DESIGN.md](DESIGN.md), `ContextChecks`,
`Trace`, `PublicLowering`, `ScopedStatementRows`, `ScopedCallSetupComplete`,
`ScopedCallComplete`, `ScopedExplicitReturn`, `ScopedResumeComplete`,
`ShiftedCompletion`, `Headline`.

[observed] Named owned theorem counts are **1,740 generic/shared** and
**4,194 literal/integration**, **5,934 total**. The explicit `literalOwner`
module list in Audit classifies generated block/site certificates; the other
category includes shared semantic lemmas and concrete composition adapters,
not 1,740 wholly program-parametric transformations. Per-site semantic
instruction proofs were avoided by shared instruction, memory, control and
recipe lemmas. Source: the compiled audit, not a textual theorem count.

[observed] All implementation files remain inside `validator-promote/`.
There are **313 source/config/report files**, including **298 Lean modules**
(27,559 lines), eight Python scripts, Lake/toolchain configuration, local
ignore rules, DESIGN, this report and the historical STOPPED checkpoint.
The largest source is 579 lines, below the 1,500-line cap. The exact full
inventory is [source-inventory.tsv](raw/promote/source-inventory.tsv); the
**257 changed/new paths** relative to the resumed `0b0e4ffd` checkpoint are listed in
[resumed-source-files.txt](raw/promote/resumed-source-files.txt). Main groups:

- Actual promotion execution and certificates: `Boundary`, `Context*`,
  `Private*`, `Memory*`, `Call*`, `Return*`, `Pointer*`, `Step*`, `Chunk*`, `Trace`.
- Source/canonical composition: `Shifted*`, `CanonicalPools`, `Public*`,
  `Source*`, `Observation*`, `AbiTransport`, `MachineComposition`.
- Closed scope adapters: `FreeRecipes`, `LinearUpgrade`, `ScopedExpr*`,
  `ScopedData*`, `ScopedControl`, `ScopedEntries`, `ScopedTest*`, `ScopedLoop*`,
  `ScopedCall*`, `ScopedReturn*`, `ScopedResume*`, `ScopedIngress`, `ScopedTerminal`.
- Final connection and checks: `FrameConditional`, `CallResumeConditional`,
  `EntryConditional`, `Headline`, `All`, `Audit`, DESIGN and PROMOTE.

[observed] No existing validator package helper, frozen IR, existing headline,
or other package was changed by this lane. No staging, commit, stash, checkout,
reset, push, subagent, clone or remote command was used. Orchestration owns
commits. The historical STOPPED file describes the earlier stop, not this result.

## Measured gain and handoff

[observed] M0 passed the prescribed no-layout go rule in both reversed,
interleaved Studio B sessions. These timings are unofficial:

| Image | Words | Session 1 ms | Session 2 ms | Reduction against inline |
|---|---:|---:|---:|---:|
| Inline | 9,045 | 7.521 | 7.749 | — |
| **Proved promotion only** | **9,063** | **6.634** | **6.907** | **11.79% / 10.87%** |
| Promotion + forwarding/dead control | 6,105 | 5.508 | 5.642 | 26.76% / 27.19% |
| Layout diagnostic | 5,885 | 5.407 | 5.514 | 28.11% / 28.84% |

[observed] Forwarding/dead cleanup would save another **1.126 / 1.265 ms**
(**16.97% / 18.31%** of promotion-only time). Layout after that saves
**0.102 / 0.128 ms** (**1.85% / 2.27%**). These are cumulative ablations;
forwarding and dead elimination were not timed independently. Promotion-only
executes 191,393,388 instructions versus inline's 191,337,804; the eighteen
static spill/reload words add 55,584 dynamic instructions. Source:
`raw/promote/results.json` and DESIGN.

[observed] All eight ordinary/counter binaries pass **343 span comparisons**
(310 dev files, concatenation, 32 goldens) and **32/32 expected goldens each**.
All **72/72 timing rows** agree on 1,451,061 bytes, 259,741 tokens and zero
refusals. Final equality was rerun after proof completion; no held-out input
was used. Source: `raw/promote/final-equality.log`, `checked.json`, timing JSONL.

[observed] The Studio A bundle is `raw/promote/`: image bytes, `bins/inline`,
`bins/promotion-only`, the diagnostic/cleanup controls and counters, metadata,
**21-file SHA256SUMS**, and `rerun-interleaved.sh`. The script verifies hashes
then invokes the unchanged harness for two reversed sessions. The bundle is
git-ignored and must be transferred separately. No official Studio A result,
accepted-image receipt or final route-(b) performance claim is issued here.

## Decisions and remaining layers

[inferred] Choices beyond the fixed brief, all confined to implementation:

1. Prove promotion only first, leaving forwarding/dead cleanup as stage 2b.
2. Validate the existing allocation rather than prove the Python allocator.
3. Refine context-free live demand to return-matched contexts and retain
   suspended values in their saved backing homes; the rejected earlier
   relation was too strong, not a refutation of promotion.
4. Shift the source code overlay by 72 bytes to keep canonical pool addresses
   equal, then derive complete source placement and entry transport.
5. Derive public access scope by strengthening generic lowering paths, buffer
   provenance and actual recipe execution. `DataSafe` alone is insufficient.
6. Reuse fixed-target linear recipe semantics through `LinearUpgrade`, and
   port shared scope wrappers rather than duplicate each site's value proof.
   No additive helper in an existing package was necessary.

[observed] Promotion-only M0–M3 are complete. The final verification below
completes its M4. **Stage 2b has not started**; forwarding/dead cleanup remains
part of funded layer 2 under orchestrator decision 29. Block layout remains
deferred. No required interface was kernel-refuted; failed formulations and
interrupted computations remain in the command ledger.

[inferred] **Remaining layer-2 estimate: 16 additional lane-hours**, for
stage 2b's forwarding/dead validation, composition and its own M4. No proof
obligation remains for this promotion-only headline. Reassessing the following
layers retains **28–56 hours for recipes** and **6–12 hours for final cross-layer
integration**, the layer-1 session-2 prices. The reusable access-scope and
instruction boundary is now closed, but this session did not measure new
recipe construction or cleanup correspondence; reducing those prices solely
from this result would be unsupported. These are estimates, not new budgets.

## Verification and wall clock

[observed] Commands below ran from `validator-promote/` unless specified.
Every retained Lean invocation, including failed attempts, has exact argv,
exit, elapsed time and log in [verification-commands.tsv](raw/promote/verification-commands.tsv)
and its JSON companion. M0 compiler/counter/harness argv are in
`raw/promote/commands.txt`. Final commands:

| Command | Result |
|---|---|
| `lake build SPromote.Headline` via `python3 raw/promote/run-lean.py SPromote.Headline` | PASS: 7,014 jobs; unconditional headline, standard axioms |
| `lake build` via `python3 raw/promote/run-lean.py` | PASS: 7,022 jobs; exact whole-package audit above |
| `lake env lean -M 30000 raw/promote/CheckHeadline.lean` via runner | PASS: printed exact type, body and three standard axioms |
| `lake env lean -M 30000 SPromote/Audit.lean` via runner | PASS: identical zero-admission/source/override/axiom audit |
| `lake env lean -M 30000 SPromote/ImageCheck.lean` via runner | PASS: typed construction equals all timed bytes, 9,063 words and pinned hash |
| `python3 screen.py verify` | PASS: eight binaries, 343 comparisons and 32 expected goldens each |
| `python3 screen.py manifest`; `shasum -a 256 -c SHA256SUMS` in raw bundle | PASS: 21/21 hashes |
| `npm run check` at repository root | PASS: 22/22 cap regressions, issue format, 129 LLP docs / 5,877 refs / 8,474 files; zero errors/unchecked |
| `python3 raw/promote/verify-final.py` | PASS: all source/import/whitespace/Python/pin/inventory and new-report links; historical missing link recorded below |
| `sh -n raw/promote/rerun-interleaved.sh` | PASS |
| `git diff --check`; `git diff --exit-code -- . ':(exclude)validator-promote'`; `git diff --cached --stat` at repository root | PASS; no outside-package working changes or staged changes |

[observed] The tracked-file repository check cannot see this lane's untracked
sources. The exact kernel source audit and explicit source checker cover them;
the orchestrator must rerun `npm run check` after staging. A trailing space in
`ScopedCallSetupContract` found by the explicit check was removed and the full
build/audit rerun. No new test failure is hidden by the tracked-file limitation. The historical
STOPPED document cites LLP 0010, which is absent from this worktree; the source
checker records that pre-existing missing link separately. Its historical
attribution was preserved rather than inventing a replacement design source.

[observed] All archived owned Lean intervals are disjoint. Builds used one
thread, a 30,000 MB Lean limit, atomic launch lock and conservative 40 GB RSS
monitor. Peak archived owned RSS is **31,476,482,048 bytes**; no memory stop
was needed. `.lake` was never cleaned or deleted. The final ledger has **367 records: 148 passes, 214 failed formulations and
five intentionally interrupted computations**;
those failures precede the final passing package, not admissions.

[observed] UTC checkpoints on 2026-10-28 follow. M2/M3 work was interleaved;
its supporting checkpoints are not claimed as independent completed milestones.
Sources: `raw/promote/milestones.txt`, command/resource logs and `date -u` reads.

| Event | UTC | Wall interval |
|---|---|---|
| Original start | 02:12:12 | — |
| M0 screen GO; design continued alongside proof | 02:15:38 | 3m 26s |
| M1 core checkpoint | 03:05:56 | 50m 18s after GO |
| Orchestrator stop / required resumed build | 05:12 / 05:14:18 | Initial resumed build failed: missing Audit; repaired |
| Conditional execution / canonical composition checkpoints | 08:00:27 / 09:28:33 | Supporting results |
| All ordinary scoped rows / closed caller resumption | 10:49:54 / 11:03:24 | Supporting results |
| **M2/M3 complete: unconditional headline** | **11:18:04** | **8h 12m 08s after M1 core** |
| M4 / end | 11:27:52 | 0h 09m 48s since headline |

[observed] Total wall clock: 9h 15m 40s. The ten-hour box ends **12:12:12**,
before the absolute **12:15** deadline. This session stops under the authorized
headline-plus-M4 completion rule. The report and language design remain Draft;
proof completion does not ratify a language specification or start stage 2b.
