# S6 surface interface, stage 1

[inferred] Handoff from lane `sc-s6surf`, following the orchestrator's brief.
The meanings and source terms below are frozen for the helper and `scan_line`
lanes. This note does not promote the Draft language design or claim the
remaining refinements are proved.

Use `S6.SurfaceProgram` for `S6.Pilot.fullProgram` (18 functions),
`fullLayouts` (u8, Token, Refusal, Level), and the five declaration terms.
`SurfaceTerms` retains the original pilot names/programs so the four existing
headline term names remain stable. Review round 1 changes their source witnesses
to permission-aware `BodyPath` statements; their entry domains, IR outcomes,
return values and heap observations are retained. The other term files are
`SurfaceTermsScan`, `SurfaceTermsNumber`, and `SurfaceTermsLexer`.

Every new function proof must provide **scope-local joint theorems with arbitrary
IR callers**. There is no `c.callers = []` hypothesis. A final-run wrapper may
add that hypothesis only when observing the root's own return. The source
meaning is `Surface.Exec` in `SurfaceExact`: a finite machine path with its
complete permission and continuation state, together with a terminal endpoint.
`execute_sound`, `execute_complete`, and `execute_deterministic` prove both
directions and uniqueness. `ErasedExec` is the explicitly named historical
replay calculus; it is **not** a source execution certificate.

For a body inside a caller, use `BodyPath` or `TrapPath` from
`SurfacePaths`/`SurfaceObservation`. They quantify over **every source caller
continuation** and stop before consuming it. `BodyPath.exec` and `TrapPath.exec`
close the empty-continuation root case into `Exec`. Each `Scope` carries locals,
heap, region reservations, scalar/record loans, and read-only names; a call proof
must use the permissions actually installed by `beginArguments` and restored by
`callReturn`. An empty loan/read-only list is not a permissible callee shortcut.

The following is the required normal joint conclusion schema. `fn`, `surface`,
`entry`, and `EntryContract` are the concrete function, source term, entry Scope,
and existing S3 entry predicate of the instantiation; they are not assumptions
of source completion. `values`, `t`, `result`, and `final` are existential outputs.
Every conjunct shown is mandatory:

```lean
∀ a c entry, FrameReady fn c → EntryContract a c entry →
  ∃ values t result final,
    Checked lexerS3 a fn.body c .returned values t ∧
    t.frame = c.frame ∧ t.callers = c.callers ∧
    BodyPath fullLayouts fullProgram surface.body entry (.returned result) final ∧
    Surface.returnValues result = .ok values ∧
    SharedStateAgree fn c.frame t.state final.context
```

Unit bodies use `.normal` and `result = .unit`, or the corresponding explicit
unit-return path; both return the IR list `[]`. The statement must specify which
flow it proves. `Checked` segments and entry frames remain available to the
caller; no search-fuel or source-completion premise is allowed.

`SharedStateAgree` is a Lean definition, not a prose placeholder. It requires:

- equality of the **entire** `mem` function;
- equality of the **entire** `initialized` function;
- `InoutsAgree`: every name in every frozen IR `.inout` parameter is read from
  the captured entry frame over the final IR state and equals the source root
  or field with that name. For `scan_line` this includes `s.ntok`, `s.nref`,
  `s.depth`, `s.line`, `s.base`, `s.seen`, `s.first`, `s.second`, and `bad_col`.

Thus scalar inouts, every field of record inouts, and every byte/init bit of
buffer inouts are required. `Surface.returnValues` includes the return value:
primitive scalars/bools; Option<size>'s tag and payload; unit's empty list; or
all returned-record fields in declaration order (`LexOut.ntok`, `nref`,
`consumed`). A function proof must also show its returned record has that schema
and order. A memory-only conclusion does not satisfy this interface.

A companion **guard-failure joint** is mandatory on every admitted trap path.
Given a finite IR path within the function and its nested calls ending at
`step lexerS3 stopped = .halt (.guardFailure site code) trapped`, conclude:

```lean
∃ final,
  TrapPath fullLayouts fullProgram surface.body entry code final ∧
  SharedStateAgree fn c.frame trapped.state final.context
```

This is the same code, heap, initialization, and every inout at the point of
failure, including writes before the failing guard and nested-call copy-out.
Use the captured `c.frame` for inout reads: an IR guard can stop inside a nested
callee before the IR unwinds. The captured caller frame remains intact; normal
segments explicitly preserve `t.frame` and `t.callers`. Surface `TrapPath` stops
before the caller continuation, whose `callReturn` performs copy-out on failure.
Invariant-false and decreases-false paths must likewise be covered when admitted,
using `E_INVARIANT_FAILED` and `E_DECREASES_FAILED`. Expression traps inside an
annotation preserve their original code. The frozen IR's annotation safety
clauses can lose that diagnostic detail outside the bounded entry contract;
`template_end(limit = 2^53-1)` is recorded explicitly in the evidence, not claimed
as equal-code correspondence to an IR outcome with no code.

| Source name | Surface term | Frozen IR definition | Source body result |
|---|---|---|---|
| letter | `letter` | `LaserFragment.fn_939` | returned bool |
| digit | `digit` | `LaserFragment.fn_940` | returned bool |
| hex | `hexFn` | `LaserFragment.fn_941` | returned bool |
| space | `spaceFn` | `LaserFragment.fn_942` | returned bool |
| word | `word` | `LaserFragment.fn_943` | returned bool |
| at | `atFn` | `LaserFragment.fn_944` | returned u8 |
| ident_end | `identEnd` | `LaserFragment.fn_945` | returned size; already proved |
| frame | `frame` | `LaserFragment.fn_946` | normal; already proved |
| template_end | `templateEnd` | `LaserFragment.fn_947` | returned Option<size>; already proved |
| declaration | `declaration` | `LaserFragment.fn_948` | returned bool |
| vendor_end | `vendorEnd` | `LaserFragment.fn_949` | returned size |
| trimmed_end | `trimmedEnd` | `LaserFragment.fn_950` | returned size |
| punct | `punct` | `LaserFragment.fn_951` | returned u32 |
| emit | `emit` | `LaserFragment.fn_933` | normal, State inout; already proved |
| scan_line | `scanLine` | `LaserFragment.fn_934` | returned u32, State and bad_col inouts |
| lex_spans | `lexSpans` | `LaserFragment.fn_935` | returned LexOut |
| threshold_digit | `thresholdDigit` | `LaserFragment.fn_937` | returned u8 |
| number_overflows | `numberOverflows` | `LaserFragment.fn_938` | returned bool |

[inferred] Composition follows the source call tree. Argument evaluation and
reservations run in written order in the source machine. Apply the callee's
joint at its actual IR frame and actual source `Scope`, retain both caller
continuations, and copy out every root using `copyOut` (also on failure).
`SharedStateAgree` makes every subsequent read see the same scalar, record
field, byte and init bit. Return-value agreement selects the same caller branch;
arbitrary-caller joints apply again for recursive source control and later
calls. Finite loop histories use the machine's actual invariant/rank checks.
At `lex_spans`, close the root continuation, compare its complete `LexOut` and
output buffers, then use the shared `observeChecked` projection with the proved
`Refines lexerS3 image.toArtifact`. This yields a source-to-image refinement
only after the root theorem and every admitted trap path are proved. The text
binding and typing certificates identify the source program of that theorem.

[observed] All four headlines now construct exact `BodyPath` certificates with
actual parameter permissions. `ident_end` and `template_end` replay their
invariants and previous ranks. The existing headlines are root-run wrappers;
they do not yet satisfy every joint/trap obligation above. Later lanes must add:

- `ident_end_refines_surface`: expose the existing `ident_joint` and exact
  `ident_source_path` as one arbitrary-IR-caller joint with `SharedStateAgree`;
  add admitted guard/annotation trap paths.
- `emit_refines_surface`: combine `emit_joint` and `emit_source_path`, retaining
  every State field and all memory/init equalities; add partial-store traps.
- `frame_refines_surface`: combine `frame_joint` and `frame_source_path`;
  add failed stores with all bytes/init written before failure.
- `template_end_refines_surface`: expose `template_full_ir_source_joint` as
  the revised joint, adapting its record-buffer observations and environment;
  add guard/trap paths and complete inout agreement.

The source body paths already quantify over arbitrary source continuations.
The remaining work is to package the IR and source paths together under the
full program/layout environment and discharge the admitted failure cases.
Historical `ErasedExec`/`ErasedTraps` conclusions cannot serve as source
certificates. Axiom reports do not close a missing semantic bridge.

[observed] Effectful calls, mixed inouts, nested argument calls, early exits and
`for` are reached through `MachineSteps` and the verified `BodyPath`/`TrapPath`
interfaces. `machineStep`, not the pure expression evaluator, defines their
meaning. Supply a finite construct path or use `runUntil_sound` for preparation;
`runMachine` is only a witness search. Completeness turns a finite terminating
`Exec` back into the executable result. A proof lane must never route an effectful
call through `eval` or `ErasedExec.invokeRoots`.

[inferred] The source binding trust argument has three parts. The kernel checks
each printer equality and the Lean-side `Typing` certificate. `SourceValues.lean`
evaluates the actual named String constants after rebuilding their imports;
Python rejects missing/duplicate exports and compares those values with source
tokens. `Typing` reconstructs literal kinds from the printed syntax, parameter,
field, typed-let and return contexts using Laser's rules (`check/expr.rs:207–322,
724–751`); unconstrained literals are i53, and shifts infer their RHS independently.
Thus equal printed syntax plus these typing rules fixes the otherwise invisible
numeric kinds. Python recursively scans every package `.lsr`, protects all free
names, permits only the exact bound declarations plus the existing auxiliary functions
`main` (main.lsr), `sample` (tests.lsr), and `short_circuit_reads`/`directed_scalars`
(directed.lsr), and rejects imports/alias/extension forms. Those four auxiliary
names must remain outside every bound term's free-name set. The exact import allowlist is
**empty**: no import exists in today's package. This is external filesystem
binding evidence, not a theorem about Python or filesystem I/O.

[inferred] Programs/layouts in a reused proof must match the call site. Supply
adapters from `predicates`, `templateProgram`, and `layouts` to `fullProgram` and
`fullLayouts`; do not silently replace environments.

Add helper proofs under `S6/Helpers/` and scan-line proofs under
`S6/ScanLine/`, using namespace `S6.Pilot`. Keep lane-local import/axiom barrels
such as `S6/HelperAxioms.lean` and `S6/ScanLineAxioms.lean`; the orchestrator can
join their imports. Do not concurrently edit `SurfaceSyntax`, `SurfaceRuntime`,
`SurfaceMachine`, `SurfaceEval`, `SurfaceFlow`, `SurfaceExecute`,
`SurfaceProgram`, any `SurfaceTerms*` file, or `check_source.py`. Additional
lemmas and adapters may live in new files without changing these definitions.

## Review fix: `emit` composes through `Entry.emit_fields`

[observed] Blind review of fe2f2431 (Grok 4.7; Sol reached the same
conclusion in brief) found that the frozen `Entry.emit` (`S6/Joint.lean`)
is **false at every real `emit` call** in `scan_line` and `lex_spans`. It
requires the source `State` record in exact `stateFields` order. A source
field write (`Target.write`, `SurfaceRuntime.lean`) moves the written field
to the front. Every real call follows such a write: `s.seen += 1` in
`scan_line`, and `s.line += 1` in `lex_spans`.

`emit_normal` and `emit_trap` are therefore vacuous at the real call sites.
They remain true, but they say nothing about the lexer.

[inferred] The rule for downstream lanes (orchestrator, 2026-10-27):

- **Compose every real `emit` call with `Entry.emit_fields` and
  `emit_fields_normal` / `emit_fields_trap`** (`S6/JointFields.lean`,
  `S6/Helpers/EmitFields.lean`). They are proved at the actual,
  unnormalized source Scope, for any field order.
- **Do not use `emit_fields_iff_canonical` to switch to `emit_normal`.**
  Its right-hand side is `Entry.emit` at a *re-ordered* Scope, so the
  resulting `BodyPath` starts from a source state the machine never runs,
  and the continuation would carry the wrong field order.
- **`HelpersReady` contains both pairs.** Downstream proofs must cite the
  `emit_fields` members.

The other fifteen entry contracts were checked satisfiable at the real call
sites by both reviewers.
