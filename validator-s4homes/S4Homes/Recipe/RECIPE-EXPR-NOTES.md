# Recipe E-syntax and E-composition: lane sc-s4qexpr

[observed] Start (`date -u`): **2026-10-26 01:48:04 UTC**. Both requested
rows were closed by **2026-10-26 02:23:55 UTC**. Final verification and end
are recorded below. The one-hour reassessment would be at `02:48:04 UTC`;
the hard deadline is `03:48:04 UTC`.

## Context and result

[observed] Foundation is empty. Scope is the expression rows of
`RECIPE-SPLIT.md`, using the proved `R3/Expressions.lean` and
`R3/ExpressionProof/` implementation. Governing current/Draft context:
LLP 0002.003 §11.5 (proof budget), §11.7 (proved S3 boundary), §11.8 (S4
lowering route), `showcase/SEARCH.md` and `showcase/LOWERING.md`. The frozen
S2 IR, S3 modules/image/receipt, compiler, shared contracts and shared
assembly were not edited. This is a syntax/static port, with unchanged
scalar operator lemmas imported from the proved nozeroWide row. No timing,
held-out input or artifact acceptance work is part of this lane.

[observed] E-syntax is closed by the kernel equality
`ExpressionProof.expression_transport`, the full recursive
`ExpressionProof.Framed.expression`, shared-label `Slice.of_shared`,
`slice_action` and `slice_suffix`, and `binary_supported` / `binary_equation`.
The latter retain division/remainder rejection and the depth-64 boundary.
Generic `ActionSlice` sequencing, label framing and resolution are reused
from R3 without alteration.

[observed] E-composition is closed with these exact public types (namespace
`Validator.Lower.FragmentV1.S4Homes.Recipe`):

```lean
expression_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static atomicWide p candidate image) (homes : HomeLaws) :
    ExpressionCorrect atomicWide p image

expression_correct_of_compile (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler atomicWide).compile_with p candidate = .ok image) :
    ExpressionCorrect atomicWide p image
```

[observed] `ExpressionCorrect` is the original recipe predicate, unchanged:
safe located segment; correct x0 and end PC; retained DataRel; complete
evaluation footprint; every older temporary's value and initialization bits.
The new binary case uses the closed E-home/E-length values and safety,
constant materialization and `R3.ExpressionProof.binary_result`. It does not
restore a spill/reload around an atomic operand. The non-atomic case ports
the existing spill/RHS/reload proof. Nonbinary constructors port the existing
induction cases. There are no open goals in either assigned row.

## Interface requests

[observed] No shared proof-interface repair is needed. The orchestrator can
import `S4Homes.Recipe.Expressions` and fill the existing `Rows.expressions`
field. For the concrete assembly the exact field value is:

```lean
expressions := Recipe.expression_correct_of_compile
  lexerS3 lexerAllocation Recipe.lexerImage Recipe.lexer_compiles
```

[observed] This exact concrete type and the incumbent nozeroWide row were
checked in `/tmp/sc-s4qexpr-audit.lean`. The surrounding namespace opens are
the same as `Recipe/Headline.lean`. Other row fields remain the owning lanes'
work; this lane does not claim unconditional atomicWide refinement.

## Implementation choices beyond the brief

[inferred] Use a fixed atomicWide metadata view under
`Recipe/ExpressionProof/`, mirroring the incumbent proof module boundaries.
The view is proved equal to the real recipe emitter, not assumed as another
compiler certificate. Keep the generic R3 action/slice/result and scalar
operator definitions, and port only the bodies whose syntax or Static input
changes. `Recipe/Transport.lean` and the existing option-generic
`Recipe/LengthInputs.lean` remain unchanged.

[inferred] Introduce a local `OperandCode` framing proposition for
x1/x16/x17 changes, and a small `Plain` instruction predicate for exactly the
constant/add/move/64-bit offset-load forms emitted by home operands.
`PcTransport` transports the closed safety fact from DataRel's hidden PC to
the actual expression PC, without adding an execution or backing-storage
premise. Source semantics, allocation, HomeLaws and StateRel are unchanged.

[inferred] Keep HomeLaws in the public row's interface to match R3, and add
`expression_correct_of_compile` to supply static facts and `home_laws` for
the orchestrator. No panel, subagent, process apparatus, persistent check,
compiler option or new axiom was introduced.

## Files and per-module verification

[observed] Created `Expressions.lean` (43 lines), the 34 modules below, and
this requested report. No existing file was modified. All code is under
`S4Homes/Recipe/`; there were no index writes, commits, stashes or pushes.
Maximum source length: 227 lines; 35 Lean files, 3,349 lines total. Every
new Lean module has a precise LLP reference.

[observed] Each table row is an actual foreground serial invocation of
`LEAN_NUM_THREADS=1 lake build S4Homes.Recipe.ExpressionProof.<Module>` from
`validator-s4homes/`. Counts include cached dependency jobs. The final
invocation passes for every module; development retries had ordinary type,
namespace, syntax, framing-normalization and heartbeat errors, corrected
before handoff. A broad instruction-PC proof was narrowed to the emitted
operand forms after its heartbeat limit. No failed proof body is retained.

| Module | Lines | Final build jobs | Result |
|---|---:|---:|---|
| `AtomicBinary` | 121 | 898 | pass |
| `Binary` | 112 | 904 | pass |
| `BinarySyntax` | 72 | 896 | pass |
| `BuilderExpression` | 214 | 885 | pass |
| `Complete` | 92 | 920 | pass |
| `Configured` | 197 | 883 | pass |
| `ControlPost` | 73 | 890 | pass |
| `Induction` | 27 | 885 | pass |
| `Inputs` | 105 | 884 | pass |
| `LeafCode` | 74 | 886 | pass |
| `Length` | 94 | 889 | pass |
| `LengthInputs` | 10 | 885 | pass |
| `Literals` | 68 | 886 | pass |
| `Locals` | 227 | 887 | pass |
| `MemoryRelation` | 103 | 887 | pass |
| `Operands` | 167 | 892 | pass |
| `PcTransport` | 93 | 846 | pass |
| `Pure` | 64 | 888 | pass |
| `Range` | 136 | 901 | pass |
| `RangeBlocks` | 88 | 892 | pass |
| `RangeBody` | 117 | 893 | pass |
| `RangeTest` | 79 | 891 | pass |
| `Reload` | 118 | 890 | pass |
| `Shape` | 188 | 885 | pass |
| `ShortCircuit` | 166 | 892 | pass |
| `Slices` | 23 | 885 | pass |
| `SlotGeometry` | 36 | 885 | pass |
| `Spill` | 76 | 889 | pass |
| `SpillRelation` | 77 | 888 | pass |
| `Split` | 43 | 886 | pass |
| `StorageFrame` | 64 | 886 | pass |
| `Unary` | 62 | 891 | pass |
| `Window` | 24 | 884 | pass |
| `Wrappers` | 96 | 892 | pass |

[observed] Serial builds were driven by `/tmp/sc-s4qexpr-build.py`; final
commands and the temporary audit used `/tmp/sc-s4qexpr-run.py`. Both drivers
remain in temporary storage. They record each launched Lake PID, inspect
only its descendants through libproc, sample RSS, and interrupt an owned
process above 40,000,000,000 bytes. No lake/lean was detached; no cache was
cleaned or deleted. `ps -o pid,ppid,rss,command -p $$` was denied by the
sandbox, so libproc supplied the measurements. Initial pre-monitor builder
checks were small and completed in seconds.

## Final verification

[observed] Final commands, audit counts, timestamps and limitations follow.

| Command | Result |
|---|---|
| `LEAN_NUM_THREADS=1 lake build S4Homes.Recipe.Expressions` (`validator-s4homes/`) | Pass, 921 jobs. Both public expression theorems have exactly `propext`, `Classical.choice`, `Quot.sound`. |
| `LEAN_NUM_THREADS=1 lake env lean /tmp/sc-s4qexpr-audit.lean` (`validator-s4homes/`) | Pass. Concrete `Recipe.lexerImage` field and unchanged nozeroWide row typecheck; 496 new theorem closures checked, zero admissions, added axioms or overrides. The incumbent headline has exactly the allowed three axioms. Initial scratch namespace/quotation errors were corrected. |
| `LEAN_NUM_THREADS=1 lake build S4Homes.Axioms` (`validator-s4homes/`) | Pass, 4,622 jobs. Exact expected admission set empty; 27,564 reachable declarations, 78 owned declarations, 2,153 Lean sources checked; 8 canonical image literal theorems pinned. |
| `LEAN_NUM_THREADS=1 lake build` (`validator-s4homes/`, final default) | Pass, 4,622 jobs; same exact zero-admission S4 gate and literal pins. |
| `LEAN_NUM_THREADS=1 lake build` (`validator/`, final default) | Pass, 4,394 jobs, including `Validator.S3.Axioms`; exact expected admission set empty, 26,632 reachable declarations, 127 owned declarations, 1,501 Lean sources checked. S3 headline and 8 image literal pins remain intact. |
| `npm run check` (repo root) | Pass in 6.13 s. Caps regressions 22/22; issue format passes; 127 LLP docs, 2,784 refs / 4,671 tracked files; 0 errors, 0 unchecked. |
| Python new-source cap/reference/form scan | Pass: 35 Lean files, 3,349 lines, maximum 227; every file has an LLP reference; no forbidden proof forms. |
| Python new-source whitespace and exact LLP heading-anchor check | Pass, all 35 files. |
| `git diff --check`; `git status --short --untracked-files=all` | Pass; only the 35 new Lean sources and this report are present. No existing file changed. |

[observed] Highest sampled single-process resident memory over the final
commands: **3,017,850,880 bytes** (S3 default build). The S4 audit peaked at
2,650,013,696 bytes; the successful temporary audit at 2,077,097,984 bytes;
proof-module builds peaked below 0.7 GB. No memory interruption occurred.

[observed] `npm run check` sees tracked files only. The explicit lane rule
forbids `git add`, so all new files remain untracked for the orchestrator to
add and recheck. They were directly built, kernel-audited and separately
checked above. No persistent audit/check configuration was added.

[observed] Done: E-syntax and E-composition, exact-image integration field,
matching proved nozeroWide transport, both default builds, S4/S3 gates and
repository checks. Open assigned goals: **none**. Remaining assigned estimate:
**zero**. The recipe's other record fields and unconditional whole-image
refinement remain outside this lane. No new timing or accepted-artifact
claim is made. Hand-off: none beyond the assembly field above.

[observed] End (`date -u`): **2026-10-26 02:32:25 UTC**, elapsed **44 minutes 21 seconds**. The lane ended before the one-hour checkpoint; no revised open-goal estimate was needed.
