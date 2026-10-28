# Ordinary private-home promotion: design and M0 decision

**Status:** Draft design; promotion-only unconditional headline closed
**Author:** Codex, lane sc-promote
**Date:** 2026-10-28 UTC

[inferred] This implements the orchestrator's layer-2 brief under
[decision 18](../llp/0002.003.001-s4-search-record.research.md#72-promotion-and-inlining-on-v2-and-the-table-free-control)
and its [revised prices](../llp/0002.003.001-s4-search-record.research.md#77-route-b-layer-1-proved).
The brief attributes “B for now, maybe layout proof later” to ccheever on
2026-10-28; this lane's architecture and scope choices below are inferred
implementation decisions, not additional human confirmations. Foundation is
empty. No block-layout proof or identifier table is included.

## Screen and choice

[observed] `screen.py` copies the proved inline assembly and exported frame
metadata, checks the input SHA-256, and calls the existing `promote.allocate`
once. The two controls start from that identical allocation: at most twelve
iterations of `forward` then `dead`, with `branch_layout` added only for the
diagnostic row. No allocator, recipe or search is added. The layout diagnostic
reproduces the previous preview's complete bytes exactly. Sources:
`raw/promote/reproduction.json`, `allocation.json`, `*-passes.json`.

| Variant | Total / code words | Executed instructions | Session 1 ms [range] | Session 2 ms [range] |
|---|---:|---:|---:|---:|
| inline | 9,045 / 8,967 | 191,337,804 | 7.521 [7.484–7.679] | 7.749 [7.532–8.028] |
| (i) promotion only | 9,063 / 8,985 | 191,393,388 | 6.634 [6.618–7.053] | 6.907 [6.724–7.114] |
| (ii) promotion + forwarding/dead | 6,105 / 6,027 | 133,065,920 | 5.508 [5.497–5.874] | 5.642 [5.496–5.899] |
| (iii) preview, including layout | 5,885 / 5,807 | 130,117,643 | 5.407 [5.368–5.589] | 5.514 [5.407–5.986] |

[observed] Variant (ii) reduces elapsed medians by **26.76% / 27.19%**
against inline: the required >=10% in both sessions passes. All eight
ordinary/counter binaries pass **310 dev files + the concatenation + 32
goldens = 343 span comparisons**, and each passes **32/32 expected golden
projections**, before timing. Both sessions use the unchanged rotating
`bench/run.mjs`, nine rounds, 50 timed calls, five warmups, `--unofficial`;
session two reverses the initial order. **72/72 rows** consume 1,451,061 bytes,
produce 259,741 tokens, and report zero refusals. Sources: `results.json`,
`checked.json`, equality logs, `timing-{1,2}.jsonl` under `raw/promote/`.

[inferred] Choose **(i), ordinary promotion only**, for the first unconditional
headline. No cleanup pass is included in that proved-image target. This keeps
this layer's new semantic mechanism to private-home placement and call-live
saves/reloads; forwarding and dead assignment elimination are the later stage 2b of this
layer under the resumed brief (orchestrator decision 29). Stage 2b starts only
after this promotion-only headline and M4 pass. Operand substitution, constant
branches and arithmetic recipe changes remain later recipe work. The source and target retain one instruction at each
original position, with only eighteen extra spill instructions. That makes the
control correspondence smaller than the cleaned image's correspondence.
This choice leaves useful measured speed on the table; it is reviewable here
without claiming that the larger cleanup gain is already proved.

[observed] The measured cost of leaving out `forward` + `dead` is
**1.126 / 1.265 ms**, or **16.97% / 18.31%** of promotion-only time, and
**58,327,468 instructions**. Leaving out layout after forwarding/dead costs
**0.102 / 0.128 ms**, or **1.85% / 2.27%** of variant (ii)'s time, and
**2,948,277 instructions**. These are cumulative ablations, not isolated prices
for `forward` and `dead` independently. Promotion alone reduces elapsed time by
**11.79% / 10.87%**, despite 55,584 extra executed spill instructions.
Shared Studio B timings are unofficial. Source: `results.json`.

[observed] The allocation promotes **1,037 of 1,040 virtual slots**, rewrites
**2,743 static accesses**, and inserts **18 static spill/reload words**. Every
variant retains exactly **309 canonical pool bytes + 3 padding bytes**.
The promotion-only target has **9,063 words**, SHA-256
`a9fd84d5ef53959f37470ea4bd7293bbd264f76ee5848a0d46f280c52622159a`.
The cleaned control is pinned by
`99cc5f2fad17ba8488425cc67f86d6d5e122e7917616ba141c6cd6751f43ce2c`;
the preview by
`8f963deec215b8ee7542cbb42496ffdc468000669d0ce0b0e08934e1f1b517ea`.
Sources: `allocation.json`, `*-image.json`, complete linked-extent checks.

## Proof architecture

[inferred] Use **translation validation**, with a generic soundness theorem
for a live-placement certificate. The Python allocator remains untrusted.
Quote its proposed allocation, source/target instructions and position map;
check the finite interference, live-in/live-out, permitted-slot and actual
instruction-rewrite facts in Lean. A checker rejects an invalid proposal rather
than requiring a proof of the greedy coloring heuristic or Python parser.
This follows the ordinary-promotion row of
[V2PROMO](../showcase/lexer/arm-d/experiments/V2PROMO.md#prospective-proof-layer-and-price).

[inferred] The core relation agrees on live original physical registers and
places every live promoted private scalar in its assigned target register.
Non-promoted memory, public bytes/initialization and reserved machine state
remain related. Undefined or dead original cells impose no value obligation.
The checker must establish the required live-in facts and noninterference at
every write and join; checking that two simultaneously live source locations
map to distinct target locations is a reusable lemma. Calls spill precisely
the crossing promoted values, restore them afterward, and retain the original
link/caller-save protocol. Return-address values need the position map, rather
than ordinary bit equality. Removed private loads do not require target backing
memory to have been initialized; newly inserted reloads do require the actual
preceding spill's initialization proof.

[inferred] The concrete adapter must separately prove **non-escape and memory
framing**: an unchanged indirect/public access cannot observe an omitted
promoted backing cell. Merely passing the dev corpus, or deriving the old
`DataSafe`, does not prove this condition. Address-taken exclusion, known frame
slots, source descriptor/inout facts and disjoint public regions supply it.
The live-placement theorem alone is a supporting result until this adapter,
fetch/decode, safety, code/pool relocation, ABI and entry composition close.

[observed] During M2, equality on the original allocator's context-free entry
live sets proved too strong: dead old register spills appear live at helper
entry, and matching every return with every call continuation creates false
interference. `raw/promote/refined-summary.json` records that rejected proposal;
it is not a refutation of promotion. A return-matched demand proposal has
**22 call contexts, 8,607 positions, and zero conflicts**; all non-root entries
demand only physical x6 and no active promoted cell. `ContextChecks.lean`
kernel-checks all **135 blocks**, including sequential spill/reload origins
when switching the active frame. Sources: `context-summary.json`,
`compilation-build.log` archived under `raw/promote/proof-logs/`.

[inferred] The refined relation places only the current frame's promoted
cells in registers. Suspended frames use their saved backing cells. Demand
analysis includes retained eight-byte private cells as well as promoted cells,
so a dead spill of a stale physical register does not impose byte equality.
Retained initialization remains a separate invariant. Compare-branch pruning
uses checked source constant facts; it changes no instruction or block order.
Proof-only call-context expansion is neither allocator search nor executable
inlining. This refines the initial architecture above without changing the
chosen cleanup passes, image bytes, headline, or funded scope.

[inferred] Exact requested target, with no hypotheses:

```lean
SPromote.lexer_promoted_refines : Refines lexerS3 promotedImage.toArtifact
```

[inferred] `promotedImage` must quote the actual promotion-only bytes above.
The final audit must traverse the headline dependency closure, allow only
`propext`, `Classical.choice`, `Quot.sound`, and report an exact owned admission
count of zero. Supporting conditional simulation lemmas do not constitute this
headline. All new proof code stays in `validator-promote/`; no additive existing
package helper is presently needed.

## Reuse map

[observed] Existing interfaces to reuse, with source line numbers:

| Existing interface | Role |
|---|---|
| `validator-inline/SInline/Complete.lean:8`, `lexer_inline_recipe_refines` | Already proved source image; do not repeat scanner/helper/source proofs. |
| `validator-inline/SInline/Compilation.lean:14`, `recipe_compiles` | Bind source machine code to the original recipe compiler. |
| `validator-s4homes/S4Homes/Relation.lean:14`, `StateRel` | Defined-only live values; public memory/initialization, caller state, saved links/host registers, frame base and stack. |
| `validator/Validator/Lower/FragmentV1/Interface.lean:146`, `BindingRel` | Defined source-cell values, including direct/register/indirect homes. |
| `validator-s4homes/S4Homes/Homes.lean:37`, `home_laws` | Eight-byte home load/store, initialization and frame-safe store rules. |
| `validator/Validator/Lower/FragmentV1/SlotValues.lean:66`, `compactMemoryAt_initializes` | Actual spill initializes eight bytes without assuming initialized destination. |
| `validator/Validator/Lower/FragmentV1/CompactMemory.lean:36`, `compactMemoryAt_load`; `:55`, `compactMemoryAt_store` | Concrete Arm64 private memory recipes. |
| `validator/Validator/Lower/FragmentV1/Simulation/Boundary/DescriptorSeparation.lean:64`, `descriptor_separation` | Frame allocation/disjoint descriptor targets; combine with inout/address-taken exclusion. |
| `validator/Validator/Arm64/Exec.lean:48`, `exec`; `:75`, `step`; `:81`, `run` | Frozen actual instruction/fetch semantics. |
| `validator/Validator/Arm64/Exec.lean:126`, `Conformance.exec_frame` | Memory framing for actual instruction writes. |
| `validator/Validator/Showcase/FragmentV1Machine.lean:40`, `step`; `:45`, `run` | Initialized-byte ghost semantics paired with actual Arm64 execution. |
| `validator/Validator/Showcase/FragmentV1Machine.lean:211`, `ArtifactEntryFor`; `:587`, `universal_coverage`; `:671`, `Refines` | Preserve universal entry, complete image placement, safety, completion and ABI. |
| `validator-s4v2r/S4V2R/Lowering.lean:73`, `recipe_lowering`; `validator-inline/SInline/Lowering.lean:14`, `recipe_refines_of_source_transport` | Existing lowering/source/canonical composition; no reproof of layer 1. |
| `validator-inline/SInline/Audit.lean:1` | Exact owned-declaration audit and standard-axiom/dependency/override audit pattern. |

## Milestones and time box

[observed] Start `date -u`: **2026-10-28T02:12:12Z**. M0 GO stamp:
**2026-10-28T02:15:38Z** (raw milestone record). The lane's ten-hour box ends
**12:12:12Z**, before the brief's absolute **12:15Z** deadline. M0's ninety
minutes include completing this design after the screen.

[inferred] The following are work allocations, not claims of completed proofs:

| Milestone | Planned hours | Deliverable |
|---|---:|---|
| M0 | <=1.5; screen used <0.1 | Fixed ablations, equality/counts/two sessions, this design. |
| M1 | 1.5–2 | Generic live-placement checker/soundness, register transfer, call save/restore laws. |
| M2 | 3–4 | Concrete Arm64/private-cell/ghost relation; alias/framing, control and fetch adapter. |
| M3 | 2–3 | Literal instance, exact image, unconditional frozen-source composition. |
| M4 | 0.5–1 | Build, printed axioms, exact audit, repository checks, report and Studio A bundle. |

[inferred] Prefer shared lemmas and computational site certificates over
per-site semantic proofs. If the adapter exceeds this box, retain the checked
supporting theorems and state the exact remaining interface at the deadline.
Failure of a proof formulation is not a stop condition. The only early stops
are the prescribed M0 no-go, completed headline plus M4, or a kernel-checked
refutation of an interface actually required by the chosen architecture.

## Resumption — 2026-10-28

[observed] The required first `lake build` at **05:14:18 UTC** failed because
`SPromote.Audit` did not yet exist. Rebuilding the existing modules exposed
reserved-keyword binders in `AccessScope` and LR load/store normalization in
`LinksSound`; both were repaired. `ContextSound` also exposed a value-type
limitation during actual-machine composition: an unqualified `Value` had
resolved to the IR value type. Its shared lemmas now quantify over the value
type and apply to `Addr`. No existing package or frozen module was changed.
Sources: resumed proof logs under `raw/promote/proof-logs/`, named modules.

[observed] The resumed default build passes, including the exact supporting
library audit. Shared actual-execution lemmas now cover demand-sensitive ALU
instructions, retained/promoted private copies, indirect borrowed-word loads
and stores, safe sequential saves/reloads, scalar placement through calls and
returns, and control-instruction data framing. Context lookup coverage is
proved for all **8,607 positions / 22 contexts**, rather than assumed from
local checks. Source and target chunk lookups are connected to their complete
literal instruction lists. Sources: `ScalarFrame`, `ContextPure`,
`ContextPrivate`, `PrivateSteps`, `IndirectMemory`, `CopyMachine`,
`CopySafety`, `CallPlacement`, `ContextLookup`, `SourceLookup`, `TargetLookup`.

[observed] M2/M3 closed at **11:18:04 UTC** with
`SPromote.lexer_promoted_refines : Refines lexerS3 promotedImage.toArtifact`
in [Headline.lean](SPromote/Headline.lean), without hypotheses. The final
adapter derives actual source public-access scope through all ordinary rows,
call setup, nested returns, caller resumption, ingress and terminal execution;
it never infers public scope merely from `DataSafe`. Shifted source execution
keeps canonical pool addresses fixed while complete placement, initialized
bytes, demand-sensitive scalar homes, LR origins, observation and ABI compose.
The `LinearUpgrade` lemma recovers scoped linear recipe paths from the old
fixed-target semantics; generic scoped expression/statement/frame wrappers
reuse the old value and disjointness proofs. Existing packages remain unchanged.
Sources: `PublicLowering`, `ScopedExpressions`, `ScopedStatementRows`,
`ScopedCallSetupComplete`, `ScopedCallComplete`, `ScopedExplicitReturn`,
`ScopedResumeComplete`, `ShiftedCompletion`, and `Headline`.

[observed] The default build and direct audit report **0 admissions / 7,494
owned declarations**, **45,461 reachable declarations**, no added axioms or
project overrides, and **298 Lean source files** checked. The headline uses
only `propext`, `Classical.choice` and `Quot.sound`. Full final verification,
measured times, source inventory and remaining layer prices are in
[PROMOTE.md](PROMOTE.md). Stage 2b was not started in this session.
