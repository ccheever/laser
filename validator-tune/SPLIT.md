# Layer 3 proof rows

**Status:** Frozen statements and assembly; four universal row proofs outstanding
**Author:** Codex, lane sc-tune
**Date:** 2026-10-29 UTC

[observed] The four `Prop` statements are in `STune/Split/Rows.lean`.
`STune/Split/Assembly.lean` proves the exact canonical conditional headline:

```lean
STune.Split.lexer_tuned_refines_of_rows :
  STune.Split.ControlRow → STune.Split.SafetyRow →
  STune.Split.MemoryRow → STune.Split.ValuesRow →
  Refines lexerS3 STune.tunedImage.toArtifact
```

[inferred] Each lane may write **only** `STune/Split/<Row>/`. It should expose
`STune.Split.<Row>.proof : STune.Split.<Row>Row` in its own `Proof.lean`.
All other modules, especially Rows, Assembly, Run, Endpoint, the target image
and certificate are read-only. A row proof may not import another row's proof
or helper directory. If its preferred invariant does not work, define another
inside its own directory; do not change the frozen statement.

## Shared source and path

[observed] `Run` contains an admitted tuned entry and an actual located,
safe, returning clean instruction list with an observation and ABI. Its source
is the fixed `Reference.state run.a run.target`, a clean overlay at the same
image base and extent. `SourceWitness.paired` constructs such a Run for every
admitted target caller, together with a frozen-IR completion of matching
observation. It uses `SClean.lexer_clean_refines`; it assumes no tune row.

[observed] `Run.tuned` is `project run.instructions (Reference.state …)`.
It emits the literal tuned word at the checked map position if that source
word is kept, otherwise nothing. It follows **actual source PCs**, including
branches, loops, calls and returns. Every row talks about this same list.
The target final state is actual `Word.execute run.tuned run.target`.
No arbitrary existential target witness can vary between rows.

[observed] Kernel certificates check all 6,027 typed sites: exact effects,
shrinking coordinates, branch/ADR destinations, access widths and schedule,
scalar instruction families and abstract demand closure. They also check the
964-block partition and local symbolic calculations, including Boolean/NZCV
claims on incoming edges. The exact lookup/coverage interfaces are `Sound`,
`ValueSound` and `Lookup`. New generic scalar/address soundness is in
`ScalarSound`, using `SClean.Scalar.compile_holds` and the proved normalizer.

[inferred] Passing finite checks does **not** discharge machine semantics.
In particular, a shared fresh load name still needs two valid interpretations
of actual memory. A call is an explicit summary cut in `Symbolic.output`:
that function does not assert post-call GP equality for `Word.exec BL`.
The rows must handle the actual callee/return path. Saved-link contents are
code origins with different source/target return coordinates; they are not
equal 64-bit payloads. Pool coordinates and caller extent are equal.
These distinctions must survive the row proofs.

## Control

[observed] Statement:

```lean
def ControlRow : Prop := ∀ run : Run,
  Word.Located tunedImage run.tuned run.target ∧
  run.targetFinal.machine.pc = run.target.entry.machine.x 30
```

[inferred] **May touch:** only `STune/Split/Control/`.
**Estimate: 3–5 hours.** Prove a trace induction with a cursor into the checked
block partition. Carry a live scalar/Boolean interpretation and code-origin
relation across calls and returns. The source trace decreases even when the
projection stutters. No target instruction can occur after the host return.

[observed] Reuse `Sound.checked`, `Sound.step`, `Sound.relative`,
`Sound.target_covered`; `Lookup.source` and `Lookup.target`;
`ValueSound.checked`; `ScalarSound.scalar` and `.address`;
`project_append` and `sourceIndex_of_pc`; `Reference.artifact` and `.admitted`.
The old `SClean.Split.Control/{Trace,Returns,Predicates,Graph}.lean` are useful
proof patterns, but are tied to their own coordinate system and cannot be
instantiated by changing a namespace. `SClean.ControlSelection` and
`SClean.MappedControl` contain generic predicate/PC algebra.

## Safety

[observed] Statement:

```lean
def SafetyRow : Prop := ∀ run : Run, Word.Safe run.tuned run.target
```

[inferred] **May touch:** only `STune/Split/Safety/`.
**Estimate: 2–4 hours.** Derive each target address from the checked scalar
expressions and transfer permission, no-wrap and initialized-byte evidence
from the corresponding actual source access. Disappearing source loads add no
target obligation. Retained loads may change base/index registers and address
mode; exact-instruction equality is insufficient. Both pool addresses are
24,108 bytes from the same image base, so no fresh-pool bound is introduced.
Treat saved-link words separately from ordinary equal private payloads.

[observed] Reuse `Checker.accessShape` through `Sound.checked`,
`ScalarSound.address`, `ValueSound.checked`, `SClean.RegionMemory` and
`SPromote.MemoryAccess`/`SPromote.SafetyTransfer`. `run.safe` is a real source
path safety premise. `PathCompletion.complete` handles fetch/code validity,
immutable regions and encoded execution after this row and Control close;
those need not be reproved here.

## Memory

[observed] Statement:

```lean
def MemoryRow : Prop := ∀ run : Run,
  Endpoint.OutputMemory run.a run.sourceFinal run.targetFinal
```

[observed] `OutputMemory` requires byte **and initialized-ghost** equality on
all `16 * tokenCapacity` token bytes and all 240 refusal bytes. It does not
compare private dead values, code bytes or saved links.

[inferred] **May touch:** only `STune/Split/Memory/`.
**Estimate: 2–4 hours.** Carry byte/ghost agreement through the checked store
schedule, with interpreted source and target addresses and store payloads.
Unknown scalar loads need real equality, not merely the checker's fresh-name
identity. The selected producer deletes no store and reorders no memory
operation. Do not assume SafetyRow or ControlRow; strengthen a local joint
invariant as needed and derive its memory projection independently.

[observed] Reuse `ValueSound.checked`, `Checker.accessShape`,
`ScalarSound.scalar`/`.address`, `Reference.preserve`, `SPromote.MemoryAccess`,
`SClean.MachineMemory`, `SClean.RegionMemory` and `SClean.StoreInterpretation`.
`Endpoint.observation` is already closed and consumes this row verbatim.

## Values

[observed] Statement:

```lean
def ValuesRow : Prop := ∀ run : Run,
  (∀ r : Fin 31, r.val ∈ [0,1,2] →
    run.sourceFinal.machine.x r = run.targetFinal.machine.x r) ∧
  (∀ r : Fin 31, 19 ≤ r.val → r.val < 29 →
    run.sourceFinal.machine.x r = run.targetFinal.machine.x r) ∧
  run.targetFinal.machine.x 30 = run.target.entry.machine.x 30
```

[inferred] **May touch:** only `STune/Split/Values/`.
**Estimate: 3–5 hours.** Prove the checked block value interpretation on actual
runs, with distinct valuations for source/target code origins. Local scalar
rewrites and indexed address interpretation already have generic soundness.
The remaining work includes memory read meanings, call/return composition,
Boolean entry invariants and demand at the root exit. Full equality of dead
registers is unnecessary. SP, x18, x29 and v8–v15 are derived by Endpoint from
actual reserved instructions; this row supplies only the stated registers.

[observed] Reuse `ScalarSound.scalar`, `SClean.CompileDependencies`,
`SClean.Interpretation.normalized_run`, `ValueSound.checked`, `Sound.checked`,
`Lookup`, `SPromote.LinksSound` and `SPromote.CompletionUnique`. The rejected
MOVK interface is recorded in `RecipeRegression.counterexample`; do not
reintroduce the original experimental producer's implicit-destination rewrite.
`Endpoint.abi` already turns this row, source ABI and target location into
the full target ABI.

## Non-vacuity and completion

[observed] `Split.Vacuity.run_exists` kernel-checks a concrete empty-input
caller with disjoint regions, actual placement, canonical pools and machine
entry. `Split.ExampleRun` supplies a concrete trace and checks the four
conclusions independently, without assuming universal rows.

[inferred] The sum of the row estimates is **10–18 lane-hours**, with a
central estimate of **16**. This is not a guarantee that the four independent
proofs share one cheap invariant: each may duplicate graph/value reasoning.
Integration after the rows is estimated at **8 hours** (range 6–12), including
combination, exact-image/axiom audits and official timing handoff. Reaching
the historical PARITY range endpoint may require a separately priced shape
layer; it is not promised by this split.

## Freeze

[observed] Frozen at the M2 stamp in `raw/tune/milestones.txt`. The assembly
and concrete non-vacuity/trace checks build with standard axioms only.
SHA-256 of the immutable shared files:

- `STune/Split/Rows.lean`: `af15bbb2537a0b4f797517efb66e9761bc4f50efa984d2bcfb44be41a7c88a65`
- `STune/Split/Assembly.lean`: `54a631c3cc69b1277153cf72c721e087ff813ce9e9e48f107aa268e9e765fa60`
- `STune/Run.lean`: `59998bbe3838061e344f75c5eb5c81ba757def8ff2be1e30f8aa9cdce62faaaf`
- `STune/Endpoint.lean`: `60876ae0e074978a03ac65f42d556eab5ad3fa40360e063c77868e4a7060bb71`
- `raw/tune/tuned.bin`: `1d99836c6885d4f59027925249aef8bcc1be303cf5ce0aaba5c8294d80d5428b`
- `raw/tune/certificate.json`: `b025d8f2c01c97192f55b2c4b899e07371c9c766517e967c610e201ce355e5ae`
