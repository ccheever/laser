# Forwarding and dead-code cleanup

**Status:** In progress; unconditional headline absent
**Author:** Codex, lane sc-promote2b
**Date:** 2026-10-28 UTC

[inferred] This is a working handoff report, updated after the first complete
supporting-library audit. The requested full cleanup remains the target.
`SClean.lexer_clean_refines` is absent. No conditional theorem below is that
headline. The lane continues until its 21:36:51 UTC ten-hour deadline.

## Artifact and method

[observed] `prepare.py` reproduces the prescribed image using only the existing
forwarding and dead passes: **6,105 words / 6,027 code words**, SHA-256
`99cc5f2fad17ba8488425cc67f86d6d5e122e7917616ba141c6cd6751f43ce2c`.
No layout pass or new search was used. `raw/clean/SHA256SUMS` checks the image
and both ordinary/counter bench binaries; all three checks passed at 19:18 UTC.
Sources: `raw/clean/reproduction.json`, `prepare.py`, `SHA256SUMS`.

[observed] M0 priced an 860-site non-erasing ALU-forwarding subset: 9,063 words,
SHA-256 `1cbb48926222186a2424773021c7aab884e96e2a1a6fc7aeeb90e9327627029e`.
It saved 3.6576% against promotion-only but cost 17.0503% against full cleanup
in the single unofficial rotating Studio B session. Five ordinary/counter
variants passed 343 span comparisons each (310 dev files, concatenation and
32 goldens) and 32 expected goldens each. The subset was **not selected**.
Sources: `DESIGN.md`, `raw/clean/subset-measurement.log`, `timing-1.jsonl`.

[inferred] Architecture: separately validate promoted-to-cleaned execution,
then compose the existing unconditional promotion theorem. Fresh reference
placement handles the smaller target image without assuming an arbitrary
caller reserves space for the larger source. Two-sided liveness handles
forwarded register reads and dead values. LR and saved-link words carry
origins through the shrinking position map. The complete write schedule is
retained; dead private payloads may still differ. Source and target canonical
pools have separate address meanings.

## Checked support

[observed] Complete decoding, placement, coverage and reserved-register
semantics are proved for the exact clean image. The 8,985-to-6,027 position map
checks all widths and relocations. All **901 joint value blocks**, **901 flow
blocks**, **135 source-demand chunks / 8,625 rows / 22 contexts**, and **901
target-demand blocks** have kernel-derived total interfaces. Link chunks,
data/link separation, pure compiler restrictions, store retention and 144
bounded coordinate-coverage checks also pass. Sources:
`SClean/CertificateSound.lean`, `SourceRows.lean`, `TargetDemandComplete.lean`,
`InstructionRows.lean`, `LinkRows.lean`, `raw/clean/verification-commands.tsv`.

[observed] Generic actual ISA interpretation is checked for scalar
normalization, private copies, retained/deleted loads, aliasing-store resets,
SP carries, pool ADRs, non-call control and fresh call-link names. A live
external load still takes a genuine read-equality premise. Pool symbolic
address equality gives a common offset; `PoolRead.byte` requires an actual
named-pool bound. Sources: `SClean/JointRows.lean`, `JointLoad.lean`,
`JointStore.lean`, `JointADR.lean`, `ControlRows.lean`, `CallRows.lean`,
`PoolValues.lean`, `PoolRead.lean`.

[observed] `IRComplete.transport` and `IRComplete.replay` prove actual frozen-IR
completion, the same initialized observation, access safety and readonly
memory for every admitted clean caller. They cover all five memory-statement
kinds and complete interpreter control, including calls and returns.
`ReferencePath.paired` supplies a real located safe promoted path and the
matched clean-input IR run. `ExecutablePath.from_completion` derives location
from actual fetched execution and maintained placement. Sources: those Lean
modules and their successful build entries in the command ledger.

[observed] The conditional composition is exact:
`SClean.lexer_clean_refines_of_path_lift` proves the original `Refines` type
from `SClean.CleanupPathLift`. Placement, fetch, ghosts, readonly memory,
coverage and the universal completion ABI are composed without changing the
caller contract. **`CleanupPathLift` itself remains unproved.**
Source: `SClean/PathLift.lean`.

## Open proof

[inferred] The remaining machine path construction must connect the checked
finite tables and graph to a complete actual cleaned execution. It needs the
mixed block fold, mapped PCs and returns, live private values, memory and
initialization safety, and saved-link noninterference. In particular, promoted
reads need named-region provenance and the pool offset bound. Machine DataSafe
permits the whole readonly image, so DataSafe plus the old inline public scope
is insufficient. `SClean/SourceScope.lean` honestly reuses the **inline** scope
adapters and LinearUpgrade; it does not claim a stronger promoted scope.

[observed] The rejected all-nonlink-private-word-equality formulation failed on
22 blocks with dead store payloads. It was replaced by independent source and
target demand and shared reset names only where needed. A monolithic coordinate
check hit the configured Lean memory budget; 144 bounded checks passed instead.
Neither is a kernel refutation of an indispensable interface.
Sources: `SClean/StoreValues.lean`, `RowCoverageParts*.lean`, proof logs.

## Verification checkpoint

[observed] At the first complete audit, `lake build` passed **7,564 jobs**.
Admission audit: **0 over 13,181 owned declarations**, no added axioms; all
owned theorem dependencies use only `propext`, `Classical.choice`, `Quot.sound`.
Execution-override audit: 57,372 reachable declarations, no project overrides.
Source audit: 546 Lean sources. The audit's owner-module classification reports
1,013 generic/shared and 10,982 literal/integration named theorem declarations,
including generated declarations. These baseline counts will be replaced
at closeout. Source: `SClean/Audit.lean`, command ledger.

[observed] `npm run check` passed: 22/22 caps regressions; issue format passed;
129 LLP documents, 6,450 references in 9,048 files, zero errors or unchecked
references. `git diff --check` passed. These repository tools inspect tracked
files; this lane never ran git add or any other git mutation. The orchestrator
must repeat them after adding the final files. No base package or frozen IR
was edited by this lane. The strict missing-headline check and final fresh IO
ImageCheck are still to run.

[observed] Start: **11:36:51 UTC**. M0 design complete: **11:53:22** (16m31s).
Fallback measured/full-target decision: **12:26:23**. M1 actual ordinary-row
checkpoint: **18:48:21**. M2 all 901 value/flow checks: **18:58:12**. M3 complete
IR replay checkpoint: **18:44:57**. First complete support-audit/repository
checkpoint: **19:21:33**. Work on M1–M3 overlapped; these are checkpoint times,
not additive exclusive charges. Final milestone status, exact end time and
remaining-hour estimate will replace this working report. Source:
`raw/clean/milestones.txt`, `verification-commands.tsv`.
