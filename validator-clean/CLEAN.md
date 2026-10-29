# Forwarding and dead-code cleanup

**Status:** Incomplete; ten-hour time box ended
**Author:** Codex, lane sc-promote2b
**Date:** 2026-10-28 UTC

[observed] **`SClean.lexer_clean_refines` is absent.** The strict headline/type
check fails. The supporting library builds with zero admissions; its
conditional refinements are not the requested unconditional result. The
remaining concrete obligation is `SClean.ScopedCleanupPathLift` in
`SClean/ScopedPathLift.lean`. Source: fresh checks at 21:20–21:21 UTC in
`raw/clean/verification-commands.tsv`. The ten-hour box ended at 21:36:51 UTC;
the final stop record is below.

## Artifact and measurements

[observed] The target is the complete prescribed cleanup: **6,105 words /
6,027 code words**, SHA-256
`99cc5f2fad17ba8488425cc67f86d6d5e122e7917616ba141c6cd6751f43ce2c`.
`prepare.py` reproduced it exactly using only the existing forwarding and dead
passes. No layout pass, new search or held-out tuning was used. The source has
9,063 / 8,985 words; the map removes 2,958 words and moves later PCs and branch
offsets. Source: `raw/clean/reproduction.json`, `certificate.json`, ImageCheck.

[observed] M0 also priced an 860-site non-erasing ALU-forwarding subset:
9,063 / 8,985 words, SHA-256
`1cbb48926222186a2424773021c7aab884e96e2a1a6fc7aeeb90e9327627029e`.
Five ordinary/counter variants passed 343 span comparisons each: 310 dev files,
the concatenation, and 32 goldens. Each passed the 32 expected goldens. The
single rotating nine-round unofficial Studio B session measured promotion-only
at 6.981958 ms, ALU forwarding at 6.726583 ms, and full cleanup at 5.746750 ms.
The subset saved 3.6576% against promotion-only but cost 17.0503% against full
cleanup. **The subset was not selected.** Sources: `DESIGN.md`,
`raw/clean/subset-measurement.log`, `timing-1.jsonl`, the `shape-*.log` files.
These measurements are not official Studio A timings.

[observed] The requested bytes are `raw/clean/promotion-clean.bin`; the normal
and counter binaries are `raw/clean/bins/promotion-clean` and
`promotion-clean-count`. `raw/clean/SHA256SUMS` also includes the five comparison
binaries, for eight entries total. All are local ignored artifacts to preserve
in the orchestrator's handoff. The Lean snapshots also read `certificate.json`,
`analysis.json`, `links.json`, and `target-demand.json`; `functions.json` is an
additional input to analysis regeneration. The replay below recreates these
inputs from tracked sources; preserve the original bundle separately for its
historical measurements and logs. The
420 generated proof modules are reproducible from the recorded analysis via
the 12 generator commands. No existing package helper was added.

## Reproducing the inputs

[observed] From the repository root, run
`showcase/lexer/regenerate-route-b.sh`, then
`(cd validator-promote && LEAN_NUM_THREADS=1 lake build)` and
`(cd validator-clean && LEAN_NUM_THREADS=1 lake build)`, sequentially.
`validator-clean/regenerate.sh` is also standalone: it calls promotion's
script, which calls inline's exporter. Requirements are Lean 4.34.1, Python 3,
Apple's `clang`, `nm`, `xcrun llvm-objdump`, and `shasum`; no ignored inputs,
corpus or benchmark executables are required. Initial Lean compilation adds
time; with warm dependencies the complete replay took **19.9 seconds** on
Studio B (unofficial).

[observed] `prepare.py --inputs-only` recreates the cleanup certificate and
image without copying timing binaries or replacing their hash manifest.
`analyze.py --inputs-only`, `propose-links.py --inputs-only`, and
`propose-target-demand.py` recreate the proposals without editing Lean sources.
The three `inputs.sha256` files pin exactly the **13 files Lean reads**
(five owned by cleanup); all matched the preserved originals byte for byte.
`link-result.json` and `target-demand-result.json` are elaboration outputs,
written by `Links.lean` and `TargetDemand.lean`, not regeneration inputs.
Audit reads tracked sources/configuration, and ImageCheck compares the rebuilt
`promotion-clean.bin` with the checked image and its existing SHA-256 pin.

## What is checked

[observed] The image has complete decoding, placement, coverage and
reserved-register proofs. The shrinking map checks every source width and
control relocation. The kernel checks all 901 joint value blocks, 901 flow
blocks, 901 target-demand blocks, 135 source-demand chunks / 8,625 rows /
22 contexts, link origins, data/link separation, pure compiler restrictions,
retained stores, retained read identity, and 144 bounded coordinate checks.
Sources: `SClean/CertificateSound.lean`, `SourceRows.lean`,
`TargetDemandComplete.lean`, `InstructionRows.lean`, `LinkRows.lean`,
`ReadShapeSound.lean`, and the successful command ledger.

[observed] Generic ISA proofs cover scalar normalization; independent source
and target live demands; private copies; retained/deleted loads; aliasing-store
resets; SP carries; pool ADRs; actual branch selection and mapped PCs; calls;
and saved-link returns. `TableFold` composes actual instruction executions,
including zero target steps. `TableStability` proves freshness for every
successful checker prefix. `Boundary.initial` initializes the concrete
machine relation for every admitted clean caller. Sources: those modules,
`JointRows`, `JointControl`, `JointLoad`, `JointStore`, `MappedControl`,
`ReturnSelection`, and `raw/clean/verification-commands.tsv`.

[observed] `IRComplete.transport` / `replay` prove complete frozen-IR pool
relocation, equal observations, initialized access safety and readonly memory.
An additive strengthening of the promotion trace now retains the actual
classified promoted path. `ReferenceScopedPath.paired` combines it with fresh
source placement and the matched clean-input IR completion. It reuses the
closed original scope adapters and LinearUpgrade through `SourceScope`,
`PromotionScopeMain`, `PromotionScopeChunk`, `PromotionTrace`,
`PromotionCompletion`, and `PromotionWitness`. Every base module is unchanged.

[observed] `ClassifiedOrigins` derives actual saved-link noninterference for
indirect stores from the existing protected-memory rules. A shared fresh load
name is not used to justify its own value: `BorrowedReadComplete.checked`
kernel-validates the needed private-word equalities across all 901 blocks.
`BorrowedReadTrace.checked_prefix` ties them to the authoritative table fold,
and `BorrowedReadSound.value` interprets them as equal actual reads.
`TargetReadDemand.source_result` and `BorrowedReadRows.value` compose the
actual checked row demands and symbolic address equality, discharging the
source-live and common-address premises. The additional literal certificate
uses 57 bounded chunks. Source: those modules.

[observed] `ThresholdGuard` pins the actual source comparison and CBZ words.
`ThresholdContinuation.bound` proves that taking the fallthrough guard yields
`x9 < 309` and that the actual intervening address instructions retain it up
to the pool load. `PoolLoadSafety.byte` proves the target byte access legal
from the bound and concrete pool initialization. These are local segment
results, not a global invariant for every reached block.

## Exact remaining work

[observed] Session 2 split this remaining obligation into four frozen,
independently stated rows, with a checked assembly back to this same headline.
The interfaces, non-vacuity evidence, parallel module ownership and revised
parallel estimates are in [SPLIT.md](SPLIT.md). The universal rows and the
unconditional headline remain outstanding; the report below records session 1.

```lean
SClean.lexer_clean_refines :
  Validator.Showcase.FragmentV1.Refines
    Validator.Showcase.FragmentV1.lexerS3 SClean.cleanImage.toArtifact
```

[observed] `lexer_clean_refines_of_scoped_path_lift` proves this exact type
**from** `ScopedCleanupPathLift`. Caller admission, fresh source placement,
IR relocation, image placement/fetch, ghosts, readonly memory and universal
completion ABI are already composed there. `StatementPins.lean` compares the
headline's exact type and elaborates a fully qualified example if the
unconditional declaration exists. `CheckHeadline.lean` is the unconditional
strict check and currently fails. Source: these modules and the fresh logs.

[inferred] Still construct the cleaned machine path from the checked mixed
block execution and return-matched graph. This requires combining the local
row interpretations, finite snapshots and independently checked demands with
actual PC advancement, safe target accesses, memory/initialization preservation,
link origins and successor/terminal boundaries. Actual ordinary reads need
sufficient region provenance for byte equality and permission. Classified
promoted footprint excludes code and protects link words, but does not by
itself identify every read's named caller region or bound a relocated pool
offset. The local threshold guard must be carried through the global block
invariant. Neither DataSafe nor a passing pool-address Boolean supplies that
missing argument. Sources: `ScopedPathLift`, `TableFold`, `Boundary`,
`JointLoad`, `PoolRead`, `ReferenceScopedPath`, `ThresholdContinuation`.

[observed] The earlier invariant equating every non-link private word failed
on 22 blocks with dead store payloads. It was replaced by two-sided demand
and selectively shared store-reset names. A monolithic coordinate check hit
the configured Lean memory budget; 144 bounded checks passed. Neither is a
kernel refutation of a needed interface. Source: `StoreValues.lean`,
`RowCoverageParts*.lean`, and the retained failed proof logs.

## Verification

[observed] Fresh proof checks at 21:20–21:21 UTC:

| Command, from `validator-clean/` | Result |
|---|---|
| `lake build -v` | PASS, 7,629 jobs; supporting library only. |
| `lake env lean -M 30000 SClean/Axioms.lean` | PASS for closed support; headline axiom check explicitly NOT SATISFIED. |
| `lake env lean -M 30000 SClean/Audit.lean` | PASS: 0 admissions over 13,982 owned declarations; no added axioms. |
| `lake env lean -M 30000 SClean/ImageCheck.lean` | PASS: exact timed bytes, 6,105 / 6,027 words and the pinned SHA-256. |
| `lake env lean -M 30000 CheckHeadline.lean` | **FAIL, exit 1:** missing `SClean.lexer_clean_refines`; exact headline/type pin not satisfied. |

[observed] Every owned theorem's axioms are a subset of `propext`,
`Classical.choice`, `Quot.sound`. The audit checks 58,160 reachable declarations
for project execution overrides and 611 owned Lean sources for kernel-option
restrictions. Named theorem declarations, classified by owning module:
**1,236 generic/shared; 11,422 literal/integration**. This is the reproducible
classification in `Audit.literalOwner`, not a hand count of mathematical
lemmas. Sources: the direct audit log and `SClean/Audit.lean`.

[observed] The complete Lean command ledger contains **866 invocations:
561 passing; 305 failed/interrupted**, including formulation failures and the
strict missing-headline checks. No failed attempt was removed from the ledger.
Each command, UTC start, elapsed time, exit code, full log and resource record
is in `raw/clean/verification-commands.tsv`, `verification-commands.jsonl`,
and `proof-logs/`. Peak measured owned descendant RSS was **31.468 GB**; the
runner used a 40 GB per-process guard and Lean's 30,000 MB allocation setting.
No `lake clean` or `.lake` deletion was run; warm path builds were reused.

[observed] Generator reproduction passed: 12 fact-generator commands, **420
Lean modules byte-identical**, zero differences. The 17 root Python files pass
syntax compilation. The supplementary scan covers 630 source/config files,
including 612 Lean files with the strict check; maximum source length is
609 lines, no line-cap or trailing-whitespace failure. Sources:
`raw/clean/generator-reproducibility.json`, `source-supplement.json`;
`python3 raw/clean/verify-files.py` runs the all-file supplement and inventory.
The repository check, final hash verification and final diff check are recorded
in the closeout addendum below.

## Decisions, estimates and time

[inferred] Choices not dictated by the brief: separate promoted-to-cleaned
validation; a genuinely fresh larger source placement; two-sided liveness;
separate relocated LR/pool origins; strengthening the promotion trace
additively to retain scope; extra borrowed-read validation; bounded kernel
chunks after the failed monolithic check; retain the full target after pricing
the ALU subset. All new code and reports stay in `validator-clean/`. No base
validator package, frozen IR, existing headline or scope-fence file was edited.
No worktree git mutation, commit, subagent, remote command or held-out tuning was used.

[inferred] **Remaining cleanup estimate: 20 hours.** This is one estimate for
closing the actual mixed-block/global simulation and final unconditional
headline with its required checks. Revised subsequent-layer estimates are
**40 hours for recipes** and **12 hours for integration**, after cleanup closes.
The layout proof remains deferred; these estimates do not fund it.

[observed] UTC milestones, with elapsed time measured from 11:36:51:

| Milestone | Timestamp | Elapsed | Status |
|---|---|---|---|
| Start | 11:36:51 | 0 | `date -u` recorded. |
| M0 design | 11:53:22 | 16m31s | Complete; full M0 fallback decision recorded at 12:26:23 (49m32s). |
| M1 ordinary-row checkpoint | 18:48:21 | 7h11m30s | Partial; generic local semantics, full mixed simulation open. |
| M2 full value/flow certificate | 18:58:12 | 7h21m21s | Partial; all 901 blocks checked, actual whole-path simulation open. |
| M3 complete IR replay | 18:44:57 | 7h08m06s | Partial; entry/pool/IR replay closed, unconditional image theorem open. |
| M4 first support-audit checkpoint | 19:21:33 | 7h44m42s | Supporting build/audit and repository checks passed. |
| M1–M3 final proof checkpoint | 21:19:20 | 9h42m29s | Actual checked-row borrowed-read composition closed; headline open. |
| M4 refreshed proof checks | 21:21:32 | 9h44m41s | Support passes; strict headline check fails. |

[observed] M1–M3 work overlapped. These are checkpoint elapsed times, not
additive exclusive milestone charges; exclusive per-milestone effort was not
separately measured. M4 final verification began at 21:01:23. Exact invocation
times are in the command ledger and `raw/clean/milestones.txt`.

## Closeout addendum

[observed] `npm run check` passed at **21:22:29 UTC**, in 4.96 seconds:
22/22 caps regressions, issue format passed, 129 LLP documents and 6,522
references across 9,117 files, zero errors and zero unchecked references.
`git diff --check` passed. The base-package diff outside `validator-clean/`
is empty. `shasum -a 256 -c SHA256SUMS` passed **8/8** entries. Sources:
`raw/clean/final-npm-check.log`, `final-diff-check.log`, `final-base-diff.log`,
`final-hashes.log`; exact command/cwd/UTC/exit records are in
`raw/clean/nonlean-verification.json`.

[observed] `raw/clean/owned-files.tsv` inventories all 635 package source,
configuration and report files with sizes and hashes; it excludes ignored raw
artifacts and build caches. Caps uses tracked source files, and this lane did
not add files to git. The orchestrator must repeat the repository gate after
adding the final new files. The supplementary source scan covers every new
Lean/Python source, including untracked files.

[observed] **End: 2026-10-28T21:36:51Z**; ten wall-clock hours from the
11:36:51 UTC start, rounded to seconds. The lane stopped at its time-box
deadline, before the absolute 22:00 UTC deadline. **The unconditional
headline remains absent.** No needed interface was kernel-refuted.
M0 and the M4 report/check bundle are delivered; M1–M3 are partial.
No Lean process remains running for this lane. Source: `date -u`,
`raw/clean/milestones.txt`, and `verification-summary.json`.
