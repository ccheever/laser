# Can O2 verify the instructions of a K reader?

December 20, 2026. Draft evidence for [LLP 0049.017.014](../../../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts).
[Recommendation](../choice.md) · [Retained Ibex3 reader](../retained/README.md)

[observed] **Yes.** All three readers in one linked Ibex3 executable
passed both K's local checks and an independent Arm64 execution proof.
They share one client contract. We also proved a precise difference
between the checks. Duplicating a successful load satisfies the external
machine contract and violates K's ordered access contract.

[inferred] Use O2's route for execution on a CPU model. Keep K's
observations of memory traffic and the lifetime rule built on Ultra and
P. The next shared mechanism should connect those observations to the
external steps. Extending a second decoder for these instructions would
leave the more important disagreement unresolved.

## Which claim comes from where?

[observed] The private build takes the [previous experiment's
inputs](../retained/README.md#what-actually-ran). Its [driver](../retained/check.py)
extracts the final symbol addresses and words, checks raw text, verifies
Ultra's five-word decision and checks K's original reader proofs.
[Replay](replay.py) imports **that same generated module** into a clean
build of the additional proofs before executing the unchanged image.

| Claim | Evidence |
| --- | --- |
| The real words decode and execute | [Branches](GateISA.lean), [loads and returns](ReplyISA.lean), [paths](PathsISA.lean) and [instances](Images.lean). Kernel reduction checks the words against the external decoder. The 13-word indexed and 14-word split bodies have two exits. The 10-word Clang body preloads refusal and shares the return. |
| Execution reaches the actual return | [Installed](InstallISA.lean). Given loaded executable words and the required permissions, a nonempty path ends running at the incoming link register. `StepReaches` additionally proves progress and covers every successor. No fuel limit appears in this theorem. The test interpreter has a separate limit. |
| Return preserves the caller | SP and all integer registers outside x0, x8 and the declared optional x9 survive. The result status is zero. Flags may change. Vector state and all other fields inherited through O2's `K.place` remain intact. The final memory equals a store of the specified reply to its eight-byte cell. Other memory cells, mappings and executable words survive. |
| The reply matches the accepted data | [Physical](Physical.lean) derives the CPU's reply directly from the retained bytes. [ResidentISA](ResidentISA.lean) proves readback permission and preservation of **all** resident allocations, including on refusal. K separately provides the ordered log on the same input. |
| The right reader survives | [Acquired](Acquired.lean) uses Ultra's `Owned.reader` and K's [named history](../retained/Pins.lean). One name can span two different implementations and any modeled actions that do not retire it. A copied, released name cannot claim a surviving acquisition. |
| The premises admit real cases | [Layout](LayoutISA.lean) constructs fetchable words at each linked address, read-only data and a separate writable answer. It also supplies an absent payload for mismatched IDs. [Visits](Visits.lean) constructs both calls and the retired request across replacement and closure following a successful first publication. [Coexist](Coexist.lean) puts an intermediate read through the Clang implementation between these observations. The replacement is current and both allocations are live at distinct addresses. An executable check uses Ultra's public two-row input to exercise the admission premises. |

[observed] The proofs reuse `o2/lean/isa/{Path,Edges,Cells,Save}.lean`
from `laser-o2` at `ef7747f7` unchanged. The decoder example's `Image`
and `Effects` enter as dependencies. Its decode result is never used as
a reader theorem. Fetches and steps use the [pinned external
semantics](https://github.com/google-deepmind/code-verification/tree/af5086ea93b3b41e989462d01991333ff78d5553/arm64-semantics).
P supplies its serialized decision model at `61f198f2`, Ultra the
ownership refinement at `e31e75f6`. No language implementation changed.

## What a duplicate load taught us

[observed] [Sensitivity.distinction](Sensitivity.lean) repeats the
same indexed load and adjusts the three branch displacements. Both
reads are permitted. The reply, final bytes and returned registers
agree. We proved `Executes` for the changed words and
`¬IndexRead.Implements` for those same words. The first contract
does not count loads. K requires exactly one on success and none
on refusal. A different edit reads before checking the name. The
reply can still look correct with accessible data. Remove the payload
and the external model signals a permission fault.

[observed] A writable reply can overlap a writable payload. A rejected
request then overwrites the live result despite returning correctly.
The minimal `refused` theorem requires only a writable reply.
`refusedSafe` additionally requires the reply to be readable and
disjoint from all live allocations. That separation comes from the
caller. Other controls vary a single byte's accessibility in each
operand, executable versus writable storage, branch displacement,
integer width, address, bounds, saved register, result, status and
return target. An oversized natural cannot pass as a 32-bit word.
The edits execute only in the models.

## Replay and cost

[observed] A fresh build gave this shared executable SHA-256
`198364f4b4b10b2af1ebe83ab5fccbc7c96a48e9d6401f52288b61b219a80624`.
The driver extracts the words again on every link. Ultra and its
dependencies took 47.931 s and the original K proofs 9.579 s.
Building the 20 external modules took 21.540 s, the six O2 modules
4.506 s and the additional reader proofs and controls 12.668 s.
The whole replay took 126.96 s. macOS `time -l` reported a maximum
resident set size of 1,165,918,208 bytes. This includes build tools.
It measures neither concurrent aggregate memory nor application cost.

[observed] Both producers, Ultra and matched Rust, passed every K
reader on Mini React Runtime (66 functions, 243,712 distinct bytes)
and Sloppy React Dashboard (47 functions, 200,512 bytes). The host
compared every word against the independently accepted sample and
the archived Rust answers. The additional 16 axiom audits allowed
only `propext`, `Classical.choice` and `Quot.sound`. There were
26 new interpreter checks. The original 19 audits and 12 checks
also passed.

[inferred] The effort is substantial. The new Lean files contain
1,365 lines including tests and comments for three tiny routines.
The address and permission witnesses are reusable. The path proofs
still encode particular instruction layouts. This measures no reader
speedup. Compare a fused consumer under a single scoped loan with
equally fused, inlined Rust and the shipping workflow before inferring
a performance result. Keep Rust in production.

## Limits and review

[observed] The external proof assumes its CPU semantics and mapped
code, the Lean kernel, and faithful extraction and binding. The
example layout places the reply at 8 KiB and the data at 1 TiB.
Those choices constrain the constructive example. The general
execution theorem permits relocation. Real host allocations, ticket
and argument construction, locking, the ABI transition and native
caller remain trusted. Visits are separate invocations with shared
lifetime facts. The proofs do not run the intervening Rust host as
machine instructions. The earlier 551-word producer theorem still
concerns a different, separately linked reference program.

[observed] [Astra](../../../../../llp/reviews/0049-arm273.astra.md)
and [Neon](../../../../../llp/reviews/0049-arm273.neon.md) challenged
reply overlap, missing witnesses and sensitivity to extra reads.
We added preservation after return, the paired history, the duplicate
proof and the external controls. [Further](../../../../../llp/reviews/0049-visit273.astra.md)
[review](../../../../../llp/reviews/0049-visit273.neon.md) motivated
the intermediate read, explicit failed-fetch check and stack-pointer
control. After [reviewing](../../../../../llp/reviews/0049-both273.astra.md)
[coexistence](../../../../../llp/reviews/0049-both273.neon.md) we gave
the three observations the same address map and checked one-past-end
with a readable, nonempty replacement. The old word was readable.
The first replacement word was also readable but outside the view and
the reader refused it.

[observed] Review preceded the last adjustments and integrated replay.
The intermediate theorem adds a nonempty original and a combined
capacity bound to the paired theorem's admission premises. Each call
can start with a separate memory image.
`acceptedInput` tests admission separately from the conditional proof.
Most negative cases are interpreter checks. The duplicate-load distinction
and rejection of instruction truncation are theorems.

## Reproduce

Use the [previous fixture instructions](../retained/README.md#reproduce)
on Apple Arm64 through bundle creation. Use a local `O2` repository
containing `ef7747f7` and a `MODEL` checkout of the external semantics
containing `af5086ea93b3b41e989462d01991333ff78d5553`. O2's existing
`o2/target/isa/arch` checkout works. Sibling inputs come from committed objects.
Run from this directory with the same `PATH` and `LASER_LEAN_CHECK`.

```sh
/usr/bin/time -l python3 -Bu replay.py "$KIT/laser" "$P" "$U" "$work/bundle" "$O2" "$MODEL"
```
