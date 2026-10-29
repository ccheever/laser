# Layer 4 proof rows

**Status:** Frozen statements; assembly and non-vacuity checked; four universal row proofs outstanding
**Author:** Codex, lane sc-shape
**Date:** 2026-10-29 UTC

[inferred] Four independent universal rows close the single path-lift premise.
Their exact statements are in `SShape/Split/Rows.lean`; the assembly is
`SShape.Split.lexer_shaped_refines_of_rows`. Neither this lane nor the assembly
asserts any row. The eventual unconditional headline is
`SShape.lexer_shaped_refines : Refines lexerS3 shapedImage.toArtifact`.

[observed] `Run` admits the actual shaped caller, overlays the already-proved
**tuned** image at the same base, and carries only its actual safe located
returning source trace. It contains no target control, safety, memory or
value conclusion. `SourceWitness.paired` constructs such a source run for
**every** admitted target caller from `STune.lexer_tuned_refines` and replays
the frozen IR to the original memory. Every row quantifies over the same
fixed variable-width projection `run.shaped` of that source trace.

## Shared interface and ownership

[inferred] Row lanes may add only their assigned directory below. Each
should export `SShape.Split.<Row>.proof : SShape.Split.<Row>Row` in its own
`Proof.lean`. All common modules, `Rows.lean`, `Assembly.lean`, image bytes,
certificate producers and regeneration pins are frozen. A lane must not
import another row's proof or strengthen `Run`. Common interface repairs
must be returned to the orchestrator for coordinated integration. No commit
is made by this design lane.

[observed] Shared facts available without any row assumption:

- `SShape.Sound.checked`: all 4,419 typed site checks; `Sound.step` and
  `Sound.relative`: coordinate growth and branch/ADR algebra.
- `SShape.Lookup.source`, `.target`, `.instruction`: relate chunk getters
  to both actual image instruction lists.
- `SShape.MacroChecks.pure0` through `pure3`: all 256 inputs at each pure
  CFG, including known-input use coverage and live-output comparison.
- `SShape.MacroChecks.newline_source`, `.newline_target`, `.newline_dead`:
  exact 15→8-word guarded loop and its exit liveness.
- `SShape.ScalarLemmas.interval`: ordered unsigned interval subtraction,
  including wrap behavior, for arbitrary 64-bit operands.
- `SShape.Reference.artifact`, `.admitted`, `.preserve`: actual source
  admission, canonical pool and fixed public-region agreement.
- `SShape.Run` and `project_append`: the single deterministic trace and
  composition law; `SShape.Endpoint` handles observation and ABI once rows hold.
- Generic actual ISA scalar, ghost-byte, frame and completion lemmas from
  `SClean`, `SPromote` and `Validator`; the tuned-specific row proofs are
  evidence and patterns, not generic facts about this different target.

[inferred] The finite byte checks do **not** yet prove that an arbitrary
actual source state is their interpretation. Row proofs must justify byte
origins (including `at` returning a byte through a wide result home), known
register/flag dependence, scratch liveness, and entry/exit of each CFG.
Likewise, syntactic relocation does not by itself transport actual saved LR
payloads. The target `Word.Located` and `Word.Safe` statements must concern
actual execution, not a second abstract interpreter.

## Control row

```lean
def ControlRow : Prop := ∀ run : Run,
  Word.Located shapedImage run.shaped run.target ∧
  run.targetFinal.machine.pc = run.target.entry.machine.x 30
```

[inferred] Touch only `SShape/Split/Control/**`. Estimate **3–5 lane-hours**.
Reuse `Sound`, `Lookup`, `MacroChecks`, `project_append`, the actual source
`run.located`, and generic bit-vector PC cancellation. Use the whole pure
CFGs as macro boundaries; their internal source branches emit nothing after
the entry. The newline emits at source indices **76**, **80**, **88** in
pieces of **2**, **4**, **2** words, keeping both load guard and exit. Calls
and saved return addresses still need the new coordinate map. Do not assume
the safety or values row in order to select branches.

## Safety row

```lean
def SafetyRow : Prop := ∀ run : Run, Word.Safe run.shaped run.target
```

[inferred] Touch only `SShape/Split/Safety/**`. Estimate **2–4 lane-hours**.
Reuse `run.safe`, the checked source effects/edge relation, `Reference`
public-memory agreement, `SPromote.ContractMemory.machine`, and actual
`Word.exec` memory/access lemmas. The pure macros contain no memory. The
newline uses the same descriptor and byte at the same cursor under the same
bound guard; prove its actual address, no-wrap, permission and initialization.
This row must independently establish enough control/value correspondence
to justify those accesses.

## Memory row

```lean
def MemoryRow : Prop := ∀ run : Run,
  Endpoint.OutputMemory run.a run.sourceFinal run.targetFinal
```

[inferred] Touch only `SShape/Split/Memory/**`. Estimate **3–5 lane-hours**.
Reuse `Endpoint.OutputMemory`, `SClean.RelocatedHeap`, `SPromote.Observation`,
actual store/ghost framing, and the finite macro facts. Preserve complete
caller token capacity and all **240** refusal bytes, including untouched
suffixes and initialized ghosts. Pure scalar fusion has no memory effect;
ordinary stores remain but relocated LR stores require a separate code-origin
payload relation. Do not equate all private bytes or erase initialization.

## Values row

```lean
def ValuesRow : Prop := ∀ run : Run,
  (∀ r : Fin 31, r.val ∈ [0,1,2] →
    run.sourceFinal.machine.x r = run.targetFinal.machine.x r) ∧
  (∀ r : Fin 31, 19 ≤ r.val → r.val < 29 →
    run.sourceFinal.machine.x r = run.targetFinal.machine.x r) ∧
  run.targetFinal.machine.x 30 = run.target.entry.machine.x 30
```

[inferred] Touch only `SShape/Split/Values/**`. Estimate **2–4 lane-hours**.
Reuse `run.abi`, `ScalarLemmas.interval`, actual scalar execution and liveness
lemmas, the pure CFG byte tables, and `MacroChecks.newline_dead`. Respect the
implicit flag reads of selects and the 64-bit semantics of ORR/subtract. The
scratch register **x17** is free at the four macro boundaries; prove the
live-state relation rather than full-register equality. Returned counts,
callee saves x19–x28 and the actual host LR are the exact final obligations.

## Assembly and non-vacuity

[inferred] The four rows give `ShapedPathLift`; `Endpoint.observation` and
`Endpoint.abi` discharge the remaining observation and ABI clauses.
`PathCompletion.complete` derives fetch validity, initialized safe execution,
immutable bytes and reserved state from the located safe target trace.
`CompletionUnique.equal` supplies the universal completion frame clause.
Nothing is hidden in a new premise about compiler acceptance.

[observed] `Split.Vacuity.run_exists` obtains an admitted empty-input Run
from the closed source theorem without any shape row. `Split.ExampleRun`
proposes a bounded 160-instruction literal source trace, then kernel-checks its locations, safety, observation and ABI independently. It also kernel-checks all four
conclusions for its actual shaped trace. These checks establish positive
non-vacuity; they do not close the universal rows.

[inferred] Row total **10–18 lane-hours**, plus **2–4 h** for integration,
statement/axiom auditing and official Studio A timing. This is a revised
price for the selected five local regions, not the original price for all
of PARITY's source/allocation/cache stack. The four lanes can work in
separate worktrees without editing any shared statement.
