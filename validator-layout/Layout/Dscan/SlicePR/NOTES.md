# PR read slice

[observed] Lane sc-lay-PR, Studio B, 2026-11-01. Start clock:
**17:01:36 UTC**. Deadline: **21:01 UTC**. No commits, agents, network,
remote commands, stash, existing-source edits, or repository gate were used.

[observed] Orientation used `llp-orient` and `style`. Foundation is empty;
root/current LLPs are Draft. Governing references: LLP 0002.003 §3.1 and
§3.3; LLP 0002.003.001 §7.14. The scope is exactly the frozen
`Layout.Dscan.IndirectSlice false` in `Slices.lean`.

## Result

[observed] `Proof.lean` exports exactly:

```lean
theorem Layout.Dscan.SlicePR.proof : Layout.Dscan.IndirectSlice false
```

[observed] There are no additional hypotheses. Its axiom inventory is
exactly `propext`, `Classical.choice`, and `Quot.sound`. No new axiom,
admission, `sorry`, `native_decide`, or `bv_decide` occurs in the new files.
The four frozen statement/checker/assembly source hashes remain those in
SPLIT.md; Git reports no changes to any tracked source.

## Construction and reusable lemmas

[observed] `Domain.lean` defines `ReadGuard`: every non-LR read byte lies in
`SShape.Split.Memory.Bytes.Domain`, and every read outside the concrete
threshold PC is additionally in a fixed region. That original domain retains
all-byte saved-link exclusion. `Bridge.PublicByte` is never substituted for
it. Native source and descriptor reads use the stronger `KeptDomain`.

[observed] `ScalarFixed.tuned_fixed` and `shaped_source_fixed` retain the
fixed-region branch of the existing cleanup/tuned provenance. The single
pool-coordinate pair is kernel-checked. `ShapedReads.shaped_domain` carries
the stronger monitor through the actual shape traversal, including its
shortened newline and pure macros.

[observed] `Identifiers.prefix_reads` instruments the existing shared
identifier relation and its actual helper/inline path witnesses.
`QuoteReads.prefix_reads` retains the monitor through Quote's full hit,
exhaustion, refusal, and recovery paths. LR recovery loads remain link
operations. The IH/II/native Quote adapters follow the existing dscan policy
proofs locally; no proved package was edited.

[observed] `LineReads.completed_path` instruments the final Line replay,
including setup and every repeated Q-load interior. `ReturnGuard` also
excludes actual register returns into words 2336, 2337, or 2338. Ordinary
returns reuse the existing `ReturnsAt`; native Line lists contain no register
returns. The fixed-domain monitor covers all six static native Q loads.

[observed] `old_completed_policy` and `prefix_joint_guard` use deterministic
prefix transfer to obtain these monitors on the exact prefix supplied by any
`OldExecution`, independently of the replay witness or its instruction count.
`prefix_word` combines old fetch bounds with safe persistent placement and
the existing chunk getter, recovering the actual final-image word.

[observed] `Static.checked` combines 70 separately checked chunks into facts
for all 4,423 prefix words, including undecodable holes. `Static.facts` exposes
instruction forms, the unique ADR, branch grid, and checked immediate CFG
predecessors. Register-return destinations use the retained dynamic origin
monitor. Kernel checks are grouped into seven modules to avoid a monolithic
whole-image reduction.

[observed] `range_step` proves the actual CMP/B.HS fallthrough bound.
`prefix_invariants` proves that the supplied `Typing.env` has no pool tag,
or only x1 is pool-tagged at words 2338/2339/2340 with its concrete pool
address and x9 < 309. The MOV at 2340 clears that tag on either incoming
history. This uses the literal environment updates from `Typing.step`.

[observed] `kept_of_domain`, `access_no_pools`, and `access_pool` convert the
monitors to the frozen `AccessAt`: fixed scalar/indexed/Q reads use exactly
`p.policy.keep`; the pool-indexed byte read uses its bounded translated offset.
The final case split includes all non-store non-frame instructions.

## Development finding

[observed] Word **1274** has the same indexed-byte-load encoding as threshold
word **2338**. A proposed auxiliary opcode-uniqueness check correctly failed.
The final monitor uses the concrete PC and source coordinate provenance,
so the ordinary read at 1274 retains fixed membership. This was a failed
auxiliary check, not a counterexample to the frozen slice. The development
probe was removed; its output remains in `raw/PR-StaticProbe.log`.

## Files

[observed] All 44 Lean files and this note are new under `SlicePR/`:

| Group | Files |
|---|---|
| Byte domains and shape | `Domain.lean`, `NativePublic.lean`, `ScalarFixed.lean`, `NewlineKept.lean`, `ShapedReads.lean` |
| Identifier native paths | `IHPolicy.lean`, `IHScan.lean`, `IHPaths.lean`, `IHFootprints.lean`, `IIPolicy.lean`, `IILoop.lean`, `IIScan.lean`, `IIIncoming.lean` |
| Identifier replay | `IdentifierNative.lean`, `IdentifierOrdinary.lean`, `IdentifierReplay.lean` |
| Quote replay | `QuoteBlocks.lean`, `QuoteHit.lean`, `QuoteActions.lean`, `QuoteTraversal.lean`, `QuoteMacro.lean`, `QuoteOrdinary.lean`, `QuoteReplay.lean` |
| Final Line and prefix transfer | `ReturnGuard.lean`, `LineGuards.lean`, `LineNative.lean`, `LineReplay.lean`, `Prefix.lean`, `OldPrefixes.lean`, `RunFacts.lean` |
| Finite word facts | `StaticDefs.lean`, `Static0.lean`–`Static6.lean`, `Static.lean` |
| Typing/range and export | `TagBasics.lean`, `RangeFacts.lean`, `PoolTags.lean`, `Access.lean`, `Proof.lean` |

## Verification and time

[observed] The first accepted exact proof is recorded in `raw/PR-Proof.log`.
Every Lean command ran from `validator-layout/`, under `lean-guard.py`, with
`LAKE_JOBS=1 LEAN_NUM_THREADS=1`, `lake --offline env lean -M 30000 -j 1`,
and one Lean process at a time. Five missing existing Baseline dependency
outputs were compiled serially with `--root=../validator-dscan`; their source
files were not edited. Logs are `raw/PR-dep-*.log`.

[observed] A clean build deletes only this lane's compiled `SlicePR/*.olean`
outputs, then compiles the 44 new modules in import order. Per-module logs
are `raw/PR-clean-*.log`; `raw/PR-clean-build.log` records the ordered results
and elapsed time. The longest new source is 303 lines. A source scan found
no admissions, forbidden tactics, trailing whitespace, or oversized files.

[observed] Clean build: **44/44 modules passed in 162.02 seconds**, with
**zero errors and zero warnings**. `raw/PR-clean-Proof.log` prints exactly
`[propext, Classical.choice, Quot.sound]` for the frozen export.

[observed] Proof and clean validation completed at **17:43:42 UTC**.
Elapsed lane time from the initial clock check: **2,526 seconds = 42 minutes
6 seconds = 0.7017 lane-hours**. No proof obligation remains open for PR.
The orchestrator owns staging, commits, and the merged-tree repository gate.
